import type {
  Account,
  AccountType,
  Attachment,
  Board,
  BoardCard,
  BoardLabel,
  Bookmark,
  BookmarkCollection,
  BookmarkContentType,
  CardComment,
  CardPriority,
  ChecklistItem,
  Contact,
  Note,
  Project,
  WorkspaceData,
} from './types';
import {
  ACCOUNT_TYPE_COLORS,
  BOARD_LABELS,
  BOOKMARK_TYPES,
  CONTACT_CHANNELS,
  type ContactChannel,
} from './constants';

export function uid(): string {
  if (typeof crypto !== 'undefined' && 'randomUUID' in crypto) return crypto.randomUUID();
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, (c) => {
    const r = (Math.random() * 16) | 0;
    const v = c === 'x' ? r : (r & 0x3) | 0x8;
    return v.toString(16);
  });
}

export function nowSec(): number {
  return Math.floor(Date.now() / 1000);
}

export function todayStr(): string {
  const d = new Date();
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${y}-${m}-${day}`;
}

export type DueState = 'none' | 'completed' | 'overdue' | 'today' | 'upcoming';

export function getDueState(dueDate: string, isCompleted: boolean): DueState {
  if (!dueDate) return 'none';
  if (isCompleted) return 'completed';
  const today = todayStr();
  if (dueDate < today) return 'overdue';
  if (dueDate === today) return 'today';
  return 'upcoming';
}

export function getInitials(name: string): string {
  const cleaned = (name || '').trim();
  if (!cleaned) return 'BN';
  const parts = cleaned.split(/\s+/);
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
  const first = parts[0][0] || 'B';
  const last = parts[parts.length - 1][0] || 'N';
  return `${first}${last}`.toUpperCase();
}

export function hexToColor(hex: string | undefined, fallback = '#8B7CFF'): string {
  const clean = (hex || '').trim().replace(/^#/, '');
  if (/^[0-9a-fA-F]{6}$/.test(clean)) return `#${clean}`;
  return fallback;
}

export function formatSize(bytes: number): string {
  const KB = 1024;
  const MB = KB * 1024;
  if (bytes >= MB) return `${(bytes / MB).toFixed(1)} MB`;
  if (bytes >= KB) return `${Math.round(bytes / KB)} KB`;
  return `${bytes} B`;
}

export function truncateTitle(s: string, max: number): string {
  const chars = Array.from(s || '');
  if (chars.length <= max) return s;
  return chars.slice(0, Math.max(0, max - 1)).join('') + '…';
}

// ---------- Bookmark helpers (port of models/bookmark.rs) ----------

export function sanitizeHttpUrl(raw: string): string | null {
  const trimmed = (raw || '').replace(/[\r\n\t]/g, '').trim();
  if (!trimmed) return null;
  const hasScheme =
    trimmed.toLowerCase().startsWith('http://') || trimmed.toLowerCase().startsWith('https://');
  const candidate = hasScheme ? trimmed : `https://${trimmed}`;
  const afterScheme = candidate.startsWith('https://')
    ? candidate.slice('https://'.length)
    : candidate.startsWith('http://')
      ? candidate.slice('http://'.length)
      : null;
  if (afterScheme === null) return null;
  const host = afterScheme.split('/')[0] || '';
  if (!host) return null;
  if (host !== 'localhost' && !host.includes('.')) return null;
  return Array.from(candidate).slice(0, 2000).join('');
}

export function extractDomain(url: string): string {
  const afterScheme = url.replace(/^https?:\/\//, '');
  const host = afterScheme.split('/')[0] || '';
  const noPort = host.split(':')[0] || '';
  const noWww = noPort.replace(/^www\./, '');
  return Array.from(noWww).slice(0, 200).join('');
}

export function normalizeTags(tags: string[]): string[] {
  const seen: string[] = [];
  for (const t of tags) {
    const cleaned = Array.from(t.trim().replace(/^#/, '').toLowerCase()).slice(0, 40).join('');
    if (cleaned && !seen.includes(cleaned)) {
      seen.push(cleaned);
      if (seen.length >= 8) break;
    }
  }
  return seen;
}

// ---------- Contact channel URLs (port of models/contact.rs) ----------

export function contactChannelValue(c: Contact, ch: ContactChannel): string {
  return c[ch] || '';
}

export function contactChannelUrl(value: string, ch: ContactChannel): string | null {
  const raw = (value || '').trim();
  if (!raw) return null;
  if (raw.startsWith('http://') || raw.startsWith('https://')) return raw;
  const digits = raw.replace(/[^0-9]/g, '');
  const handle = raw.replace(/^@+/, '');
  switch (ch) {
    case 'phone':
      return `tel:${raw}`;
    case 'facebook':
      return `https://facebook.com/${handle}`;
    case 'telegram':
      return `https://t.me/${handle}`;
    case 'zalo':
      return `https://zalo.me/${digits.length >= 8 ? digits : handle}`;
    case 'whatsapp':
      return `https://wa.me/${digits.length >= 8 ? digits : handle}`;
    case 'instagram':
      return `https://instagram.com/${handle}`;
    case 'twitter':
      return `https://x.com/${handle}`;
  }
}

// ---------- Defaults / normalization ----------

export function defaultBoardLabels(): BoardLabel[] {
  return BOARD_LABELS.map((l) => ({ ...l }));
}

export function defaultAccountTypeSeeds(ownerId: string, now: number): AccountType[] {
  const seeds: [string, string][] = [
    ['Cá nhân', '#0F766E'],
    ['Công việc', '#1D63D8'],
    ['Tài chính', '#B45309'],
    ['Mạng xã hội', '#BE123C'],
    ['Khác', '#475569'],
  ];
  return seeds.map(([name, color], i) => ({
    id: `atype_${ownerId}_${i}`,
    owner_id: ownerId,
    name,
    color,
    position: (i + 1) * 1000,
    created_at: now,
    updated_at: now,
  }));
}

function asString(v: unknown, fallback = ''): string {
  return typeof v === 'string' ? v : fallback;
}

function asNumber(v: unknown, fallback = 0): number {
  return typeof v === 'number' && Number.isFinite(v) ? v : fallback;
}

function asBool(v: unknown, fallback = false): boolean {
  return typeof v === 'boolean' ? v : fallback;
}

function normalizeAttachments(list: unknown): Attachment[] {
  if (!Array.isArray(list)) return [];
  return list
    .filter((a) => a && typeof a === 'object')
    .map((a: any, i) => ({
      id: asString(a.id, `att_${i}`),
      owner_id: asString(a.owner_id, 'local_user'),
      url: asString(a.url),
      file_name: asString(a.file_name, 'file'),
      mime_type: asString(a.mime_type, 'application/octet-stream'),
      size: asNumber(a.size),
      created_at: asNumber(a.created_at),
      updated_at: asNumber(a.updated_at),
    }));
}

function normalizeLabel(l: any): BoardLabel {
  return {
    id: asString(l?.id),
    name: asString(l?.name),
    color: hexToColor(asString(l?.color, ''), '#8B7CFF'),
  };
}

/** Apply serde defaults + desktop migrations to raw workspace JSON. */
export function normalizeWorkspace(raw: any): WorkspaceData {
  const src = raw && typeof raw === 'object' ? raw : {};
  const now = nowSec();

  const projects: Project[] = (Array.isArray(src.projects) ? src.projects : []).map((p: any) => ({
    id: asString(p?.id),
    owner_id: asString(p?.owner_id, 'local_user'),
    name: asString(p?.name),
    description: asString(p?.description),
    color: asString(p?.color, '#0F766E'),
    is_default: asBool(p?.is_default),
    tags: Array.isArray(p?.tags) ? p.tags.map((t: unknown) => String(t)) : [],
    archived: asBool(p?.archived),
    position: asNumber(p?.position),
    created_at: asNumber(p?.created_at),
    updated_at: asNumber(p?.updated_at),
  }));

  const boards: Board[] = (Array.isArray(src.boards) ? src.boards : []).map((b: any) => ({
    id: asString(b?.id),
    title: asString(b?.title),
    description: asString(b?.description),
    owner_id: asString(b?.owner_id, 'local_user'),
    background_type: ['color', 'gradient', 'image'].includes(b?.background_type)
      ? b.background_type
      : 'image',
    background_value: asString(
      b?.background_value,
      'assets/images/board_cover_mountain_mist_1798332410293.jpg'
    ),
    starred: asBool(b?.starred),
    archived: asBool(b?.archived),
    position: asNumber(b?.position),
    labels: Array.isArray(b?.labels) ? b.labels.map(normalizeLabel) : [],
    labels_seeded: asBool(b?.labels_seeded),
    created_at: asNumber(b?.created_at),
    updated_at: asNumber(b?.updated_at),
  }));

  const lists = (Array.isArray(src.lists) ? src.lists : []).map((l: any) => ({
    id: asString(l?.id),
    board_id: asString(l?.board_id),
    owner_id: asString(l?.owner_id, 'local_user'),
    title: asString(l?.title),
    position: asNumber(l?.position),
    wip_limit: asNumber(l?.wip_limit),
    archived: asBool(l?.archived),
    created_at: asNumber(l?.created_at),
    updated_at: asNumber(l?.updated_at),
  }));

  const cards: BoardCard[] = (Array.isArray(src.cards) ? src.cards : []).map((c: any) => {
    const priority: CardPriority = ['low', 'medium', 'high', 'urgent'].includes(c?.priority)
      ? c.priority
      : 'medium';
    return {
      id: asString(c?.id),
      board_id: asString(c?.board_id),
      list_id: asString(c?.list_id),
      project_id: asString(c?.project_id),
      owner_id: asString(c?.owner_id, 'local_user'),
      title: asString(c?.title),
      description: asString(c?.description),
      position: asNumber(c?.position),
      priority,
      label_ids: Array.isArray(c?.label_ids) ? c.label_ids.map((x: unknown) => String(x)) : [],
      attached_bookmark_ids: Array.isArray(c?.attached_bookmark_ids)
        ? c.attached_bookmark_ids.map((x: unknown) => String(x))
        : [],
      due_date: asString(c?.due_date),
      is_completed: asBool(c?.is_completed),
      assignee_name: asString(c?.assignee_name),
      checklist_total: asNumber(c?.checklist_total),
      checklist_done: asNumber(c?.checklist_done),
      comment_count: asNumber(c?.comment_count),
      attachments: normalizeAttachments(c?.attachments),
      archived: asBool(c?.archived),
      created_at: asNumber(c?.created_at),
      updated_at: asNumber(c?.updated_at),
    };
  });

  const checklists: ChecklistItem[] = (Array.isArray(src.checklists) ? src.checklists : []).map(
    (i: any) => ({
      id: asString(i?.id),
      board_id: asString(i?.board_id),
      card_id: asString(i?.card_id),
      owner_id: asString(i?.owner_id, 'local_user'),
      text: asString(i?.text),
      done: asBool(i?.done),
      position: asNumber(i?.position),
      created_at: asNumber(i?.created_at),
      updated_at: asNumber(i?.updated_at),
    })
  );

  const comments: CardComment[] = (Array.isArray(src.comments) ? src.comments : []).map(
    (c: any) => ({
      id: asString(c?.id),
      board_id: asString(c?.board_id),
      card_id: asString(c?.card_id),
      owner_id: asString(c?.owner_id, 'local_user'),
      author_name: asString(c?.author_name),
      text: asString(c?.text),
      created_at: asNumber(c?.created_at),
      updated_at: asNumber(c?.updated_at),
    })
  );

  const collections: BookmarkCollection[] = (Array.isArray(src.collections)
    ? src.collections
    : []
  ).map((c: any) => ({
    id: asString(c?.id),
    owner_id: asString(c?.owner_id, 'local_user'),
    name: asString(c?.name),
    color: asString(c?.color, '#1D63D8'),
    position: asNumber(c?.position),
    created_at: asNumber(c?.created_at),
    updated_at: asNumber(c?.updated_at),
  }));

  const bookmarks: Bookmark[] = (Array.isArray(src.bookmarks) ? src.bookmarks : []).map(
    (b: any) => {
      const contentType: BookmarkContentType = BOOKMARK_TYPES.some(
        (t) => t.id === b?.content_type
      )
        ? b.content_type
        : 'link';
      const meta = BOOKMARK_TYPES.find((t) => t.id === contentType)!;
      return {
        id: asString(b?.id),
        owner_id: asString(b?.owner_id, 'local_user'),
        url: asString(b?.url),
        domain: asString(b?.domain),
        title: asString(b?.title),
        excerpt: asString(b?.excerpt),
        collection_id: asString(b?.collection_id),
        content_type: contentType,
        tags: Array.isArray(b?.tags) ? b.tags.map((t: unknown) => String(t)) : [],
        cover_color: asString(b?.cover_color, meta.color),
        favorite: asBool(b?.favorite),
        attachments: normalizeAttachments(b?.attachments),
        archived: asBool(b?.archived),
        created_at: asNumber(b?.created_at),
        updated_at: asNumber(b?.updated_at),
      };
    }
  );

  const notes: Note[] = (Array.isArray(src.notes) ? src.notes : []).map((n: any) => ({
    id: asString(n?.id),
    owner_id: asString(n?.owner_id, 'local_user'),
    title: asString(n?.title),
    content: asString(n?.content),
    checklist: (Array.isArray(n?.checklist) ? n.checklist : []).map((i: any) => ({
      id: asString(i?.id),
      text: asString(i?.text),
      done: asBool(i?.done),
      position: asNumber(i?.position),
    })),
    attachments: normalizeAttachments(n?.attachments),
    color: asString(n?.color, '#1D63D8'),
    pinned: asBool(n?.pinned),
    archived: asBool(n?.archived),
    created_at: asNumber(n?.created_at),
    updated_at: asNumber(n?.updated_at),
  }));

  const contacts: Contact[] = (Array.isArray(src.contacts) ? src.contacts : []).map((c: any) => ({
    id: asString(c?.id),
    owner_id: asString(c?.owner_id, 'local_user'),
    name: asString(c?.name),
    nickname: asString(c?.nickname),
    company: asString(c?.company),
    address: asString(c?.address),
    phone: asString(c?.phone),
    facebook: asString(c?.facebook),
    telegram: asString(c?.telegram),
    zalo: asString(c?.zalo),
    whatsapp: asString(c?.whatsapp),
    instagram: asString(c?.instagram),
    twitter: asString(c?.twitter),
    color: asString(c?.color, '#1D63D8'),
    group: asString(c?.group, 'other'),
    favorite: asBool(c?.favorite),
    attachments: normalizeAttachments(c?.attachments),
    archived: asBool(c?.archived),
    created_at: asNumber(c?.created_at),
    updated_at: asNumber(c?.updated_at),
  }));

  const account_types: AccountType[] = (Array.isArray(src.account_types)
    ? src.account_types
    : []
  ).map((t: any) => ({
    id: asString(t?.id),
    owner_id: asString(t?.owner_id, 'local_user'),
    name: asString(t?.name),
    color: asString(t?.color, '#1D63D8'),
    position: asNumber(t?.position),
    created_at: asNumber(t?.created_at),
    updated_at: asNumber(t?.updated_at),
  }));

  const accounts: Account[] = (Array.isArray(src.accounts) ? src.accounts : []).map((a: any) => ({
    id: asString(a?.id),
    owner_id: asString(a?.owner_id, 'local_user'),
    name: asString(a?.name),
    username: asString(a?.username),
    password: asString(a?.password),
    url: asString(a?.url),
    app: asString(a?.app),
    password_hint: asString(a?.password_hint),
    sec_q1: asString(a?.sec_q1),
    sec_a1: asString(a?.sec_a1),
    sec_q2: asString(a?.sec_q2),
    sec_a2: asString(a?.sec_a2),
    sec_q3: asString(a?.sec_q3),
    sec_a3: asString(a?.sec_a3),
    backup_codes: asString(a?.backup_codes),
    login_code: asString(a?.login_code),
    notes: asString(a?.notes),
    attachments: normalizeAttachments(a?.attachments),
    type_id: asString(a?.type_id),
    favorite: asBool(a?.favorite),
    archived: asBool(a?.archived),
    created_at: asNumber(a?.created_at),
    updated_at: asNumber(a?.updated_at),
  }));

  const userRaw = src.user;
  const user =
    userRaw && typeof userRaw === 'object'
      ? {
          uid: asString(userRaw.uid, 'local_user'),
          display_name: asString(userRaw.display_name, 'Puleeno'),
          email: asString(userRaw.email, 'local@boardmark.app'),
        }
      : null;

  const data: WorkspaceData = {
    user,
    projects,
    boards,
    lists,
    cards,
    checklists,
    comments,
    collections,
    bookmarks,
    notes,
    contacts,
    accounts,
    account_types,
    dark_mode: asBool(src.dark_mode, true),
    language: asString(src.language, 'en'),
  };

  ensureAccountTypes(data, now);
  ensureBoardLabels(data);
  normalizeSingleBoard(data, now);
  return data;
}

export function ensureAccountTypes(data: WorkspaceData, now = nowSec()) {
  if (!data.account_types.length) {
    const owner = data.user?.uid || 'local_user';
    data.account_types = defaultAccountTypeSeeds(owner, now);
  }
}

export function ensureBoardLabels(data: WorkspaceData) {
  for (const board of data.boards) {
    if (board.labels_seeded) continue;
    if (!board.labels.length) board.labels = defaultBoardLabels();
    board.labels_seeded = true;
  }
}

/** Desktop uses exactly one board: keep the first non-archived and re-point children. */
export function normalizeSingleBoard(data: WorkspaceData, now = nowSec()) {
  if (!data.boards.length) {
    data.boards.push({
      id: 'main',
      title: 'Workspace',
      description: '',
      owner_id: data.user?.uid || 'local_user',
      background_type: 'image',
      background_value: 'assets/images/board_cover_mountain_mist_1798332410293.jpg',
      starred: true,
      archived: false,
      position: 1000,
      labels: defaultBoardLabels(),
      labels_seeded: true,
      created_at: now,
      updated_at: now,
    });
  }
  const openIdx = data.boards.findIndex((b) => !b.archived);
  if (openIdx > 0) {
    const [b] = data.boards.splice(openIdx, 1);
    data.boards.unshift(b);
  }
  const mainId = data.boards[0].id;
  data.boards = data.boards.slice(0, 1);
  for (const l of data.lists) l.board_id = mainId;
  for (const c of data.cards) c.board_id = mainId;
  for (const i of data.checklists) i.board_id = mainId;
  for (const c of data.comments) c.board_id = mainId;
}

/** Fresh seeded workspace, matching the desktop WorkspaceData::seeded defaults. */
export function seededWorkspace(): WorkspaceData {
  const now = nowSec();
  const uidStr = 'local_user';
  const boardId = `main_${uidStr}`;
  const lifeProjId = `life_${uidStr}`;
  const workProjId = `work_${uidStr}`;
  const projects: Project[] = [
    {
      id: lifeProjId,
      owner_id: uidStr,
      name: 'Cá nhân & Đời sống',
      description: 'Các công việc cá nhân, học tập và kế hoạch hàng ngày',
      color: '#0F766E',
      is_default: true,
      tags: ['cá nhân'],
      archived: false,
      position: 1000,
      created_at: now,
      updated_at: now,
    },
    {
      id: workProjId,
      owner_id: uidStr,
      name: 'Sản phẩm Boardmark',
      description: 'Phát triển ứng dụng quản lý công việc & dấu trang',
      color: '#1D63D8',
      is_default: false,
      tags: ['công ty', 'sản phẩm'],
      archived: false,
      position: 2000,
      created_at: now,
      updated_at: now,
    },
  ];
  const boards: Board[] = [
    {
      id: boardId,
      title: 'Không gian làm việc chính',
      description: 'Bảng Kanban tổng hợp công việc và dự án',
      owner_id: uidStr,
      background_type: 'image',
      background_value: 'assets/images/board_cover_mountain_mist_1798332410293.jpg',
      starred: true,
      archived: false,
      position: 1000,
      labels: defaultBoardLabels(),
      labels_seeded: true,
      created_at: now,
      updated_at: now,
    },
  ];
  const listTodo = uid();
  const listDoing = uid();
  const listReview = uid();
  const listDone = uid();
  const lists = [
    { id: listTodo, title: 'Cần làm', position: 1000, wip_limit: 0 },
    { id: listDoing, title: 'Đang thực hiện', position: 2000, wip_limit: 3 },
    { id: listReview, title: 'Đang kiểm tra', position: 3000, wip_limit: 0 },
    { id: listDone, title: 'Hoàn thành', position: 4000, wip_limit: 0 },
  ].map((l) => ({
    ...l,
    board_id: boardId,
    owner_id: uidStr,
    archived: false,
    created_at: now,
    updated_at: now,
  }));
  const d = new Date();
  const fmt = (dt: Date) =>
    `${dt.getFullYear()}-${String(dt.getMonth() + 1).padStart(2, '0')}-${String(dt.getDate()).padStart(2, '0')}`;
  const today = fmt(d);
  const tomorrow = fmt(new Date(d.getTime() + 86400000));
  const nextWeek = fmt(new Date(d.getTime() + 5 * 86400000));
  const card1 = uid();
  const card2 = uid();
  const card3 = uid();
  const card4 = uid();
  const cardBase = {
    board_id: boardId,
    owner_id: uidStr,
    attached_bookmark_ids: [] as string[],
    checklist_total: 0,
    checklist_done: 0,
    comment_count: 0,
    attachments: [] as Attachment[],
    archived: false,
    created_at: now,
    updated_at: now,
  };
  const cards: BoardCard[] = [
    {
      ...cardBase,
      id: card1,
      list_id: listTodo,
      project_id: workProjId,
      title: 'Thiết kế giao diện bảng Kanban & Dấu trang',
      description: 'Hoàn thiện bố cục tối giản, hỗ trợ lọc theo dự án và nhãn màu.',
      position: 1000,
      priority: 'high',
      label_ids: ['design', 'product'],
      due_date: today,
      is_completed: false,
      assignee_name: 'Puleeno',
      checklist_total: 2,
      checklist_done: 1,
      comment_count: 1,
    },
    {
      ...cardBase,
      id: card2,
      list_id: listDoing,
      project_id: workProjId,
      title: 'Chuyển đổi ứng dụng sang Rust & Iced',
      description: 'Xây dựng ứng dụng desktop native hiệu năng cao bằng Rust và thư viện Iced.',
      position: 1000,
      priority: 'urgent',
      label_ids: ['engineering', 'launch'],
      due_date: tomorrow,
      is_completed: false,
      assignee_name: 'Puleeno',
    },
    {
      ...cardBase,
      id: card3,
      list_id: listReview,
      project_id: lifeProjId,
      title: 'Tổng hợp tài liệu tham khảo UI/UX',
      description: 'Lưu các bài viết hay vào mục Dấu trang để tiện tra cứu.',
      position: 1000,
      priority: 'medium',
      label_ids: ['research'],
      due_date: nextWeek,
      is_completed: false,
      assignee_name: 'Puleeno',
    },
    {
      ...cardBase,
      id: card4,
      list_id: listDone,
      project_id: lifeProjId,
      title: 'Khởi tạo không gian làm việc Boardmark',
      description: 'Thiết lập cấu trúc dữ liệu và lưu trữ Turso.',
      position: 1000,
      priority: 'low',
      label_ids: ['qa'],
      due_date: today,
      is_completed: true,
      assignee_name: 'Puleeno',
    },
  ];
  const checklists: ChecklistItem[] = [
    {
      id: uid(),
      board_id: boardId,
      card_id: card1,
      owner_id: uidStr,
      text: 'Xác định bảng màu chính',
      done: true,
      position: 1000,
      created_at: now,
      updated_at: now,
    },
    {
      id: uid(),
      board_id: boardId,
      card_id: card1,
      owner_id: uidStr,
      text: 'Kiểm tra hiển thị trên màn hình desktop',
      done: false,
      position: 2000,
      created_at: now,
      updated_at: now,
    },
  ];
  const comments: CardComment[] = [
    {
      id: uid(),
      board_id: boardId,
      card_id: card1,
      owner_id: uidStr,
      author_name: 'Puleeno',
      text: 'Đã kết nối cơ sở dữ liệu Turso.',
      created_at: now,
      updated_at: now,
    },
  ];
  const colDev = uid();
  const colDesign = uid();
  const collections: BookmarkCollection[] = [
    {
      id: colDev,
      owner_id: uidStr,
      name: 'Rust & Iced',
      color: '#1D63D8',
      position: 1000,
      created_at: now,
      updated_at: now,
    },
    {
      id: colDesign,
      owner_id: uidStr,
      name: 'Cảm hứng Thiết kế',
      color: '#0F766E',
      position: 2000,
      created_at: now,
      updated_at: now,
    },
  ];
  const bmBase = {
    owner_id: uidStr,
    favorite: true,
    attachments: [] as Attachment[],
    archived: false,
    created_at: now,
    updated_at: now,
  };
  const bookmarks: Bookmark[] = [
    {
      ...bmBase,
      id: uid(),
      url: 'https://iced.rs',
      domain: 'iced.rs',
      title: 'Iced - A cross-platform GUI library for Rust',
      excerpt: 'Thư viện giao diện người dùng đa nền tảng viết bằng Rust theo kiến trúc Elm.',
      collection_id: colDev,
      content_type: 'link',
      tags: ['rust', 'gui'],
      cover_color: '#1D63D8',
    },
    {
      ...bmBase,
      id: uid(),
      url: 'https://turso.tech',
      domain: 'turso.tech',
      title: 'Turso - SQLite for Production',
      excerpt: 'Cơ sở dữ liệu libSQL phân tán cho ứng dụng hiện đại.',
      collection_id: '',
      content_type: 'document',
      tags: ['turso', 'database'],
      cover_color: '#0F766E',
    },
  ];
  const notes: Note[] = [
    {
      id: uid(),
      owner_id: uidStr,
      title: 'Ghi chú chào mừng Boardmark',
      content:
        'Đây là nơi lưu nhanh ý tưởng, tài liệu cuộc họp và ghi chú cá nhân.\n\nMọi thay đổi đều được lưu tự động vào local SQLite và đồng bộ lên Turso.',
      checklist: [],
      attachments: [],
      color: '#1D63D8',
      pinned: true,
      archived: false,
      created_at: now,
      updated_at: now,
    },
  ];
  const contacts: Contact[] = [
    {
      id: uid(),
      owner_id: uidStr,
      name: 'Nguyễn Văn An',
      nickname: 'An',
      company: 'Công ty ABC',
      address: '123 Nguyễn Huệ, Quận 1, TP.HCM',
      phone: '0901234567',
      facebook: 'an.nguyen',
      telegram: 'an_nguyen',
      zalo: '0901234567',
      whatsapp: '+84901234567',
      instagram: 'an.nguyen',
      twitter: 'annguyen',
      color: '#1D63D8',
      group: 'partner',
      favorite: true,
      attachments: [],
      archived: false,
      created_at: now,
      updated_at: now,
    },
  ];
  const data: WorkspaceData = {
    user: { uid: uidStr, display_name: 'Puleeno', email: 'local@boardmark.app' },
    projects,
    boards,
    lists,
    cards,
    checklists,
    comments,
    collections,
    bookmarks,
    notes,
    contacts,
    accounts: [],
    account_types: defaultAccountTypeSeeds(uidStr, now),
    dark_mode: true,
    language: 'en',
  };
  return data;
}

// ---------- Trello import (port of trello_import.rs) ----------

export interface ImportedTrelloData {
  lists: WorkspaceData['lists'];
  cards: WorkspaceData['cards'];
  checklists: WorkspaceData['checklists'];
  boardId: string;
}

export function parseTrelloJson(
  jsonStr: string,
  ownerId: string,
  defaultProjectId: string
): ImportedTrelloData {
  let value: any;
  try {
    value = JSON.parse(jsonStr);
  } catch (e) {
    throw new Error(`Failed to parse Trello JSON: ${String(e)}`);
  }
  if (!value || (value.lists === undefined && value.cards === undefined)) {
    if (value && (value.boards !== undefined || value.memberType !== undefined)) {
      throw new Error(
        'This looks like a Trello account export, which has no card data. Open the board itself, click Show menu → Print and export → Export as JSON, then import that file.'
      );
    }
    throw new Error('No lists or cards found in this JSON file.');
  }
  const trelloLists: any[] = Array.isArray(value.lists) ? value.lists : [];
  const trelloCards: any[] = Array.isArray(value.cards) ? value.cards : [];
  const trelloChecklists: any[] = Array.isArray(value.checklists) ? value.checklists : [];
  const now = nowSec();
  const boardId = uid();
  const listIdMap = new Map<string, string>();
  const lists: WorkspaceData['lists'] = [];
  for (const tl of trelloLists) {
    if (tl?.closed) continue;
    const newId = uid();
    listIdMap.set(String(tl.id), newId);
    lists.push({
      id: newId,
      board_id: boardId,
      owner_id: ownerId,
      title: String(tl.name ?? ''),
      position: Math.trunc(Number(tl.pos || 0) * 100),
      wip_limit: 0,
      archived: false,
      created_at: now,
      updated_at: now,
    });
  }
  const cardIdMap = new Map<string, string>();
  const cards: WorkspaceData['cards'] = [];
  for (const tc of trelloCards) {
    if (tc?.closed) continue;
    const mappedList = listIdMap.get(String(tc.idList));
    if (!mappedList) continue;
    const newId = uid();
    cardIdMap.set(String(tc.id), newId);
    const dueDate =
      typeof tc.due === 'string' && tc.due.length >= 10 ? tc.due.slice(0, 10) : '';
    cards.push({
      id: newId,
      board_id: boardId,
      list_id: mappedList,
      project_id: defaultProjectId,
      owner_id: ownerId,
      title: String(tc.name ?? ''),
      description: String(tc.desc ?? ''),
      position: Math.trunc(Number(tc.pos || 0) * 100),
      priority: 'medium',
      label_ids: [],
      attached_bookmark_ids: [],
      due_date: dueDate,
      is_completed: Boolean(tc.dueComplete),
      assignee_name: '',
      checklist_total: 0,
      checklist_done: 0,
      comment_count: 0,
      attachments: [],
      archived: false,
      created_at: now,
      updated_at: now,
    });
  }
  const checklists: WorkspaceData['checklists'] = [];
  for (const cl of trelloChecklists) {
    const mappedCard = cardIdMap.get(String(cl.idCard));
    if (!mappedCard) continue;
    const items: any[] = Array.isArray(cl.checkItems) ? cl.checkItems : [];
    for (const item of items) {
      const done = item?.state === 'complete';
      const card = cards.find((c) => c.id === mappedCard);
      if (card) {
        card.checklist_total += 1;
        if (done) card.checklist_done += 1;
      }
      checklists.push({
        id: uid(),
        board_id: boardId,
        card_id: mappedCard,
        owner_id: ownerId,
        text: String(item?.name ?? ''),
        done,
        position: Math.trunc(Number(item?.pos || 0) * 100),
        created_at: now,
        updated_at: now,
      });
    }
  }
  return { lists, cards, checklists, boardId };
}

export function isImageAttachment(a: Attachment): boolean {
  if (a.mime_type && a.mime_type.startsWith('image/')) return true;
  return /\.(png|jpe?g|gif|webp|bmp|avif|svg)(\?|$)/i.test(a.url || '');
}
