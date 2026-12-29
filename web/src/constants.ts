import type { BackgroundType, BoardLabel, BookmarkContentType, CardPriority } from './types';

export const PRIORITY_ORDER: CardPriority[] = ['low', 'medium', 'high', 'urgent'];

export const PRIORITY_META: Record<CardPriority, { label: string; color: string }> = {
  low: { label: 'Low', color: '#64748B' },
  medium: { label: 'Medium', color: '#1D63D8' },
  high: { label: 'High', color: '#D97706' },
  urgent: { label: 'Urgent', color: '#DC2626' },
};

export const PROJECT_COLORS = [
  '#0F766E', '#1D63D8', '#4338CA', '#B45309',
  '#15803D', '#BE123C', '#0369A1', '#475569',
];

export const LABEL_COLORS = [
  '#0F766E', '#1D4ED8', '#4338CA', '#B45309',
  '#15803D', '#BE123C', '#475569', '#0369A1',
];

export const COLLECTION_COLORS = [
  '#1D63D8', '#0F766E', '#15803D', '#B45309',
  '#BE123C', '#4338CA', '#475569', '#0369A1',
];

export const CONTACT_COLORS = [
  '#1D63D8', '#0F766E', '#4338CA', '#B45309',
  '#15803D', '#BE123C', '#0369A1', '#475569',
];

export const ACCOUNT_TYPE_COLORS = [
  '#1D63D8', '#0F766E', '#4338CA', '#B45309',
  '#15803D', '#BE123C', '#0369A1', '#475569',
];

export const BOARD_LABELS: BoardLabel[] = [
  { id: 'design', name: 'Design', color: '#0F766E' },
  { id: 'engineering', name: 'Engineering', color: '#1D4ED8' },
  { id: 'product', name: 'Product', color: '#4338CA' },
  { id: 'content', name: 'Content', color: '#B45309' },
  { id: 'customer', name: 'Customer', color: '#15803D' },
  { id: 'qa', name: 'QA', color: '#BE123C' },
  { id: 'research', name: 'Research', color: '#475569' },
  { id: 'launch', name: 'Launch', color: '#0369A1' },
];

export const CONTACT_GROUPS: { key: string; label: string }[] = [
  { key: 'family', label: 'Family' },
  { key: 'customer', label: 'Customer' },
  { key: 'partner', label: 'Partner' },
  { key: 'friend', label: 'Friend' },
  { key: 'other', label: 'Other' },
];

export const BOOKMARK_TYPES: {
  id: BookmarkContentType;
  label: string;
  color: string;
}[] = [
  { id: 'link', label: 'Tool / Web', color: '#1D63D8' },
  { id: 'article', label: 'Article', color: '#0F766E' },
  { id: 'video', label: 'Video', color: '#BE123C' },
  { id: 'image', label: 'Image', color: '#4338CA' },
  { id: 'document', label: 'Document', color: '#B45309' },
];

export const BOOKMARK_TYPE_META: Record<BookmarkContentType, { label: string; color: string }> = {
  link: { label: 'Tool / Web', color: '#1D63D8' },
  article: { label: 'Article', color: '#0F766E' },
  video: { label: 'Video', color: '#BE123C' },
  image: { label: 'Image', color: '#4338CA' },
  document: { label: 'Document', color: '#B45309' },
};

export const BACKGROUND_PRESETS: {
  id: string;
  label: string;
  type: BackgroundType;
  value: string;
  dark: boolean;
}[] = [
  {
    id: 'img-mountain',
    label: 'Mountain mist',
    type: 'image',
    value: 'assets/images/board_cover_mountain_mist_1798332410293.jpg',
    dark: true,
  },
  {
    id: 'img-slate',
    label: 'Sea horizon',
    type: 'image',
    value: 'assets/images/board_cover_slate_horizon_1798332412763.jpg',
    dark: true,
  },
  {
    id: 'img-stone',
    label: 'Stone geometry',
    type: 'image',
    value: 'assets/images/board_cover_stone_geometry_1798332413702.jpg',
    dark: true,
  },
  {
    id: 'img-sage',
    label: 'Sage shadow',
    type: 'image',
    value: 'assets/images/board_cover_sage_shadow_1798332413968.jpg',
    dark: false,
  },
  { id: 'color-ink', label: 'Deep ink', type: 'color', value: '#1E293B', dark: true },
  { id: 'color-ocean', label: 'Ocean blue', type: 'color', value: '#0F3D73', dark: true },
  { id: 'color-forest', label: 'Pine forest', type: 'color', value: '#134E4A', dark: true },
  { id: 'color-canvas', label: 'Minimal paper', type: 'color', value: '#ECEFF4', dark: false },
  { id: 'color-steel', label: 'Cool steel', type: 'color', value: '#E2E8F0', dark: false },
];

export const CONTACT_CHANNELS = [
  'phone',
  'facebook',
  'telegram',
  'zalo',
  'whatsapp',
  'instagram',
  'twitter',
] as const;

export type ContactChannel = (typeof CONTACT_CHANNELS)[number];

export const CONTACT_CHANNEL_LABEL: Record<ContactChannel, string> = {
  phone: 'Phone',
  facebook: 'Facebook',
  telegram: 'Telegram',
  zalo: 'Zalo',
  whatsapp: 'WhatsApp',
  instagram: 'Instagram',
  twitter: 'Twitter',
};

export const MONTHS_EN = [
  'January', 'February', 'March', 'April', 'May', 'June',
  'July', 'August', 'September', 'October', 'November', 'December',
];
export const MONTHS_VI = [
  'Tháng 1', 'Tháng 2', 'Tháng 3', 'Tháng 4', 'Tháng 5', 'Tháng 6',
  'Tháng 7', 'Tháng 8', 'Tháng 9', 'Tháng 10', 'Tháng 11', 'Tháng 12',
];
export const WEEKDAYS_EN = ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'];
export const WEEKDAYS_VI = ['T2', 'T3', 'T4', 'T5', 'T6', 'T7', 'CN'];
export const SHORT_MONTHS_EN = [
  'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec',
];
