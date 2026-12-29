import { VI } from './i18n-vi';
import {
  MONTHS_EN,
  MONTHS_VI,
  SHORT_MONTHS_EN,
  WEEKDAYS_EN,
  WEEKDAYS_VI,
} from './constants';

export type Lang = 'en' | 'vi';

export function langFromCode(code: string | undefined): Lang {
  return code === 'vi' ? 'vi' : 'en';
}

export function tr(lang: Lang, key: string): string {
  if (lang === 'en') return key;
  return VI[key] ?? key;
}

export function trf(lang: Lang, key: string, args: (string | number)[]): string {
  let s = tr(lang, key);
  args.forEach((arg, i) => {
    s = s.split(`{${i}}`).join(String(arg));
  });
  return s;
}

export function monthName(lang: Lang, month: number): string {
  const idx = Math.max(0, Math.min(11, month - 1));
  return lang === 'vi' ? MONTHS_VI[idx] : MONTHS_EN[idx];
}

export function weekdayShort(lang: Lang, idx: number): string {
  return lang === 'vi' ? WEEKDAYS_VI[idx % 7] : WEEKDAYS_EN[idx % 7];
}

export function formatShortDate(lang: Lang, dateStr: string): string {
  if (!dateStr) return '';
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(dateStr);
  if (!m) return dateStr;
  const day = Number(m[3]);
  const month = Number(m[2]);
  if (lang === 'vi') return `${day} thg ${month}`;
  return `${day} ${SHORT_MONTHS_EN[month - 1]}`;
}

export function formatRelativeDate(lang: Lang, ts: number): string {
  if (!ts || ts <= 0) return tr(lang, 'Just now');
  const d = new Date(ts * 1000);
  if (Number.isNaN(d.getTime())) return tr(lang, 'Just now');
  if (lang === 'vi') return `${d.getDate()} thg ${d.getMonth() + 1}`;
  return `${d.getDate()} ${SHORT_MONTHS_EN[d.getMonth()]}`;
}
