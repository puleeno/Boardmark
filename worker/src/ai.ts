// Optional Cloudflare AI Search integration.
// When the AI_SEARCH namespace binding exists, workspace documents are indexed
// into one consolidated text item and served through keyword (BM25) search.
// When the binding is absent, every call is a safe no-op: the PWA falls back
// to its built-in, desktop-identical full-text index.
import { sha256Hex } from './crypto';
import type { WorkspaceData } from './sync';

export interface AiEnv {
  AI_SEARCH?: any;
  KV?: KVNamespace;
}

const INSTANCE = 'boardmark';
const INDEX_ITEM = 'boardmark-index.txt';
const HASH_KEY = 'ai_index_hash';
const MAX_INDEX_BYTES = 4 * 1024 * 1024;

let cachedInstance: any = null;

async function getInstance(env: AiEnv): Promise<any | null> {
  if (!env.AI_SEARCH) return null;
  if (cachedInstance) return cachedInstance;
  try {
    cachedInstance = env.AI_SEARCH.get(INSTANCE);
    if (cachedInstance) return cachedInstance;
  } catch {
    // Instance missing — try to create it below.
  }
  try {
    cachedInstance = await env.AI_SEARCH.create({ id: INSTANCE });
    return cachedInstance;
  } catch {
    return null;
  }
}

function labelName(data: WorkspaceData, id: string): string {
  for (const b of data.boards || []) {
    for (const l of b.labels || []) {
      if (l.id === id) return l.name || '';
    }
  }
  return '';
}

export function buildSearchDocument(data: WorkspaceData): string {
  const parts: string[] = ['# Boardmark workspace search index'];
  for (const card of data.cards || []) {
    if (card.archived) continue;
    const list = (data.lists || []).find((l) => l.id === card.list_id)?.title || '';
    const proj = (data.projects || []).find((p) => p.id === card.project_id)?.name || '';
    const labels = (card.label_ids || []).map((id: string) => labelName(data, id)).join(' ');
    const checklists = (data.checklists || [])
      .filter((c: any) => c.card_id === card.id)
      .map((c: any) => c.text)
      .join(' ');
    const comments = (data.comments || [])
      .filter((c: any) => c.card_id === card.id)
      .map((c: any) => `${c.text} ${c.author_name}`)
      .join(' ');
    parts.push(
      `@@ENTITY card ${card.id}\nTitle: ${card.title}\n${card.description || ''}\n${list} ${proj} ${labels} ${card.assignee_name || ''}\n${checklists}\n${comments}\n`
    );
  }
  for (const bm of data.bookmarks || []) {
    if (bm.archived) continue;
    const col = (data.collections || []).find((c) => c.id === bm.collection_id)?.name || '';
    parts.push(
      `@@ENTITY bookmark ${bm.id}\nTitle: ${bm.title}\n${bm.url}\n${bm.domain}\n${bm.excerpt || ''}\n${(bm.tags || []).join(' ')}\n${col}\n`
    );
  }
  for (const note of data.notes || []) {
    if (note.archived) continue;
    const items = (note.checklist || []).map((c: any) => c.text).join(' ');
    parts.push(`@@ENTITY note ${note.id}\nTitle: ${note.title}\n${note.content || ''}\n${items}\n`);
  }
  for (const p of data.projects || []) {
    parts.push(
      `@@ENTITY project ${p.id}\nTitle: ${p.name}\n${p.description || ''}\n${(p.tags || []).join(' ')}\n`
    );
  }
  for (const c of data.contacts || []) {
    if (c.archived) continue;
    parts.push(
      `@@ENTITY contact ${c.id}\nTitle: ${c.name}\n${c.nickname || ''}\n${c.company || ''}\n${c.address || ''}\n${c.phone || ''}\n${c.facebook || ''}\n${c.telegram || ''}\n${c.zalo || ''}\n${c.whatsapp || ''}\n${c.instagram || ''}\n${c.twitter || ''}\n`
    );
  }
  for (const a of data.accounts || []) {
    if (a.archived) continue;
    const typeName = (data.account_types || []).find((t) => t.id === a.type_id)?.name || '';
    // Never index secrets (password, answers, codes).
    parts.push(
      `@@ENTITY account ${a.id}\nTitle: ${a.name}\n${a.username || ''}\n${a.url || ''}\n${a.app || ''}\n${a.password_hint || ''}\n${a.notes || ''}\n${a.sec_q1 || ''}\n${typeName}\n`
    );
  }
  const doc = parts.join('\n');
  if (doc.length > MAX_INDEX_BYTES) return doc.slice(0, MAX_INDEX_BYTES);
  return doc;
}

/** Upload the consolidated index document when its content changed. */
export async function updateAiIndex(env: AiEnv, data: WorkspaceData): Promise<boolean> {
  const instance = await getInstance(env);
  if (!instance) return false;
  try {
    const doc = buildSearchDocument(data);
    const hash = await sha256Hex(doc);
    if (env.KV) {
      const prev = await env.KV.get(HASH_KEY);
      if (prev === hash) return true;
    }
    await instance.items.upload(INDEX_ITEM, doc);
    if (env.KV) await env.KV.put(HASH_KEY, hash);
    return true;
  } catch {
    return false;
  }
}

export interface AiSearchResults {
  cards: string[];
  bookmarks: string[];
  notes: string[];
  projects: string[];
  contacts: string[];
  accounts: string[];
}

/** Keyword (BM25) search over the indexed workspace document. */
export async function aiSearch(
  env: AiEnv,
  query: string
): Promise<{ available: boolean; results: AiSearchResults | null; error?: string }> {
  const instance = await getInstance(env);
  if (!instance) return { available: false, results: null };
  try {
    const res = await instance.search({
      query,
      ai_search_options: {
        retrieval: {
          retrieval_type: 'keyword',
          max_num_results: 30,
          keyword_match_mode: 'or',
        },
      },
    });
    const out: AiSearchResults = {
      cards: [],
      bookmarks: [],
      notes: [],
      projects: [],
      contacts: [],
      accounts: [],
    };
    const chunks: any[] = res?.chunks || [];
    for (const chunk of chunks) {
      const text = String(chunk?.text || '');
      const re = /@@ENTITY (card|bookmark|note|project|contact|account) ([\w-]+)/g;
      let m: RegExpExecArray | null;
      while ((m = re.exec(text))) {
        const kind = m[1];
        const id = m[2];
        if (kind === 'card' && !out.cards.includes(id)) out.cards.push(id);
        if (kind === 'bookmark' && !out.bookmarks.includes(id)) out.bookmarks.push(id);
        if (kind === 'note' && !out.notes.includes(id)) out.notes.push(id);
        if (kind === 'project' && !out.projects.includes(id)) out.projects.push(id);
        if (kind === 'contact' && !out.contacts.includes(id)) out.contacts.push(id);
        if (kind === 'account' && !out.accounts.includes(id)) out.accounts.push(id);
      }
    }
    return { available: true, results: out };
  } catch (e) {
    return { available: false, results: null, error: String(e) };
  }
}
