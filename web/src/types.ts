// Data model — mirrors the desktop Rust serde JSON (snake_case, lowercase enums).

export type BackgroundType = 'color' | 'gradient' | 'image';
export type CardPriority = 'low' | 'medium' | 'high' | 'urgent';
export type BookmarkSortMode = 'newest' | 'oldest' | 'title' | 'domain';
export type BookmarkContentType = 'link' | 'article' | 'video' | 'image' | 'document';
export type Section = 'kanban' | 'bookmarks' | 'notes' | 'projects' | 'contacts' | 'accounts';
export type ViewMode = 'board' | 'calendar';

export interface Attachment {
  id: string;
  owner_id: string;
  url: string;
  file_name: string;
  mime_type: string;
  size: number;
  created_at: number;
  updated_at: number;
}

export interface UserProfile {
  uid: string;
  display_name: string;
  email: string;
}

export interface BoardLabel {
  id: string;
  name: string;
  color: string;
}

export interface Project {
  id: string;
  owner_id: string;
  name: string;
  description: string;
  color: string;
  is_default: boolean;
  tags: string[];
  archived: boolean;
  position: number;
  created_at: number;
  updated_at: number;
}

export interface Board {
  id: string;
  title: string;
  description: string;
  owner_id: string;
  background_type: BackgroundType;
  background_value: string;
  starred: boolean;
  archived: boolean;
  position: number;
  labels: BoardLabel[];
  labels_seeded: boolean;
  created_at: number;
  updated_at: number;
}

export interface BoardList {
  id: string;
  board_id: string;
  owner_id: string;
  title: string;
  position: number;
  wip_limit: number;
  archived: boolean;
  created_at: number;
  updated_at: number;
}

export interface BoardCard {
  id: string;
  board_id: string;
  list_id: string;
  project_id: string;
  owner_id: string;
  title: string;
  description: string;
  position: number;
  priority: CardPriority;
  label_ids: string[];
  attached_bookmark_ids: string[];
  due_date: string;
  is_completed: boolean;
  assignee_name: string;
  checklist_total: number;
  checklist_done: number;
  comment_count: number;
  attachments: Attachment[];
  archived: boolean;
  created_at: number;
  updated_at: number;
}

export interface ChecklistItem {
  id: string;
  board_id: string;
  card_id: string;
  owner_id: string;
  text: string;
  done: boolean;
  position: number;
  created_at: number;
  updated_at: number;
}

export interface CardComment {
  id: string;
  board_id: string;
  card_id: string;
  owner_id: string;
  author_name: string;
  text: string;
  created_at: number;
  updated_at: number;
}

export interface BookmarkCollection {
  id: string;
  owner_id: string;
  name: string;
  color: string;
  position: number;
  created_at: number;
  updated_at: number;
}

export interface Bookmark {
  id: string;
  owner_id: string;
  url: string;
  domain: string;
  title: string;
  excerpt: string;
  collection_id: string;
  content_type: BookmarkContentType;
  tags: string[];
  cover_color: string;
  favorite: boolean;
  attachments: Attachment[];
  archived: boolean;
  created_at: number;
  updated_at: number;
}

export interface NoteChecklistItem {
  id: string;
  text: string;
  done: boolean;
  position: number;
}

export interface Note {
  id: string;
  owner_id: string;
  title: string;
  content: string;
  checklist: NoteChecklistItem[];
  attachments: Attachment[];
  color: string;
  pinned: boolean;
  archived: boolean;
  created_at: number;
  updated_at: number;
}

export interface Contact {
  id: string;
  owner_id: string;
  name: string;
  nickname: string;
  company: string;
  address: string;
  phone: string;
  facebook: string;
  telegram: string;
  zalo: string;
  whatsapp: string;
  instagram: string;
  twitter: string;
  color: string;
  group: string;
  favorite: boolean;
  attachments: Attachment[];
  archived: boolean;
  created_at: number;
  updated_at: number;
}

export interface AccountType {
  id: string;
  owner_id: string;
  name: string;
  color: string;
  position: number;
  created_at: number;
  updated_at: number;
}

export interface Account {
  id: string;
  owner_id: string;
  name: string;
  username: string;
  password: string;
  url: string;
  app: string;
  password_hint: string;
  sec_q1: string;
  sec_a1: string;
  sec_q2: string;
  sec_a2: string;
  sec_q3: string;
  sec_a3: string;
  backup_codes: string;
  login_code: string;
  notes: string;
  attachments: Attachment[];
  type_id: string;
  favorite: boolean;
  archived: boolean;
  created_at: number;
  updated_at: number;
}

export interface WorkspaceData {
  user: UserProfile | null;
  projects: Project[];
  boards: Board[];
  lists: BoardList[];
  cards: BoardCard[];
  checklists: ChecklistItem[];
  comments: CardComment[];
  collections: BookmarkCollection[];
  bookmarks: Bookmark[];
  notes: Note[];
  contacts: Contact[];
  accounts: Account[];
  account_types: AccountType[];
  dark_mode: boolean;
  language: string;
}

export type BookmarkScope =
  | { kind: 'all' }
  | { kind: 'favorites' }
  | { kind: 'inbox' }
  | { kind: 'archived' }
  | { kind: 'collection'; id: string };

export type AttachmentTargetKind = 'card' | 'note';

export interface AttachmentTarget {
  kind: AttachmentTargetKind;
  id: string;
}

export type Modal =
  | { type: 'cardDetail'; id: string }
  | { type: 'boardSettings' }
  | { type: 'labelManager' }
  | { type: 'labelForm'; id: string }
  | { type: 'projectForm'; id?: string }
  | { type: 'listForm'; id: string }
  | { type: 'archived' }
  | { type: 'cardMenu'; id: string }
  | { type: 'moveCard'; id: string }
  | { type: 'bookmarkForm'; id?: string }
  | { type: 'collectionForm'; id?: string }
  | { type: 'bookmarkMenu'; id: string }
  | { type: 'noteMenu'; id: string }
  | { type: 'commandPalette' }
  | { type: 'trelloImport' }
  | { type: 'contactForm'; id?: string }
  | { type: 'accountForm'; id?: string }
  | { type: 'accountTypes' }
  | { type: 'accountSettings' }
  | { type: 'accountTypeForm'; id?: string }
  | { type: 'lightbox'; target: AttachmentTarget; attachments: Attachment[]; index: number };
