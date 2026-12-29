import type { BoardCard, WorkspaceData } from './types';
import { searchWorkspace } from './search';

/** Cards visible on the board: active board, not archived, not in archived list, filter query. */
export function filteredCards(data: WorkspaceData, query: string): BoardCard[] {
  const boardId = data.boards[0]?.id ?? '';
  const q = query.trim();
  const results = q ? searchWorkspace(data, q) : null;
  const archivedLists = new Set(data.lists.filter((l) => l.archived).map((l) => l.id));
  return data.cards.filter((c) => {
    if (c.board_id !== boardId) return false;
    if (c.archived) return false;
    if (archivedLists.has(c.list_id)) return false;
    if (results && !results.cards.has(c.id)) return false;
    return true;
  });
}

export function sortByPosition<T extends { position: number }>(items: T[]): T[] {
  return [...items].sort((a, b) => a.position - b.position);
}

export function activeBoard(data: WorkspaceData) {
  return data.boards[0] ?? null;
}
