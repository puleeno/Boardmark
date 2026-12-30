import React, {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import { get as idbGet, set as idbSet } from 'idb-keyval';
import { api, ApiError } from './api';
import {
  normalizeWorkspace,
  nowSec,
  seededWorkspace,
} from './utils';
import { langFromCode, tr, trf, type Lang } from './i18n';
import { searchWorkspace, type SearchResults } from './search';
import type {
  Attachment,
  AttachmentTarget,
  BoardLabel,
  BookmarkScope,
  BookmarkSortMode,
  Modal,
  Section,
  ViewMode,
  WorkspaceData,
} from './types';

const WORKSPACE_KEY = 'bm_workspace_v1';
const BASELINE_KEY = 'bm_baseline_v1';
const MTIME_KEY = 'bm_local_mtime_v1';
const AUTHED_KEY = 'bm_authed';
const PREF_DARK = 'bm_pref_dark';
const PREF_LANG = 'bm_pref_lang';

export interface SyncStatus {
  kind: 'info' | 'warning' | 'danger';
  text: string;
}

export interface UiState {
  section: Section;
  viewMode: ViewMode;
  modal: Modal | null;
  kanbanFilter: string;
  bmScope: BookmarkScope;
  bmSearch: string;
  bmSort: BookmarkSortMode;
  noteSearch: string;
  activeNoteId: string | null;
  contactQuery: string;
  accountQuery: string;
  calendarYear: number;
  calendarMonth: number;
  revealedAccount: string | null;
  revealedPassword: string;
  syncStatus: SyncStatus | null;
  syncing: boolean;
  addingList: boolean;
  addingCardListId: string | null;
  online: boolean;
}

export type AuthState = 'loading' | 'login' | 'ready';

export interface ToastMessage {
  id: number;
  text: string;
  kind: 'info' | 'danger';
}

interface AppContextValue {
  authState: AuthState;
  data: WorkspaceData;
  lang: Lang;
  ui: UiState;
  patchUi: (patch: Partial<UiState>) => void;
  openModal: (modal: Modal) => void;
  closeModal: () => void;
  mutate: (fn: (d: WorkspaceData) => void) => void;
  syncNow: () => Promise<void>;
  login: (email: string, password: string) => Promise<string | null>;
  logout: () => Promise<void>;
  /** Email of the signed-in owner account (from the PASETO session). */
  sessionEmail: string;
  changeEmail: (currentPassword: string, newEmail: string) => Promise<string | null>;
  changePassword: (currentPassword: string, newPassword: string) => Promise<string | null>;
  toast: ToastMessage | null;
  showToast: (text: string, kind?: 'info' | 'danger') => void;
  copyText: (text: string) => Promise<void>;
  currentUid: () => string;
  currentUserName: () => string;
  boardLabels: () => BoardLabel[];
  resolveLabel: (id: string) => { name: string; color: string } | null;
  resolveProject: (id: string) => { name: string; color: string } | null;
  search: (query: string) => SearchResults;
  deleteAttachment: (target: AttachmentTarget, attId: string) => void;
  aiSearchAvailable: boolean;
  setAiSearchAvailable: (v: boolean) => void;
}

const AppContext = createContext<AppContextValue | null>(null);

export function useApp(): AppContextValue {
  const ctx = useContext(AppContext);
  if (!ctx) throw new Error('useApp must be used inside AppProvider');
  return ctx;
}

function cloneData(d: WorkspaceData): WorkspaceData {
  if (typeof structuredClone === 'function') return structuredClone(d);
  return JSON.parse(JSON.stringify(d));
}

function nowTime(): string {
  const d = new Date();
  return [d.getHours(), d.getMinutes(), d.getSeconds()]
    .map((n) => String(n).padStart(2, '0'))
    .join(':');
}

export function AppProvider({ children }: { children: React.ReactNode }) {
  const [authState, setAuthState] = useState<AuthState>('loading');
  const [data, setDataState] = useState<WorkspaceData | null>(null);
  const [sessionEmail, setSessionEmail] = useState('');
  const [toast, setToast] = useState<ToastMessage | null>(null);
  const [aiSearchAvailable, setAiSearchAvailable] = useState(false);

  const now = new Date();
  const [ui, setUi] = useState<UiState>({
    section: 'kanban',
    viewMode: 'board',
    modal: null,
    kanbanFilter: '',
    bmScope: { kind: 'all' },
    bmSearch: '',
    bmSort: 'newest',
    noteSearch: '',
    activeNoteId: null,
    contactQuery: '',
    accountQuery: '',
    calendarYear: now.getFullYear(),
    calendarMonth: now.getMonth() + 1,
    revealedAccount: null,
    revealedPassword: '',
    syncStatus: null,
    syncing: false,
    addingList: false,
    addingCardListId: null,
    online: typeof navigator !== 'undefined' ? navigator.onLine : true,
  });

  const dataRef = useRef<WorkspaceData | null>(null);
  const baselineRef = useRef<WorkspaceData | null>(null);
  const uiRef = useRef(ui);
  uiRef.current = ui;
  const savingRef = useRef(false);
  const queuedRef = useRef<WorkspaceData | null>(null);
  const saveTimerRef = useRef<number | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const syncingRef = useRef(false);
  const authRef = useRef<AuthState>('loading');

  const setData = useCallback((d: WorkspaceData) => {
    dataRef.current = d;
    setDataState(d);
  }, []);

  const patchUi = useCallback((patch: Partial<UiState>) => {
    setUi((prev) => ({ ...prev, ...patch }));
  }, []);

  const openModal = useCallback((modal: Modal) => {
    setUi((prev) => ({ ...prev, modal, addingList: false, addingCardListId: null }));
  }, []);

  const closeModal = useCallback(() => {
    setUi((prev) => ({ ...prev, modal: null }));
  }, []);

  const showToast = useCallback((text: string, kind: 'info' | 'danger' = 'info') => {
    const id = Date.now();
    setToast({ id, text, kind });
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setToast(null), 2600);
  }, []);

  const applyPrefs = useCallback((d: WorkspaceData): WorkspaceData => {
    try {
      const dark = localStorage.getItem(PREF_DARK);
      if (dark === '1' || dark === '0') d.dark_mode = dark === '1';
      else localStorage.setItem(PREF_DARK, d.dark_mode ? '1' : '0');
      const lang = localStorage.getItem(PREF_LANG);
      if (lang === 'en' || lang === 'vi') d.language = lang;
      else localStorage.setItem(PREF_LANG, d.language === 'vi' ? 'vi' : 'en');
    } catch {
      // localStorage unavailable — keep synced prefs.
    }
    return d;
  }, []);

  const persistLocal = useCallback(async (d: WorkspaceData) => {
    try {
      await idbSet(WORKSPACE_KEY, d);
      await idbSet(MTIME_KEY, nowSec());
    } catch {
      // IndexedDB unavailable — in-memory only.
    }
  }, []);

  const setSyncStatus = useCallback((status: SyncStatus | null) => {
    setUi((prev) => ({ ...prev, syncStatus: status }));
  }, []);

  const syncedStatus = useCallback(
    (changed: number, deleted: number): SyncStatus => {
      const lang = langFromCode(dataRef.current?.language);
      return {
        kind: 'info',
        text: trf(lang, 'Synced · {0} ({1} changes, {2} deleted)', [
          nowTime(),
          changed,
          deleted,
        ]),
      };
    },
    []
  );

  const forceLogout = useCallback(() => {
    try {
      localStorage.removeItem(AUTHED_KEY);
    } catch {
      // ignore
    }
    authRef.current = 'login';
    setAuthState('login');
  }, []);

  const flushSave = useCallback(
    async (snapshot: WorkspaceData) => {
      if (authRef.current !== 'ready') return;
      queuedRef.current = snapshot;
      if (savingRef.current) return;
      savingRef.current = true;
      while (queuedRef.current) {
        const snap = queuedRef.current;
        queuedRef.current = null;
        const lang = langFromCode(dataRef.current?.language);
        setUi((prev) => ({
          ...prev,
          syncing: true,
          syncStatus: { kind: 'warning', text: tr(lang, 'Saving changes…') },
        }));
        try {
          const res = await api.syncSave(snap, baselineRef.current);
          baselineRef.current = snap;
          try {
            await idbSet(BASELINE_KEY, snap);
          } catch {
            // ignore
          }
          setUi((prev) => ({
            ...prev,
            syncing: false,
            online: true,
            syncStatus: syncedStatus(res.report.changed, res.report.deleted),
          }));
        } catch (e) {
          if (e instanceof ApiError && e.status === 401) {
            forceLogout();
            break;
          }
          const msg = e instanceof ApiError ? e.message : String(e);
          setUi((prev) => ({
            ...prev,
            syncing: false,
            online: e instanceof ApiError && e.status === 0 ? false : prev.online,
            syncStatus: { kind: 'danger', text: trf(lang, 'Sync error: {0}', [msg]) },
          }));
          // Stop the loop on failure; the next mutation/online event retries.
          break;
        }
      }
      savingRef.current = false;
    },
    [syncedStatus, forceLogout]
  );

  const scheduleSave = useCallback(
    (snapshot: WorkspaceData) => {
      if (saveTimerRef.current) window.clearTimeout(saveTimerRef.current);
      saveTimerRef.current = window.setTimeout(() => {
        saveTimerRef.current = null;
        void flushSave(snapshot);
      }, 400);
    },
    [flushSave]
  );

  const mutate = useCallback(
    (fn: (d: WorkspaceData) => void) => {
      const current = dataRef.current;
      if (!current) return;
      const next = cloneData(current);
      fn(next);
      try {
        localStorage.setItem(PREF_DARK, next.dark_mode ? '1' : '0');
        localStorage.setItem(PREF_LANG, next.language === 'vi' ? 'vi' : 'en');
      } catch {
        // ignore
      }
      setData(next);
      void persistLocal(next);
      scheduleSave(next);
    },
    [persistLocal, scheduleSave, setData]
  );

  const loadWorkspace = useCallback(
    async (network: boolean) => {
      let cached: WorkspaceData | null = null;
      let baseline: WorkspaceData | null = null;
      let mtime: number | null = null;
      try {
        const rawCache = (await idbGet(WORKSPACE_KEY)) as WorkspaceData | undefined;
        if (rawCache) cached = applyPrefs(normalizeWorkspace(rawCache));
        const rawBase = (await idbGet(BASELINE_KEY)) as WorkspaceData | undefined;
        if (rawBase) baseline = normalizeWorkspace(rawBase);
        const rawMtime = (await idbGet(MTIME_KEY)) as number | undefined;
        if (typeof rawMtime === 'number') mtime = rawMtime;
      } catch {
        // ignore IDB errors
      }
      if (cached) setData(cached);

      if (!network) {
        const d = cached ?? applyPrefs(seededWorkspace());
        setData(d);
        baselineRef.current = cached ? baseline : null;
        setUi((prev) => ({
          ...prev,
          syncing: false,
          online: false,
          syncStatus: {
            kind: 'danger',
            text: trf(langFromCode(d.language), "Couldn't load from Turso: {0}", ['offline']),
          },
        }));
        return;
      }

      setUi((prev) => ({
        ...prev,
        syncing: true,
        syncStatus: { kind: 'warning', text: tr(langFromCode(cached?.language), 'Saving changes…') },
      }));
      try {
        const res = await api.syncLoad(cached, baseline, mtime);
        if (!res.data) {
          // Remote database is empty: seed a fresh workspace like desktop does.
          const d = applyPrefs(seededWorkspace());
          setData(d);
          void persistLocal(d);
          try {
            const saved = await api.syncSave(d, null);
            baselineRef.current = d;
            try {
              await idbSet(BASELINE_KEY, d);
            } catch {
              // ignore
            }
            setUi((prev) => ({
              ...prev,
              syncing: false,
              online: true,
              syncStatus: syncedStatus(saved.report.changed, saved.report.deleted),
            }));
          } catch (e) {
            const msg = e instanceof ApiError ? e.message : String(e);
            setUi((prev) => ({
              ...prev,
              syncing: false,
              online: e instanceof ApiError && e.status === 0 ? false : prev.online,
              syncStatus: {
                kind: 'danger',
                text: trf(langFromCode(d.language), 'Sync error: {0}', [msg]),
              },
            }));
          }
          return;
        }
        const d = applyPrefs(normalizeWorkspace(res.data));
        setData(d);
        baselineRef.current = d;
        void persistLocal(d);
        try {
          await idbSet(BASELINE_KEY, d);
        } catch {
          // ignore
        }
        const lang = langFromCode(d.language);
        const status: SyncStatus =
          res.action === 'pushed' && (res.report.changed > 0 || res.report.deleted > 0)
            ? syncedStatus(res.report.changed, res.report.deleted)
            : { kind: 'info', text: tr(lang, 'Synced with Turso') };
        setUi((prev) => ({ ...prev, syncing: false, online: true, syncStatus: status }));
      } catch (e) {
        if (e instanceof ApiError && e.status === 401) {
          forceLogout();
          return;
        }
        const msg = e instanceof ApiError ? e.message : String(e);
        const offline = e instanceof ApiError && e.status === 0;
        const fallback = cached ?? applyPrefs(seededWorkspace());
        if (!cached) setData(fallback);
        baselineRef.current = cached ? baseline : null;
        const lang = langFromCode(fallback.language);
        setUi((prev) => ({
          ...prev,
          syncing: false,
          online: offline ? false : prev.online,
          syncStatus: {
            kind: 'danger',
            text: trf(lang, "Couldn't load from Turso: {0}", [msg]),
          },
        }));
      }
    },
    [applyPrefs, persistLocal, setData, syncedStatus, forceLogout]
  );

  const syncNow = useCallback(async () => {
    if (syncingRef.current) return;
    syncingRef.current = true;
    const current = dataRef.current;
    const lang = langFromCode(current?.language);
    setUi((prev) => ({
      ...prev,
      syncing: true,
      syncStatus: { kind: 'warning', text: tr(lang, 'Saving changes…') },
    }));
    try {
      const res = await api.syncLoad(current, baselineRef.current, nowSec());
      if (res.data) {
        const d = applyPrefs(normalizeWorkspace(res.data));
        setData(d);
        baselineRef.current = d;
        void persistLocal(d);
        try {
          await idbSet(BASELINE_KEY, d);
        } catch {
          // ignore
        }
        const l = langFromCode(d.language);
        const status: SyncStatus =
          res.action === 'pushed' && (res.report.changed > 0 || res.report.deleted > 0)
            ? syncedStatus(res.report.changed, res.report.deleted)
            : { kind: 'info', text: tr(l, 'Synced with Turso') };
        setUi((prev) => ({ ...prev, syncing: false, online: true, syncStatus: status }));
      } else {
        setUi((prev) => ({
          ...prev,
          syncing: false,
          syncStatus: { kind: 'info', text: tr(lang, 'Synced with Turso') },
        }));
      }
    } catch (e) {
      if (e instanceof ApiError && e.status === 401) {
        forceLogout();
        return;
      }
      const msg = e instanceof ApiError ? e.message : String(e);
      setUi((prev) => ({
        ...prev,
        syncing: false,
        online: e instanceof ApiError && e.status === 0 ? false : prev.online,
        syncStatus: {
          kind: 'danger',
          text: trf(lang, "Couldn't load from Turso: {0}", [msg]),
        },
      }));
    } finally {
      syncingRef.current = false;
    }
  }, [applyPrefs, persistLocal, setData, syncedStatus, forceLogout]);

  // Initial boot: check session, then load/sync workspace.
  useEffect(() => {
    let cancelled = false;
    (async () => {
      let online = true;
      let authed = false;
      try {
        const me = await api.me();
        authed = me.authenticated;
        if (me.email) setSessionEmail(me.email);
      } catch (e) {
        if (e instanceof ApiError && e.status === 401) {
          authed = false;
        } else {
          online = false;
          try {
            authed = localStorage.getItem(AUTHED_KEY) === '1';
          } catch {
            authed = false;
          }
        }
      }
      if (cancelled) return;
      if (!authed) {
        setUi((prev) => ({ ...prev, online }));
        setAuthState('login');
        return;
      }
      try {
        localStorage.setItem(AUTHED_KEY, '1');
      } catch {
        // ignore
      }
      setUi((prev) => ({ ...prev, online }));
      await loadWorkspace(online);
      if (cancelled) return;
      authRef.current = 'ready';
      setAuthState('ready');
    })();
    return () => {
      cancelled = true;
    };
  }, [loadWorkspace]);

  // Periodic pull every 30s (same as desktop), plus online/visibility events.
  useEffect(() => {
    if (authState !== 'ready') return;
    const tick = window.setInterval(() => {
      const u = uiRef.current;
      if (!u.online || u.modal !== null || document.hidden) return;
      if (savingRef.current || saveTimerRef.current !== null) return;
      if (!dataRef.current) return;
      void syncNow();
    }, 30000);

    const onOnline = () => {
      setUi((prev) => ({ ...prev, online: true }));
      if (dataRef.current) void syncNow();
    };
    const onOffline = () => setUi((prev) => ({ ...prev, online: false }));
    const onVisibility = () => {
      // Only flush when there are unsaved edits waiting for the debounce timer.
      if (document.hidden && dataRef.current && saveTimerRef.current !== null) {
        window.clearTimeout(saveTimerRef.current);
        saveTimerRef.current = null;
        void flushSave(dataRef.current);
      }
    };
    window.addEventListener('online', onOnline);
    window.addEventListener('offline', onOffline);
    document.addEventListener('visibilitychange', onVisibility);
    return () => {
      window.clearInterval(tick);
      window.removeEventListener('online', onOnline);
      window.removeEventListener('offline', onOffline);
      document.removeEventListener('visibilitychange', onVisibility);
    };
  }, [authState, flushSave, syncNow]);

  // Refresh theme colors on <html>.
  const darkMode = data?.dark_mode ?? true;
  useEffect(() => {
    document.documentElement.dataset.theme = darkMode ? 'dark' : 'light';
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.setAttribute('content', darkMode ? '#070B14' : '#EEF1F8');
  }, [darkMode]);

  // Check AI Search availability once logged in.
  useEffect(() => {
    if (authState !== 'ready') return;
    let cancelled = false;
    api
      .aiSearch('')
      .then((res) => {
        if (!cancelled) setAiSearchAvailable(Boolean(res.available));
      })
      .catch(() => {
        if (!cancelled) setAiSearchAvailable(false);
      });
    return () => {
      cancelled = true;
    };
  }, [authState]);

  const login = useCallback(
    async (email: string, password: string): Promise<string | null> => {
      try {
        const res = await api.login(email, password);
        setSessionEmail(res.email || email.trim().toLowerCase());
        setAuthState('loading');
        try {
          localStorage.setItem(AUTHED_KEY, '1');
        } catch {
          // ignore
        }
        await loadWorkspace(true);
        authRef.current = 'ready';
        setAuthState('ready');
        return null;
      } catch (e) {
        return e instanceof ApiError ? e.message : String(e);
      }
    },
    [loadWorkspace]
  );

  const logout = useCallback(async () => {
    try {
      await api.logout();
    } catch {
      // ignore
    }
    setSessionEmail('');
    forceLogout();
  }, [forceLogout]);

  const changeEmail = useCallback(
    async (currentPassword: string, newEmail: string): Promise<string | null> => {
      try {
        const res = await api.changeEmail(currentPassword, newEmail);
        setSessionEmail(res.email);
        mutate((d) => {
          if (d.user) d.user.email = res.email;
        });
        return null;
      } catch (e) {
        return e instanceof ApiError ? e.message : String(e);
      }
    },
    [mutate]
  );

  const changePassword = useCallback(
    async (currentPassword: string, newPassword: string): Promise<string | null> => {
      try {
        await api.changePassword(currentPassword, newPassword);
        return null;
      } catch (e) {
        return e instanceof ApiError ? e.message : String(e);
      }
    },
    []
  );

  const copyText = useCallback(
    async (text: string) => {
      try {
        if (navigator.clipboard && window.isSecureContext) {
          await navigator.clipboard.writeText(text);
        } else {
          const ta = document.createElement('textarea');
          ta.value = text;
          ta.style.position = 'fixed';
          ta.style.opacity = '0';
          document.body.appendChild(ta);
          ta.select();
          document.execCommand('copy');
          ta.remove();
        }
        const lang = langFromCode(dataRef.current?.language);
        showToast(tr(lang, 'Copied to clipboard'));
      } catch {
        showToast('Copy failed', 'danger');
      }
    },
    [showToast]
  );

  const currentUid = useCallback(() => dataRef.current?.user?.uid || 'local_user', []);
  const currentUserName = useCallback(() => {
    const lang = langFromCode(dataRef.current?.language);
    return dataRef.current?.user?.display_name || tr(lang, 'You');
  }, []);

  const boardLabels = useCallback((): BoardLabel[] => {
    return dataRef.current?.boards[0]?.labels ?? [];
  }, []);

  const resolveLabel = useCallback((id: string): { name: string; color: string } | null => {
    const d = dataRef.current;
    if (!d) return null;
    for (const b of d.boards) {
      const l = b.labels.find((x) => x.id === id);
      if (l) return { name: l.name, color: l.color };
    }
    return null;
  }, []);

  const resolveProject = useCallback((id: string): { name: string; color: string } | null => {
    const d = dataRef.current;
    if (!d || !id) return null;
    const p = d.projects.find((x) => x.id === id);
    if (!p) return null;
    return { name: p.name, color: p.color };
  }, []);

  const search = useCallback((query: string): SearchResults => {
    const d = dataRef.current;
    if (!d) return searchWorkspace(normalizeWorkspace({}), '');
    return searchWorkspace(d, query);
  }, []);

  const deleteAttachment = useCallback(
    (target: AttachmentTarget, attId: string) => {
      let removedUrl: string | null = null;
      mutate((d) => {
        const now = nowSec();
        if (target.kind === 'card') {
          const card = d.cards.find((c) => c.id === target.id);
          if (card) {
            const att = card.attachments.find((a) => a.id === attId);
            removedUrl = att?.url || null;
            card.attachments = card.attachments.filter((a) => a.id !== attId);
            card.updated_at = now;
          }
        } else if (target.kind === 'note') {
          const note = d.notes.find((n) => n.id === target.id);
          if (note) {
            const att = note.attachments.find((a) => a.id === attId);
            removedUrl = att?.url || null;
            note.attachments = note.attachments.filter((a) => a.id !== attId);
            note.updated_at = now;
          }
        }
      });
      if (removedUrl) void api.deleteFileByUrl(removedUrl);
    },
    [mutate]
  );

  const fallbackData = useMemo(
    () =>
      normalizeWorkspace({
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
      }),
    []
  );

  const value = useMemo<AppContextValue>(() => {
    const d = data ?? fallbackData;
    return {
      authState,
      data: d,
      lang: langFromCode(d.language),
      ui,
      patchUi,
      openModal,
      closeModal,
      mutate,
      syncNow,
      login,
      logout,
      sessionEmail,
      changeEmail,
      changePassword,
      toast,
      showToast,
      copyText,
      currentUid,
      currentUserName,
      boardLabels,
      resolveLabel,
      resolveProject,
      search,
      deleteAttachment,
      aiSearchAvailable,
      setAiSearchAvailable,
    };
  }, [
    authState,
    data,
    fallbackData,
    ui,
    patchUi,
    openModal,
    closeModal,
    mutate,
    syncNow,
    login,
    logout,
    sessionEmail,
    changeEmail,
    changePassword,
    toast,
    showToast,
    copyText,
    currentUid,
    currentUserName,
    boardLabels,
    resolveLabel,
    resolveProject,
    search,
    deleteAttachment,
    aiSearchAvailable,
  ]);

  return <AppContext.Provider value={value}>{children}</AppContext.Provider>;
}
