// Full-text search — deterministic port of the desktop Tantivy index so results
// match the native app (diacritics-insensitive, every term must match).
import type { WorkspaceData } from './types';

export interface SearchResults {
  cards: Set<string>;
  bookmarks: Set<string>;
  notes: Set<string>;
  projects: Set<string>;
  contacts: Set<string>;
  accounts: Set<string>;
}

export function emptySearchResults(): SearchResults {
  return {
    cards: new Set(),
    bookmarks: new Set(),
    notes: new Set(),
    projects: new Set(),
    contacts: new Set(),
    accounts: new Set(),
  };
}

export function normalizeText(s: string): string {
  return (s || '')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/[đĐ]/g, 'd')
    .replace(/[ưƯ]/g, 'u')
    .replace(/[ơƠ]/g, 'o')
    .toLowerCase();
}

interface IndexDoc {
  kind: keyof SearchResults;
  id: string;
  title: string;
  body: string;
}

const indexCache = new WeakMap<WorkspaceData, IndexDoc[]>();

function resolveLabelName(data: WorkspaceData, id: string): string {
  for (const b of data.boards) {
    const l = b.labels.find((x) => x.id === id);
    if (l) return l.name;
  }
  return '';
}

function buildIndex(data: WorkspaceData): IndexDoc[] {
  const docs: IndexDoc[] = [];

  const cardExtra = new Map<string, string>();
  for (const item of data.checklists) {
    cardExtra.set(item.card_id, (cardExtra.get(item.card_id) || '') + `\n${item.text}`);
  }
  for (const cmt of data.comments) {
    cardExtra.set(
      cmt.card_id,
      (cardExtra.get(cmt.card_id) || '') + `\n${cmt.text}\n${cmt.author_name}`
    );
  }

  for (const card of data.cards) {
    let body = `${card.description}\n${card.assignee_name}`;
    body += cardExtra.get(card.id) || '';
    for (const lid of card.label_ids) {
      const name = resolveLabelName(data, lid);
      if (name) body += `\n${name}`;
    }
    const proj = data.projects.find((p) => p.id === card.project_id);
    if (proj) body += `\n${proj.name}`;
    const list = data.lists.find((l) => l.id === card.list_id);
    if (list) body += `\n${list.title}`;
    docs.push({ kind: 'cards', id: card.id, title: normalizeText(card.title), body: normalizeText(body) });
  }

  for (const bm of data.bookmarks) {
    const col = data.collections.find((c) => c.id === bm.collection_id)?.name || '';
    const body = `${bm.url}\n${bm.excerpt}\n${bm.domain}\n${bm.tags.join(' ')}\n${col}`;
    docs.push({ kind: 'bookmarks', id: bm.id, title: normalizeText(bm.title), body: normalizeText(body) });
  }

  for (const p of data.projects) {
    const body = `${p.description}\n${p.tags.join(' ')}`;
    docs.push({ kind: 'projects', id: p.id, title: normalizeText(p.name), body: normalizeText(body) });
  }

  for (const note of data.notes) {
    let body = note.content;
    for (const item of note.checklist) body += `\n${item.text}`;
    docs.push({ kind: 'notes', id: note.id, title: normalizeText(note.title), body: normalizeText(body) });
  }

  for (const c of data.contacts) {
    const body = [
      c.nickname, c.company, c.address, c.phone, c.facebook,
      c.telegram, c.zalo, c.whatsapp, c.instagram, c.twitter,
    ].join('\n');
    docs.push({ kind: 'contacts', id: c.id, title: normalizeText(c.name), body: normalizeText(body) });
  }

  for (const a of data.accounts) {
    // Never index secrets (password, answers, codes).
    const typeName = data.account_types.find((t) => t.id === a.type_id)?.name || '';
    const body = [
      a.username, a.url, a.app, a.password_hint, a.notes, a.sec_q1, typeName,
    ].join('\n');
    docs.push({ kind: 'accounts', id: a.id, title: normalizeText(a.name), body: normalizeText(body) });
  }

  return docs;
}

export function searchWorkspace(data: WorkspaceData, query: string): SearchResults {
  const q = (query || '').trim();
  const out = emptySearchResults();
  if (!q) return out;
  const terms = q
    .split(/[^\p{L}\p{N}]+/u)
    .filter((t) => t.length > 0)
    .map(normalizeText)
    .filter((t) => t.length > 0);
  if (!terms.length) return out;
  let docs = indexCache.get(data);
  if (!docs) {
    docs = buildIndex(data);
    indexCache.set(data, docs);
  }
  for (const doc of docs) {
    if (terms.every((term) => doc.title.includes(term) || doc.body.includes(term))) {
      out[doc.kind].add(doc.id);
    }
  }
  return out;
}

/** Does a single entity match the query? */
export function matchesQuery(data: WorkspaceData, query: string, kind: keyof SearchResults, id: string): boolean {
  const res = searchWorkspace(data, query);
  return res[kind].has(id);
}
