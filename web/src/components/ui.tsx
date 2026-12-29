import React, { useEffect, useRef, useState } from 'react';
import {
  ChevronLeft,
  ChevronRight,
  ExternalLink,
  HardDrive,
  Image as ImageIcon,
  Loader2,
  Paperclip,
  Trash2,
  Upload,
  X,
} from 'lucide-react';
import { api } from '../api';
import { useApp } from '../store';
import { tr } from '../i18n';
import {
  formatSize,
  getInitials,
  hexToColor,
  isImageAttachment,
} from '../utils';
import type { Attachment } from '../types';

// ---------------- Modal shell ----------------

export function ModalShell({
  title,
  subtitle,
  header,
  onClose,
  children,
  footer,
  size = 'md',
  className = '',
  bodyClassName = '',
}: {
  title?: string;
  subtitle?: string;
  header?: React.ReactNode;
  onClose: () => void;
  children: React.ReactNode;
  footer?: React.ReactNode;
  size?: 'sm' | 'md' | 'lg' | 'xl' | 'full';
  className?: string;
  bodyClassName?: string;
}) {
  const { lang } = useApp();
  return (
    <div
      className="modal-backdrop"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className={`modal-card modal-${size} ${className}`}
        role="dialog"
        aria-modal="true"
        onMouseDown={(e) => e.stopPropagation()}
      >
        {header ? (
          <div className="modal-head modal-head-custom">
            {header}
            <button className="icon-btn" onClick={onClose} aria-label={tr(lang, 'Close')}>
              <X size={16} />
            </button>
          </div>
        ) : (
          <div className="modal-head">
            <div className="modal-title-wrap">
              <div className="modal-title">{title}</div>
              {subtitle && <div className="modal-subtitle">{subtitle}</div>}
            </div>
            <div className="modal-head-actions">
              <span className="modal-hint">{tr(lang, '⏎ save · esc close')}</span>
              <button className="icon-btn" onClick={onClose} aria-label={tr(lang, 'Close')}>
                <X size={16} />
              </button>
            </div>
          </div>
        )}
        <div className={`modal-body ${bodyClassName}`}>{children}</div>
        {footer && <div className="modal-foot">{footer}</div>}
      </div>
    </div>
  );
}

// ---------------- Small pieces ----------------

export function Field({
  label,
  children,
  className = '',
}: {
  label: string;
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <label className={`field ${className}`}>
      <span className="field-label">{label}</span>
      {children}
    </label>
  );
}

export function Avatar({ name, size = 30, color }: { name: string; size?: number; color?: string }) {
  return (
    <span
      className="avatar"
      style={{
        width: size,
        height: size,
        fontSize: Math.max(9, Math.round(size * 0.36)),
        background: color || '#8B7CFF',
      }}
    >
      {getInitials(name)}
    </span>
  );
}

export function ColorSwatches({
  colors,
  value,
  onChange,
}: {
  colors: string[];
  value: string;
  onChange: (c: string) => void;
}) {
  return (
    <div className="swatch-row">
      {colors.map((c) => (
        <button
          key={c}
          type="button"
          className={`swatch ${value === c ? 'active' : ''}`}
          style={{ background: hexToColor(c) }}
          onClick={() => onChange(c)}
          aria-label={c}
        >
          {value === c ? '✓' : ''}
        </button>
      ))}
    </div>
  );
}

// ---------------- Attachments ----------------

export function AttachmentSection({
  attachments,
  onChange,
  ownerId,
  onOpen,
  disabled = false,
}: {
  attachments: Attachment[];
  onChange: (list: Attachment[]) => void;
  ownerId: string;
  onOpen?: (index: number) => void;
  disabled?: boolean;
}) {
  const { lang, showToast } = useApp();
  const imageInputRef = useRef<HTMLInputElement>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const [pending, setPending] = useState<{ id: string; name: string; kind: 'catbox' | 'r2' }[]>(
    []
  );

  async function handleFiles(files: FileList | null, kind: 'catbox' | 'r2') {
    if (!files || files.length === 0) return;
    const list = Array.from(files);
    const items = list.map((f) => ({
      id: `${Date.now()}-${Math.random().toString(36).slice(2)}`,
      name: f.name,
      kind,
    }));
    setPending((p) => [...p, ...items]);
    let current = [...attachments];
    for (let i = 0; i < list.length; i++) {
      const file = list[i];
      const item = items[i];
      try {
        const att =
          kind === 'catbox'
            ? await api.uploadCatbox(file, ownerId)
            : await api.uploadR2(file, ownerId);
        current = [...current, att];
        onChange(current);
      } catch (e) {
        const msg = (e as Error)?.message || String(e);
        showToast(trfUploadFailed(lang, msg), 'danger');
      } finally {
        setPending((p) => p.filter((x) => x.id !== item.id));
      }
    }
    if (imageInputRef.current) imageInputRef.current.value = '';
    if (fileInputRef.current) fileInputRef.current.value = '';
  }

  function remove(att: Attachment) {
    onChange(attachments.filter((a) => a.id !== att.id));
    if (att.url.includes('/api/files/')) void api.deleteFileByUrl(att.url);
  }

  const hasAny = attachments.length > 0 || pending.length > 0;

  return (
    <div className="attachments">
      <div className="attachments-head">
        <div className="attachments-title">
          <Paperclip size={13} />
          <span>{tr(lang, 'Attachments')}</span>
          <span className="muted small">{attachments.length}</span>
        </div>
        <div className="attachments-actions">
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            disabled={disabled}
            onClick={() => imageInputRef.current?.click()}
          >
            <ImageIcon size={13} /> {tr(lang, 'Attach image')}
          </button>
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            disabled={disabled}
            title="Stored in Cloudflare R2"
            onClick={() => fileInputRef.current?.click()}
          >
            <HardDrive size={13} /> Important file
          </button>
        </div>
        <input
          ref={imageInputRef}
          type="file"
          accept="image/*"
          multiple
          hidden
          onChange={(e) => void handleFiles(e.target.files, 'catbox')}
        />
        <input
          ref={fileInputRef}
          type="file"
          multiple
          hidden
          onChange={(e) => void handleFiles(e.target.files, 'r2')}
        />
      </div>

      {!hasAny && (
        <div className="muted small">{tr(lang, 'No attachments yet.')}</div>
      )}

      {attachments.length > 0 && (
        <div className="attachments-grid">
          {attachments.map((att, idx) => {
            const image = isImageAttachment(att);
            return (
              <div className="attachment-card" key={att.id}>
                <button
                  type="button"
                  className="attachment-preview"
                  onClick={() => {
                    if (onOpen) onOpen(idx);
                    else window.open(att.url, '_blank', 'noopener,noreferrer');
                  }}
                >
                  {image ? (
                    <img src={att.url} alt={att.file_name} loading="lazy" />
                  ) : (
                    <span className="attachment-file-icon">
                      <HardDrive size={22} />
                      <span>{tr(lang, 'Important file')}</span>
                    </span>
                  )}
                </button>
                <div className="attachment-meta">
                  <div className="attachment-info">
                    <span className="attachment-name" title={att.file_name}>
                      {att.file_name}
                    </span>
                    <span className="muted tiny">{formatSize(att.size)}</span>
                  </div>
                  <div className="attachment-btns">
                    <a
                      className="icon-btn"
                      href={att.url}
                      target="_blank"
                      rel="noopener noreferrer"
                      title={tr(lang, 'Open original')}
                    >
                      <ExternalLink size={12} />
                    </a>
                    <button
                      type="button"
                      className="icon-btn danger"
                      title={tr(lang, 'Delete')}
                      onClick={() => remove(att)}
                    >
                      <Trash2 size={12} />
                    </button>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {pending.length > 0 && (
        <div className="pending-uploads">
          {pending.map((p) => (
            <div className="pending-upload" key={p.id}>
              <Loader2 size={13} className="spin" />
              <span className="truncate">{p.name}</span>
              <span className="muted tiny">
                {tr(lang, 'Uploading…')} {p.kind === 'r2' ? '· R2' : '· Catbox'}
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function trfUploadFailed(lang: 'en' | 'vi', msg: string): string {
  return lang === 'vi' ? `Tải lên thất bại: ${msg}` : `Upload failed: ${msg}`;
}

// ---------------- Lightbox ----------------

export function Lightbox() {
  const { ui, lang, patchUi, deleteAttachment } = useApp();
  const modal = ui.modal;
  if (!modal || modal.type !== 'lightbox') return null;
  const { attachments, index } = modal;
  if (!attachments.length) return null;
  const safeIndex = Math.min(Math.max(index, 0), attachments.length - 1);
  const att = attachments[safeIndex];
  const total = attachments.length;
  const close = () => patchUi({ modal: null });
  const prev = () =>
    patchUi({ modal: { ...modal, attachments, index: (safeIndex + total - 1) % total } });
  const next = () =>
    patchUi({ modal: { ...modal, attachments, index: (safeIndex + 1) % total } });
  const removeCurrent = () => {
    deleteAttachment(modal.target, att.id);
    const rest = attachments.filter((a) => a.id !== att.id);
    if (!rest.length) patchUi({ modal: null });
    else patchUi({ modal: { ...modal, attachments: rest, index: Math.min(safeIndex, rest.length - 1) } });
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') close();
      else if (e.key === 'ArrowLeft') prev();
      else if (e.key === 'ArrowRight') next();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  return (
    <div
      className="lightbox-backdrop"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) close();
      }}
    >
      <div className="lightbox" onMouseDown={(e) => e.stopPropagation()}>
        <div className="lightbox-top">
          <div className="lightbox-title">
            <div className="truncate">{att.file_name}</div>
            <div className="muted tiny">
              {safeIndex + 1} / {total}
            </div>
          </div>
          <div className="lightbox-actions">
            <a
              className="btn btn-ghost btn-sm"
              href={att.url}
              target="_blank"
              rel="noopener noreferrer"
            >
              <ExternalLink size={13} /> {tr(lang, 'Open original')}
            </a>
            <button className="icon-btn light" title={tr(lang, 'Delete')} onClick={removeCurrent}>
              <Trash2 size={15} />
            </button>
            <button className="icon-btn light" title={tr(lang, 'Close')} onClick={close}>
              <X size={16} />
            </button>
          </div>
        </div>
        <div className="lightbox-stage">
          {isImageAttachment(att) ? (
            <img src={att.url} alt={att.file_name} />
          ) : (
            <div className="lightbox-file">
              <HardDrive size={42} />
              <span>{tr(lang, 'Preview unavailable')}</span>
              <a className="btn btn-ghost btn-sm" href={att.url} target="_blank" rel="noopener noreferrer">
                <ExternalLink size={13} /> {tr(lang, 'Open original')}
              </a>
            </div>
          )}
          {total > 1 && (
            <>
              <button className="lightbox-nav prev" onClick={prev} aria-label={tr(lang, 'Prev')}>
                <ChevronLeft size={22} />
              </button>
              <button className="lightbox-nav next" onClick={next} aria-label={tr(lang, 'Next')}>
                <ChevronRight size={22} />
              </button>
            </>
          )}
        </div>
        <div className="lightbox-bottom">
          <button className="btn btn-ghost btn-sm light" onClick={prev} disabled={total <= 1}>
            <ChevronLeft size={15} /> {tr(lang, 'Prev')}
          </button>
          <button className="btn btn-ghost btn-sm light" onClick={next} disabled={total <= 1}>
            {tr(lang, 'Next')} <ChevronRight size={15} />
          </button>
        </div>
      </div>
    </div>
  );
}

// ---------------- Toast ----------------

export function Toast() {
  const { toast } = useApp();
  if (!toast) return null;
  return (
    <div className={`toast ${toast.kind === 'danger' ? 'toast-danger' : ''}`} key={toast.id}>
      {toast.text}
    </div>
  );
}

// ---------------- Auth screens ----------------

export function LoginScreen() {
  const { login } = useApp();
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    if (busy) return;
    setBusy(true);
    setError(null);
    const err = await login(password);
    setBusy(false);
    if (err) setError(err);
  }

  return (
    <div className="auth-screen">
      <div className="auth-hero">
        <img src="/assets/images/login_workspace_hero_1798332411619.jpg" alt="" />
        <div className="auth-hero-dim" />
        <div className="auth-hero-content">
          <div className="brand-block">
            <span className="brand-logo">
              <img src="/icons/icon-192.png" alt="" />
            </span>
            <div>
              <div className="brand-name light">Boardmark</div>
              <div className="brand-sub light">Workspaces that flow</div>
            </div>
          </div>
          <div className="auth-hero-copy">
            <h1>
              Kanban, Bookmarks,
              <br />
              <span>Notes &amp; Calendar.</span>
            </h1>
            <p>
              Kanban, bookmarks, notes &amp; calendar — all in one beautiful, fast native
              workspace.
            </p>
          </div>
        </div>
      </div>
      <div className="auth-form-panel">
        <form className="auth-form" onSubmit={submit}>
          <h2>Welcome back</h2>
          <p className="muted">Enter the workspace passcode to continue.</p>
          <label className="field">
            <span className="field-label">Workspace passcode</span>
            <input
              className="input"
              type="password"
              autoComplete="current-password"
              placeholder="Passcode"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              autoFocus
            />
          </label>
          {error && <div className="form-error">{error}</div>}
          <button className="btn btn-primary btn-block" disabled={busy || !password}>
            {busy ? <Loader2 size={16} className="spin" /> : null}
            Enter workspace
          </button>
          <p className="muted tiny">
            Data is stored in Turso and shared with the desktop app. Install this page to your
            home screen to use it as an app.
          </p>
        </form>
      </div>
    </div>
  );
}

export function ProfileGate() {
  const { data, lang, signInLocal, logout } = useApp();
  const [name, setName] = useState('Puleeno');
  const [email, setEmail] = useState(
    data.user?.email && data.user.email !== '' ? data.user.email : 'local@boardmark.app'
  );
  return (
    <div className="auth-screen">
      <div className="auth-hero">
        <img src="/assets/images/login_workspace_hero_1798332411619.jpg" alt="" />
        <div className="auth-hero-dim" />
        <div className="auth-hero-content">
          <div className="brand-block">
            <span className="brand-logo">
              <img src="/icons/icon-192.png" alt="" />
            </span>
            <div>
              <div className="brand-name light">Boardmark</div>
              <div className="brand-sub light">Workspaces that flow</div>
            </div>
          </div>
          <div className="auth-hero-copy">
            <h1>
              {tr(lang, 'Kanban, Bookmarks,')}
              <br />
              <span>{tr(lang, 'Notes & Calendar.')}</span>
            </h1>
            <p>
              {tr(
                lang,
                'Kanban, bookmarks, notes & calendar — all in one beautiful, fast native workspace.'
              )}
            </p>
          </div>
        </div>
      </div>
      <div className="auth-form-panel">
        <form
          className="auth-form"
          onSubmit={(e) => {
            e.preventDefault();
            signInLocal(name, email);
          }}
        >
          <h2>{tr(lang, 'Welcome back')}</h2>
          <p className="muted">{tr(lang, 'Sign in to continue to your workspace.')}</p>
          <label className="field">
            <span className="field-label">{tr(lang, 'Display name')}</span>
            <input
              className="input"
              value={name}
              placeholder={tr(lang, 'Enter your name...')}
              onChange={(e) => setName(e.target.value)}
            />
          </label>
          <label className="field">
            <span className="field-label">Email</span>
            <input
              className="input"
              value={email}
              placeholder="local@boardmark.app"
              onChange={(e) => setEmail(e.target.value)}
            />
          </label>
          <button className="btn btn-primary btn-block" type="submit">
            {tr(lang, 'Enter workspace')}
          </button>
          <p className="muted tiny">{tr(lang, 'Data is stored locally and synced via Turso.')}</p>
          <button type="button" className="btn btn-ghost btn-sm" onClick={() => void logout()}>
            Lock workspace
          </button>
        </form>
      </div>
    </div>
  );
}

export function LoadingScreen() {
  return (
    <div className="loading-screen">
      <img src="/icons/icon-192.png" alt="" className="loading-logo" />
      <Loader2 size={20} className="spin muted" />
      <span className="muted small">Loading workspace…</span>
    </div>
  );
}

export { Upload };
