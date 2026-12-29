import type { Attachment, WorkspaceData } from './types';

export class ApiError extends Error {
  status: number;
  constructor(message: string, status: number) {
    super(message);
    this.status = status;
  }
}

async function request<T>(url: string, init?: RequestInit): Promise<T> {
  let response: Response;
  try {
    response = await fetch(url, {
      credentials: 'same-origin',
      ...init,
    });
  } catch (e) {
    throw new ApiError(`Network error: ${String((e as Error)?.message || e)}`, 0);
  }
  const text = await response.text();
  let data: any = null;
  if (text) {
    try {
      data = JSON.parse(text);
    } catch {
      data = null;
    }
  }
  if (!response.ok) {
    const msg =
      (data && typeof data.error === 'string' && data.error) ||
      text ||
      `Request failed (${response.status})`;
    throw new ApiError(msg, response.status);
  }
  return data as T;
}

function jsonBody(body: unknown): RequestInit {
  return {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  };
}

export interface SyncLoadResponse {
  data: WorkspaceData | null;
  report: { changed: number; deleted: number };
  action: 'pulled' | 'pushed' | 'empty' | 'unchanged';
}

export interface AiSearchResponse {
  available: boolean;
  results: {
    cards: string[];
    bookmarks: string[];
    notes: string[];
    projects: string[];
    contacts: string[];
    accounts: string[];
  } | null;
  error?: string;
}

export const api = {
  me: () =>
    request<{ authenticated: boolean; email?: string; exp?: string }>('/api/auth/me'),
  login: (email: string, password: string) =>
    request<{ ok: boolean; email?: string; exp?: string }>(
      '/api/auth/login',
      jsonBody({ email, password })
    ),
  logout: () => request<{ ok: boolean }>('/api/auth/logout', { method: 'POST' }),
  changeEmail: (currentPassword: string, newEmail: string) =>
    request<{ ok: boolean; email: string; exp?: string }>(
      '/api/auth/change-email',
      jsonBody({ currentPassword, newEmail })
    ),
  changePassword: (currentPassword: string, newPassword: string) =>
    request<{ ok: boolean; email: string; exp?: string }>(
      '/api/auth/change-password',
      jsonBody({ currentPassword, newPassword })
    ),

  syncLoad: (local: WorkspaceData | null, baseline: WorkspaceData | null, localMtime: number | null) =>
    request<SyncLoadResponse>('/api/sync/load', jsonBody({ local, baseline, localMtime })),
  syncSave: (data: WorkspaceData, baseline: WorkspaceData | null) =>
    request<{ report: { changed: number; deleted: number } }>(
      '/api/sync/save',
      jsonBody({ data, baseline })
    ),

  encrypt: async (values: Record<string, string>) => {
    const res = await request<{ values: Record<string, string> }>(
      '/api/crypto/encrypt',
      jsonBody({ values })
    );
    return res.values;
  },
  decrypt: async (values: Record<string, string>) => {
    const res = await request<{ values: Record<string, string | null> }>(
      '/api/crypto/decrypt',
      jsonBody({ values })
    );
    return res.values;
  },

  uploadCatbox: async (file: File, ownerId: string): Promise<Attachment> => {
    const fd = new FormData();
    fd.append('file', file);
    fd.append('owner_id', ownerId);
    return request<Attachment>('/api/attachments/catbox', { method: 'POST', body: fd });
  },
  uploadR2: async (file: File, ownerId: string): Promise<Attachment> => {
    const fd = new FormData();
    fd.append('file', file);
    fd.append('owner_id', ownerId);
    return request<Attachment>('/api/files', { method: 'POST', body: fd });
  },
  deleteFileByUrl: async (url: string): Promise<void> => {
    try {
      const u = new URL(url, window.location.origin);
      if (u.origin !== window.location.origin || !u.pathname.startsWith('/api/files/')) return;
      await request<{ ok: boolean }>(u.pathname, { method: 'DELETE' });
    } catch {
      // best-effort cleanup
    }
  },

  aiSearch: (q: string) =>
    request<AiSearchResponse>(`/api/search/ai?q=${encodeURIComponent(q)}`),
};
