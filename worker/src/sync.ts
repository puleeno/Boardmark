// Turso sync logic — a direct port of the desktop app's storage.rs so that the
// PWA and the desktop client share the same `boardmark_items` table format.
import { createClient } from '@libsql/client/web';

export interface SyncItem {
  kind: string;
  id: string;
  updated_at: number;
  data: string;
}

export interface SyncEnv {
  TURSO_DATABASE_URL?: string;
  TURSO_AUTH_TOKEN?: string;
}

export interface WorkspaceData {
  user?: unknown;
  projects: any[];
  boards: any[];
  lists: any[];
  cards: any[];
  checklists: any[];
  comments: any[];
  collections: any[];
  bookmarks: any[];
  notes: any[];
  contacts: any[];
  accounts: any[];
  account_types: any[];
  dark_mode?: boolean;
  language?: string;
}

export interface SyncReport {
  changed: number;
  deleted: number;
}

export type LoadAction = 'pulled' | 'pushed' | 'empty' | 'unchanged';

export function emptyWorkspace(): WorkspaceData {
  return {
    user: null,
    projects: [],
    boards: [],
    lists: [],
    cards: [],
    checklists: [],
    comments: [],
    collections: [],
    bookmarks: [],
    notes: [],
    contacts: [],
    accounts: [],
    account_types: [],
    dark_mode: true,
    language: 'en',
  };
}

function client(env: SyncEnv) {
  const url = (env.TURSO_DATABASE_URL || '').trim();
  const authToken = (env.TURSO_AUTH_TOKEN || '').trim();
  if (!url) throw new Error('TURSO_DATABASE_URL is not set');
  return createClient({ url, authToken });
}

async function ensureSchema(db: ReturnType<typeof client>) {
  await db.execute(
    `CREATE TABLE IF NOT EXISTS boardmark_items (
      kind TEXT NOT NULL,
      id TEXT NOT NULL,
      updated_at INTEGER NOT NULL,
      data TEXT NOT NULL,
      PRIMARY KEY (kind, id)
    )`
  );
}

/** Deterministic JSON so workspace comparisons are independent of key order. */
export function stableStringify(value: unknown): string {
  if (value === null || typeof value !== 'object') return JSON.stringify(value) ?? 'null';
  if (Array.isArray(value)) return '[' + value.map(stableStringify).join(',') + ']';
  const obj = value as Record<string, unknown>;
  const keys = Object.keys(obj)
    .filter((k) => obj[k] !== undefined)
    .sort();
  return '{' + keys.map((k) => JSON.stringify(k) + ':' + stableStringify(obj[k])).join(',') + '}';
}

export function workspacesEqual(a: unknown, b: unknown): boolean {
  return stableStringify(a) === stableStringify(b);
}

function entityItem(kind: string, entity: any): SyncItem {
  if (!entity || typeof entity.id !== 'string' || !entity.id) {
    throw new Error('missing id');
  }
  // Board background is device-local; do not sync it.
  const payload =
    kind === 'board'
      ? (({ background_type, background_value, ...rest }) => rest)(entity)
      : entity;
  const data = JSON.stringify(payload);
  return {
    kind,
    id: entity.id,
    updated_at: typeof entity.updated_at === 'number' ? entity.updated_at : 0,
    data,
  };
}

export function localItems(data: WorkspaceData): SyncItem[] {
  const items: SyncItem[] = [];
  const groups: [string, any[] | undefined][] = [
    ['project', data.projects],
    ['board', data.boards],
    ['list', data.lists],
    ['card', data.cards],
    ['checklist', data.checklists],
    ['comment', data.comments],
    ['collection', data.collections],
    ['bookmark', data.bookmarks],
    ['note', data.notes],
    ['contact', data.contacts],
    ['account', data.accounts],
    ['account_type', data.account_types],
  ];
  let maxTs = 0;
  for (const [kind, list] of groups) {
    for (const entity of list || []) {
      items.push(entityItem(kind, entity));
      if (typeof entity.updated_at === 'number' && entity.updated_at > maxTs) {
        maxTs = entity.updated_at;
      }
    }
  }
  items.push({
    kind: 'user',
    id: 'profile',
    updated_at: maxTs,
    data: JSON.stringify(data.user ?? null),
  });
  return items;
}

export function itemsToWorkspace(items: SyncItem[]): WorkspaceData {
  const data = emptyWorkspace();
  for (const item of items) {
    let parsed: any;
    try {
      parsed = JSON.parse(item.data);
    } catch (e) {
      throw new Error(`Turso data error: ${String(e)}`);
    }
    switch (item.kind) {
      case 'project':
        (data.projects ||= []).push(parsed);
        break;
      case 'board':
        (data.boards ||= []).push(parsed);
        break;
      case 'list':
        (data.lists ||= []).push(parsed);
        break;
      case 'card':
        (data.cards ||= []).push(parsed);
        break;
      case 'checklist':
        (data.checklists ||= []).push(parsed);
        break;
      case 'comment':
        (data.comments ||= []).push(parsed);
        break;
      case 'collection':
        (data.collections ||= []).push(parsed);
        break;
      case 'bookmark':
        (data.bookmarks ||= []).push(parsed);
        break;
      case 'note':
        (data.notes ||= []).push(parsed);
        break;
      case 'contact':
        (data.contacts ||= []).push(parsed);
        break;
      case 'account':
        (data.accounts ||= []).push(parsed);
        break;
      case 'account_type':
        (data.account_types ||= []).push(parsed);
        break;
      case 'user':
        data.user = parsed;
        break;
      default:
        break;
    }
  }
  return data;
}

async function fetchItems(db: ReturnType<typeof client>): Promise<SyncItem[]> {
  const result = await db.execute('SELECT kind, id, updated_at, data FROM boardmark_items');
  return result.rows.map((row) => ({
    kind: String(row[0]),
    id: String(row[1]),
    updated_at: Number(row[2]),
    data: String(row[3]),
  }));
}

async function pushDelta(
  db: ReturnType<typeof client>,
  current: WorkspaceData,
  baseline: WorkspaceData
): Promise<SyncReport> {
  const currentItems = localItems(current);
  const baselineItems = localItems(baseline);
  const baselineMap = new Map(baselineItems.map((it) => [`${it.kind}\u0000${it.id}`, it.data]));
  const seen = new Set<string>();

  const upserts: SyncItem[] = [];
  for (const item of currentItems) {
    const key = `${item.kind}\u0000${item.id}`;
    if (baselineMap.get(key) !== item.data) upserts.push(item);
    seen.add(key);
  }
  const deletions = baselineItems.filter(
    (item) => !seen.has(`${item.kind}\u0000${item.id}`)
  );

  const stmts: { sql: string; args: (string | number)[] }[] = [];
  for (const item of upserts) {
    stmts.push({
      sql: `INSERT INTO boardmark_items (kind, id, updated_at, data) VALUES (?, ?, ?, ?)
            ON CONFLICT(kind, id) DO UPDATE SET updated_at = excluded.updated_at, data = excluded.data`,
      args: [item.kind, item.id, item.updated_at, item.data],
    });
  }
  for (const item of deletions) {
    stmts.push({
      sql: 'DELETE FROM boardmark_items WHERE kind = ? AND id = ?',
      args: [item.kind, item.id],
    });
  }
  // Batch in chunks so requests stay inside Turso / Worker limits.
  for (let i = 0; i < stmts.length; i += 60) {
    await db.batch(stmts.slice(i, i + 60));
  }
  return { changed: upserts.length, deleted: deletions.length };
}

async function migrateLegacy(db: ReturnType<typeof client>) {
  let count = 0;
  try {
    const r = await db.execute('SELECT COUNT(*) FROM boardmark_items');
    count = Number(r.rows[0]?.[0] ?? 0);
  } catch {
    count = 0;
  }
  if (count > 0) return;
  try {
    const legacy = await db.execute(
      "SELECT data FROM boardmark_workspace WHERE id = 'default' LIMIT 1"
    );
    if (!legacy.rows.length) return;
    const data = JSON.parse(String(legacy.rows[0][0])) as WorkspaceData;
    const items = localItems(data);
    const stmts = items.map((item) => ({
      sql: `INSERT INTO boardmark_items (kind, id, updated_at, data) VALUES (?, ?, ?, ?)
            ON CONFLICT(kind, id) DO UPDATE SET updated_at = excluded.updated_at, data = excluded.data`,
      args: [item.kind, item.id, item.updated_at, item.data],
    }));
    for (let i = 0; i < stmts.length; i += 60) {
      await db.batch(stmts.slice(i, i + 60));
    }
  } catch {
    // Legacy table does not exist — nothing to migrate.
  }
}

export interface LoadResult {
  data: WorkspaceData | null;
  report: SyncReport;
  action: LoadAction;
}

/**
 * Reconcile like the desktop `load_from_turso`:
 *  - local == baseline: pull remote (or keep baseline if remote empty)
 *  - local != baseline: push local delta against baseline, return local
 *  - no baseline: push when remote empty, else compare mtime / pull remote
 */
function preserveBoardBackground(local: any[] | undefined, pulled: any[] | undefined) {
  if (!local || !pulled) return;
  const byId = new Map(local.map((b) => [b.id, b]));
  for (const b of pulled) {
    const lb = byId.get(b.id);
    if (lb) {
      if (lb.background_type !== undefined) b.background_type = lb.background_type;
      if (lb.background_value !== undefined) b.background_value = lb.background_value;
    }
  }
}

export async function loadFromTurso(
  env: SyncEnv,
  local: WorkspaceData | null,
  baseline: WorkspaceData | null,
  localMtime: number | null
): Promise<LoadResult> {
  const db = client(env);
  await ensureSchema(db);
  await migrateLegacy(db);
  const remoteItems = await fetchItems(db);

  if (!local) {
    // Fresh client with no local cache: pull remote if it exists.
    if (remoteItems.length === 0) {
      return { data: null, report: { changed: 0, deleted: 0 }, action: 'empty' };
    }
    return {
      data: itemsToWorkspace(remoteItems),
      report: { changed: 0, deleted: 0 },
      action: 'pulled',
    };
  }

  if (baseline) {
    if (workspacesEqual(local, baseline)) {
      const effective = remoteItems.length === 0 ? baseline : itemsToWorkspace(remoteItems);
      if (remoteItems.length > 0) preserveBoardBackground(local.boards, effective.boards);
      return {
        data: effective,
        report: { changed: 0, deleted: 0 },
        action: workspacesEqual(effective, baseline) ? 'unchanged' : 'pulled',
      };
    }
    const report = await pushDelta(db, local, baseline);
    return { data: local, report, action: 'pushed' };
  }

  if (remoteItems.length === 0) {
    const report = await pushDelta(db, local, emptyWorkspace());
    return { data: local, report, action: 'pushed' };
  }

  const remoteData = itemsToWorkspace(remoteItems);
  preserveBoardBackground(local.boards, remoteData.boards);
  const remoteMax = remoteItems.reduce((m, it) => Math.max(m, it.updated_at), 0);
  const localNewer = localMtime !== null && localMtime > remoteMax;
  if (localNewer && !workspacesEqual(local, remoteData)) {
    const report = await pushDelta(db, local, remoteData);
    return { data: local, report, action: 'pushed' };
  }
  return { data: remoteData, report: { changed: 0, deleted: 0 }, action: 'pulled' };
}

export async function saveToTurso(
  env: SyncEnv,
  data: WorkspaceData,
  baseline: WorkspaceData | null
): Promise<{ data: WorkspaceData; report: SyncReport }> {
  const db = client(env);
  await ensureSchema(db);
  await migrateLegacy(db);
  let base = baseline;
  if (!base) {
    base = itemsToWorkspace(await fetchItems(db));
  }
  const report = await pushDelta(db, data, base);
  return { data, report };
}
