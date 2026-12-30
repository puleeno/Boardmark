import { useEffect, useMemo, useRef, useState } from 'react';
import {
  Archive,
  Bookmark as BookmarkIcon,
  ExternalLink,
  FolderOpen,
  KeyRound,
  Kanban,
  Loader2,
  Pencil,
  Pin,
  Star,
  StickyNote,
  Trash2,
  Users,
} from 'lucide-react';
import { api } from '../../api';
import { useApp } from '../../store';
import { tr, trf, type Lang } from '../../i18n';
import {
  ACCOUNT_TYPE_COLORS,
  BOOKMARK_TYPES,
  COLLECTION_COLORS,
  CONTACT_COLORS,
  CONTACT_GROUPS,
} from '../../constants';
import {
  extractDomain,
  hexToColor,
  normalizeTags,
  nowSec,
  sanitizeHttpUrl,
  truncateTitle,
  uid,
} from '../../utils';
import { AttachmentSection, ColorSwatches, Field, ModalShell } from '../ui';
import type { Attachment, Bookmark, BookmarkContentType, Contact } from '../../types';

// ---------------- Bookmark form ----------------

export function BookmarkFormModal({ id }: { id?: string }) {
  const { data, lang, mutate, closeModal, ui, currentUid } = useApp();
  const bm = id ? data.bookmarks.find((b) => b.id === id) : null;
  const [url, setUrl] = useState(bm?.url ?? '');
  const [title, setTitle] = useState(bm?.title ?? '');
  const [excerpt, setExcerpt] = useState(bm?.excerpt ?? '');
  const [tags, setTags] = useState((bm?.tags ?? []).join(', '));
  const [collectionId, setCollectionId] = useState(
    bm?.collection_id ?? (ui.bmScope.kind === 'collection' ? ui.bmScope.id : '')
  );
  const [type, setType] = useState<BookmarkContentType>(bm?.content_type ?? 'link');
  const [attachments, setAttachments] = useState<Attachment[]>(bm?.attachments ?? []);
  const [error, setError] = useState<string | null>(null);

  function save() {
    const clean = sanitizeHttpUrl(url);
    if (!clean) {
      setError(tr(lang, 'Invalid URL (e.g. https://iced.rs)'));
      return;
    }
    const domain = extractDomain(clean);
    const finalTitle = title.trim() ? title.trim() : domain;
    const tagList = normalizeTags(tags.split(','));
    const meta = BOOKMARK_TYPES.find((t) => t.id === type)!;
    mutate((d) => {
      const now = nowSec();
      if (id) {
        const b = d.bookmarks.find((x) => x.id === id);
        if (b) {
          b.url = clean;
          b.domain = domain;
          b.title = finalTitle;
          b.excerpt = excerpt.trim();
          b.collection_id = collectionId;
          b.content_type = type;
          b.tags = tagList;
          b.cover_color = meta.color;
          b.attachments = attachments;
          b.updated_at = now;
        }
      } else {
        const newBm: Bookmark = {
          id: uid(),
          owner_id: currentUid(),
          url: clean,
          domain,
          title: finalTitle,
          excerpt: excerpt.trim(),
          collection_id: collectionId,
          content_type: type,
          tags: tagList,
          cover_color: meta.color,
          favorite: false,
          attachments,
          archived: false,
          created_at: now,
          updated_at: now,
        };
        d.bookmarks.unshift(newBm);
      }
    });
    closeModal();
  }

  function remove() {
    if (!id) return;
    mutate((d) => {
      d.bookmarks = d.bookmarks.filter((b) => b.id !== id);
    });
    closeModal();
  }

  return (
    <ModalShell
      title={tr(lang, id ? 'Edit bookmark' : 'New bookmark')}
      onClose={closeModal}
      size="lg"
      footer={
        <div className="modal-foot-row">
          {id && (
            <button className="btn btn-danger btn-sm" onClick={remove}>
              <Trash2 size={16} /> {tr(lang, 'Delete')}
            </button>
          )}
          <span className="header-spacer" />
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Cancel')}
          </button>
          <button className="btn btn-primary" onClick={save}>
            {tr(lang, 'Save bookmark')}
          </button>
        </div>
      }
    >
      <Field label={tr(lang, 'URL (e.g. https://iced.rs)')}>
        <input
          className="input"
          placeholder="https://"
          inputMode="url"
          value={url}
          autoFocus
          onChange={(e) => {
            setUrl(e.target.value);
            setError(null);
          }}
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              save();
            }
          }}
        />
      </Field>
      <Field label={tr(lang, 'Title...')}>
        <input
          className="input"
          placeholder={tr(lang, 'Title...')}
          value={title}
          onChange={(e) => setTitle(e.target.value)}
        />
      </Field>
      <Field label={tr(lang, 'Note / short description...')}>
        <input
          className="input"
          placeholder={tr(lang, 'Note / short description...')}
          value={excerpt}
          onChange={(e) => setExcerpt(e.target.value)}
        />
      </Field>
      <Field label={tr(lang, 'Tags (comma separated, e.g. rust, ui)')}>
        <input
          className="input"
          placeholder="rust, ui"
          value={tags}
          onChange={(e) => setTags(e.target.value)}
        />
      </Field>
      <div className="field">
        <span className="field-label">{tr(lang, 'Content type')}</span>
        <div className="tag-row">
          {BOOKMARK_TYPES.map((t) => (
            <button
              key={t.id}
              className={`btn btn-chip ${type === t.id ? 'active' : ''}`}
              onClick={() => setType(t.id)}
            >
              {tr(lang, t.label)}
            </button>
          ))}
        </div>
      </div>
      <div className="field">
        <span className="field-label">{tr(lang, 'Collection')}</span>
        <div className="tag-row">
          <button
            className={`btn btn-chip ${collectionId === '' ? 'active' : ''}`}
            onClick={() => setCollectionId('')}
          >
            {tr(lang, 'Unsorted')}
          </button>
          {data.collections.map((c) => (
            <button
              key={c.id}
              className={`btn btn-chip ${collectionId === c.id ? 'active' : ''}`}
              onClick={() => setCollectionId(c.id)}
            >
              <span className="dot" style={{ background: hexToColor(c.color) }} />
              {c.name}
            </button>
          ))}
        </div>
      </div>
      <AttachmentSection
        attachments={attachments}
        onChange={setAttachments}
        ownerId={currentUid()}
      />
      {error && <div className="form-error">{error}</div>}
    </ModalShell>
  );
}

// ---------------- Collection form ----------------

export function CollectionFormModal({ id }: { id?: string }) {
  const { data, lang, mutate, closeModal, patchUi, currentUid } = useApp();
  const col = id ? data.collections.find((c) => c.id === id) : null;
  const [name, setName] = useState(col?.name ?? '');
  const [color, setColor] = useState(col?.color ?? COLLECTION_COLORS[0]);

  function save() {
    const n = name.trim();
    if (!n) return;
    mutate((d) => {
      const now = nowSec();
      if (id) {
        const c = d.collections.find((x) => x.id === id);
        if (c) {
          c.name = n;
          c.color = color;
          c.updated_at = now;
        }
      } else {
        const maxPos = d.collections.reduce((m, c) => Math.max(m, c.position), 0);
        d.collections.push({
          id: uid(),
          owner_id: currentUid(),
          name: n,
          color,
          position: maxPos + 1000,
          created_at: now,
          updated_at: now,
        });
      }
    });
    closeModal();
  }

  function remove() {
    if (!id) return;
    mutate((d) => {
      d.collections = d.collections.filter((c) => c.id !== id);
      for (const bm of d.bookmarks) {
        if (bm.collection_id === id) bm.collection_id = '';
      }
    });
    patchUi({ bmScope: { kind: 'all' } });
    closeModal();
  }

  return (
    <ModalShell
      title={tr(lang, id ? 'Edit collection' : 'New collection')}
      onClose={closeModal}
      size="sm"
      footer={
        <div className="modal-foot-row">
          {id && (
            <button className="btn btn-danger btn-sm" onClick={remove}>
              <Trash2 size={16} /> {tr(lang, 'Delete')}
            </button>
          )}
          <span className="header-spacer" />
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Cancel')}
          </button>
          <button className="btn btn-primary" disabled={!name.trim()} onClick={save}>
            {tr(lang, id ? 'Save' : 'Create collection')}
          </button>
        </div>
      }
    >
      <Field label={tr(lang, 'Collection name')}>
        <input
          className="input"
          placeholder={tr(lang, 'Collection name...')}
          value={name}
          autoFocus
          onChange={(e) => setName(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              save();
            }
          }}
        />
      </Field>
      <div className="field">
        <span className="field-label">{tr(lang, 'Color')}</span>
        <ColorSwatches colors={COLLECTION_COLORS} value={color} onChange={setColor} />
      </div>
    </ModalShell>
  );
}

// ---------------- Bookmark / Note menus ----------------

export function BookmarkMenuModal({ id }: { id: string }) {
  const { data, lang, openModal, closeModal, mutate } = useApp();
  const bm = data.bookmarks.find((b) => b.id === id);
  if (!bm) {
    return (
      <ModalShell title={tr(lang, 'Not found')} onClose={closeModal} size="sm">
        <div />
      </ModalShell>
    );
  }
  return (
    <ModalShell
      header={<div className="modal-title">{truncateTitle(bm.title, 36)}</div>}
      onClose={closeModal}
      size="sm"
    >
      <div className="menu-list">
        <a className="menu-item" href={bm.url} target="_blank" rel="noopener noreferrer" onClick={closeModal}>
          <ExternalLink size={18} className="accent-text" /> {tr(lang, 'Open link')}
        </a>
        <button className="menu-item" onClick={() => openModal({ type: 'bookmarkForm', id })}>
          <BookmarkIcon size={18} /> {tr(lang, 'Edit')}
        </button>
        <button
          className="menu-item"
          onClick={() =>
            mutate((d) => {
              const b = d.bookmarks.find((x) => x.id === id);
              if (b) {
                b.favorite = !b.favorite;
                b.updated_at = nowSec();
              }
            })
          }
        >
          <Star size={18} /> {tr(lang, bm.favorite ? 'Unfavorite' : 'Favorite')}
        </button>
        <button
          className="menu-item"
          onClick={() => {
            mutate((d) => {
              const b = d.bookmarks.find((x) => x.id === id);
              if (b) {
                b.archived = !b.archived;
                b.updated_at = nowSec();
              }
            });
            closeModal();
          }}
        >
          <Archive size={18} /> {tr(lang, bm.archived ? 'Restore' : 'Archive')}
        </button>
        <button
          className="menu-item danger"
          onClick={() => {
            mutate((d) => {
              d.bookmarks = d.bookmarks.filter((b) => b.id !== id);
            });
            closeModal();
          }}
        >
          <Trash2 size={18} /> {tr(lang, 'Delete')}
        </button>
      </div>
    </ModalShell>
  );
}

export function NoteMenuModal({ id }: { id: string }) {
  const { data, lang, closeModal, mutate, patchUi, ui } = useApp();
  const note = data.notes.find((n) => n.id === id);
  if (!note) {
    return (
      <ModalShell title={tr(lang, 'Not found')} onClose={closeModal} size="sm">
        <div />
      </ModalShell>
    );
  }
  return (
    <ModalShell
      header={<div className="modal-title">{truncateTitle(note.title || tr(lang, 'Untitled note'), 36)}</div>}
      onClose={closeModal}
      size="sm"
    >
      <div className="menu-list">
        <button
          className="menu-item"
          onClick={() =>
            mutate((d) => {
              const n = d.notes.find((x) => x.id === id);
              if (n) {
                n.pinned = !n.pinned;
                n.updated_at = nowSec();
              }
            })
          }
        >
          <Pin size={18} /> {tr(lang, note.pinned ? 'Unpin' : 'Pin')}
        </button>
        <button
          className="menu-item danger"
          onClick={() => {
            mutate((d) => {
              d.notes = d.notes.filter((n) => n.id !== id);
            });
            if (ui.activeNoteId === id) patchUi({ activeNoteId: null });
            closeModal();
          }}
        >
          <Trash2 size={18} /> {tr(lang, 'Delete note')}
        </button>
      </div>
    </ModalShell>
  );
}

// ---------------- Command palette ----------------

interface PaletteItem {
  key: string;
  group: string;
  label: string;
  icon: React.ReactNode;
  onPick: () => void;
}

export function CommandPaletteModal() {
  const { data, lang, ui, patchUi, openModal, closeModal, search, aiSearchAvailable } = useApp();
  const [query, setQuery] = useState('');
  const [aiIds, setAiIds] = useState<{
    cards: string[];
    bookmarks: string[];
    notes: string[];
    projects: string[];
    contacts: string[];
    accounts: string[];
  } | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  const q = query.trim();
  const local = useMemo(() => search(q), [search, q]);

  useEffect(() => {
    if (!q || !aiSearchAvailable) {
      setAiIds(null);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      api
        .aiSearch(q)
        .then((res) => {
          if (cancelled) return;
          setAiIds(res.available && res.results ? res.results : null);
        })
        .catch(() => {
          if (!cancelled) setAiIds(null);
        });
    }, 350);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [q, aiSearchAvailable]);

  function pickCard(id: string) {
    openModal({ type: 'cardDetail', id });
  }
  function pickBookmark(bm: Bookmark) {
    window.open(bm.url, '_blank', 'noopener,noreferrer');
    closeModal();
  }
  function pickNote(id: string) {
    patchUi({ section: 'notes', activeNoteId: id });
    closeModal();
  }
  function pickProject(id: string) {
    openModal({ type: 'projectForm', id });
  }
  function pickContact(id: string) {
    openModal({ type: 'contactForm', id });
  }
  function pickAccount(id: string) {
    openModal({ type: 'accountForm', id });
  }

  const has = (set: Set<string>, id: string) => !q || set.has(id);

  const localItems: PaletteItem[] = [];
  for (const c of data.cards.filter((x) => !x.archived)) {
    if (has(local.cards, c.id))
      localItems.push({
        key: `card-${c.id}`,
        group: 'cards',
        label: trf(lang, 'Card: {0}', [c.title]),
        icon: <Kanban size={17} className="accent-text" />,
        onPick: () => pickCard(c.id),
      });
  }
  for (const b of data.bookmarks.filter((x) => !x.archived)) {
    if (has(local.bookmarks, b.id))
      localItems.push({
        key: `bm-${b.id}`,
        group: 'bookmarks',
        label: trf(lang, 'Bookmark: {0} ({1})', [b.title, b.domain]),
        icon: <BookmarkIcon size={17} className="accent-text" />,
        onPick: () => pickBookmark(b),
      });
  }
  for (const n of data.notes.filter((x) => !x.archived)) {
    if (has(local.notes, n.id))
      localItems.push({
        key: `note-${n.id}`,
        group: 'notes',
        label: trf(lang, 'Note: {0}', [n.title || tr(lang, 'Untitled note')]),
        icon: <StickyNote size={17} className="accent-text" />,
        onPick: () => pickNote(n.id),
      });
  }
  for (const p of data.projects.filter((x) => !x.archived)) {
    if (has(local.projects, p.id))
      localItems.push({
        key: `proj-${p.id}`,
        group: 'projects',
        label: trf(lang, 'Project: {0}', [p.name]),
        icon: <FolderOpen size={17} className="accent-text" />,
        onPick: () => pickProject(p.id),
      });
  }
  for (const c of data.contacts.filter((x) => !x.archived)) {
    if (has(local.contacts, c.id))
      localItems.push({
        key: `contact-${c.id}`,
        group: 'contacts',
        label: trf(lang, 'Contact: {0}', [c.name]),
        icon: <Users size={17} className="accent-text" />,
        onPick: () => pickContact(c.id),
      });
  }
  for (const a of data.accounts.filter((x) => !x.archived)) {
    if (has(local.accounts, a.id))
      localItems.push({
        key: `account-${a.id}`,
        group: 'accounts',
        label: trf(lang, 'Account: {0}', [a.name]),
        icon: <KeyRound size={17} className="accent-text" />,
        onPick: () => pickAccount(a.id),
      });
  }

  const aiItems: PaletteItem[] = [];
  if (aiIds && q) {
    for (const id of aiIds.cards) {
      if (local.cards.has(id)) continue;
      const c = data.cards.find((x) => x.id === id && !x.archived);
      if (c)
        aiItems.push({
          key: `ai-card-${id}`,
          group: 'ai',
          label: trf(lang, 'Card: {0}', [c.title]),
          icon: <Kanban size={17} className="accent-text" />,
          onPick: () => pickCard(id),
        });
    }
    for (const id of aiIds.bookmarks) {
      if (local.bookmarks.has(id)) continue;
      const b = data.bookmarks.find((x) => x.id === id && !x.archived);
      if (b)
        aiItems.push({
          key: `ai-bm-${id}`,
          group: 'ai',
          label: trf(lang, 'Bookmark: {0} ({1})', [b.title, b.domain]),
          icon: <BookmarkIcon size={17} className="accent-text" />,
          onPick: () => pickBookmark(b),
        });
    }
    for (const id of aiIds.notes) {
      if (local.notes.has(id)) continue;
      const n = data.notes.find((x) => x.id === id && !x.archived);
      if (n)
        aiItems.push({
          key: `ai-note-${id}`,
          group: 'ai',
          label: trf(lang, 'Note: {0}', [n.title || tr(lang, 'Untitled note')]),
          icon: <StickyNote size={17} className="accent-text" />,
          onPick: () => pickNote(id),
        });
    }
    for (const id of aiIds.projects) {
      if (local.projects.has(id)) continue;
      const p = data.projects.find((x) => x.id === id && !x.archived);
      if (p)
        aiItems.push({
          key: `ai-proj-${id}`,
          group: 'ai',
          label: trf(lang, 'Project: {0}', [p.name]),
          icon: <FolderOpen size={17} className="accent-text" />,
          onPick: () => pickProject(id),
        });
    }
    for (const id of aiIds.contacts) {
      if (local.contacts.has(id)) continue;
      const c = data.contacts.find((x) => x.id === id && !x.archived);
      if (c)
        aiItems.push({
          key: `ai-contact-${id}`,
          group: 'ai',
          label: trf(lang, 'Contact: {0}', [c.name]),
          icon: <Users size={17} className="accent-text" />,
          onPick: () => pickContact(id),
        });
    }
    for (const id of aiIds.accounts) {
      if (local.accounts.has(id)) continue;
      const a = data.accounts.find((x) => x.id === id && !x.archived);
      if (a)
        aiItems.push({
          key: `ai-account-${id}`,
          group: 'ai',
          label: trf(lang, 'Account: {0}', [a.name]),
          icon: <KeyRound size={17} className="accent-text" />,
          onPick: () => pickAccount(id),
        });
    }
  }

  const allItems = [...localItems, ...aiItems];

  return (
    <ModalShell
      header={
        <div className="modal-title-wrap">
          <div className="modal-title">{tr(lang, 'Quick search')}</div>
          {aiSearchAvailable && (
            <div className="modal-subtitle">Cloudflare AI Search enabled</div>
          )}
        </div>
      }
      onClose={closeModal}
      size="lg"
      className="command-modal"
    >
      <input
        ref={inputRef}
        className="input"
        placeholder={tr(
          lang,
          'Type to search cards, bookmarks, notes, projects, contacts, accounts...'
        )}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Enter' && allItems[0]) {
            e.preventDefault();
            allItems[0].onPick();
          }
        }}
      />
      <div className="palette-list">
        {localItems.map((item) => (
          <button key={item.key} className="menu-item" onClick={item.onPick}>
            {item.icon}
            <span className="truncate">{item.label}</span>
          </button>
        ))}
        {aiItems.length > 0 && (
          <div className="palette-group-label">
            <span>Cloudflare AI Search</span>
          </div>
        )}
        {aiItems.map((item) => (
          <button key={item.key} className="menu-item" onClick={item.onPick}>
            {item.icon}
            <span className="truncate">{item.label}</span>
          </button>
        ))}
        {allItems.length === 0 && (
          <div className="muted small pad-8">{tr(lang, 'No results')}</div>
        )}
      </div>
    </ModalShell>
  );
}

// ---------------- Contact form ----------------

export function ContactFormModal({ id }: { id?: string }) {
  const { data, lang, mutate, closeModal, currentUid } = useApp();
  const contact = id ? data.contacts.find((c) => c.id === id) : null;
  const [form, setForm] = useState<Contact>(() => {
    if (contact) return { ...contact, attachments: [...contact.attachments] };
    const now = nowSec();
    return {
      id: '',
      owner_id: currentUid(),
      name: '',
      nickname: '',
      company: '',
      address: '',
      phone: '',
      facebook: '',
      telegram: '',
      zalo: '',
      whatsapp: '',
      instagram: '',
      twitter: '',
      color: CONTACT_COLORS[0],
      group: 'other',
      favorite: false,
      attachments: [],
      archived: false,
      created_at: now,
      updated_at: now,
    };
  });

  function set<K extends keyof Contact>(key: K, value: Contact[K]) {
    setForm((prev) => ({ ...prev, [key]: value }));
  }

  function save() {
    const name = form.name.trim();
    if (!name) return;
    mutate((d) => {
      const now = nowSec();
      const fields = {
        name,
        nickname: form.nickname.trim(),
        company: form.company.trim(),
        address: form.address.trim(),
        phone: form.phone.trim(),
        facebook: form.facebook.trim(),
        telegram: form.telegram.trim(),
        zalo: form.zalo.trim(),
        whatsapp: form.whatsapp.trim(),
        instagram: form.instagram.trim(),
        twitter: form.twitter.trim(),
        color: form.color,
        group: form.group.trim() || 'other',
        favorite: form.favorite,
        attachments: form.attachments,
        updated_at: now,
      };
      if (id) {
        const c = d.contacts.find((x) => x.id === id);
        if (c) Object.assign(c, fields);
      } else {
        d.contacts.push({
          id: uid(),
          owner_id: currentUid(),
          archived: false,
          created_at: now,
          ...fields,
        });
      }
    });
    closeModal();
  }

  function remove() {
    if (!id) return;
    mutate((d) => {
      d.contacts = d.contacts.filter((c) => c.id !== id);
    });
    closeModal();
  }

  const textField = (
    labelKey: string,
    placeholderKey: string,
    key: keyof Contact,
    inputType = 'text'
  ) => (
    <Field label={tr(lang, labelKey)}>
      <input
        className="input"
        type={inputType}
        placeholder={tr(lang, placeholderKey)}
        value={String(form[key] ?? '')}
        onChange={(e) => set(key, e.target.value as never)}
      />
    </Field>
  );

  return (
    <ModalShell
      title={tr(lang, id ? 'Edit contact' : 'New contact')}
      onClose={closeModal}
      size="lg"
      footer={
        <div className="modal-foot-row">
          {id && (
            <button className="btn btn-danger btn-sm" onClick={remove}>
              <Trash2 size={16} /> {tr(lang, 'Delete')}
            </button>
          )}
          <span className="header-spacer" />
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Cancel')}
          </button>
          <button className="btn btn-primary" disabled={!form.name.trim()} onClick={save}>
            {tr(lang, id ? 'Save changes' : 'Save contact')}
          </button>
        </div>
      }
    >
      <div className="two-col">
        {textField('Full name', 'Full name...', 'name')}
        {textField('Nickname', 'Nickname...', 'nickname')}
      </div>
      <div className="two-col">
        {textField('Company', 'Company...', 'company')}
        {textField('Address', 'Address...', 'address')}
      </div>
      <div className="two-col">
        {textField('Phone', 'Phone number...', 'phone', 'tel')}
        {textField('Facebook', 'Facebook username or URL...', 'facebook')}
      </div>
      <div className="two-col">
        {textField('Telegram', '@username...', 'telegram')}
        {textField('Zalo', 'Phone or @username...', 'zalo')}
      </div>
      <div className="two-col">
        {textField('WhatsApp', 'Phone number...', 'whatsapp', 'tel')}
        {textField('Instagram', '@username...', 'instagram')}
      </div>
      {textField('Twitter / X', '@username...', 'twitter')}
      <div className="field">
        <span className="field-label">{tr(lang, 'Group')}</span>
        <div className="tag-row">
          {CONTACT_GROUPS.map((g) => (
            <button
              key={g.key}
              className={`btn btn-chip ${form.group === g.key ? 'active' : ''}`}
              onClick={() => set('group', g.key)}
            >
              {tr(lang, g.label)}
            </button>
          ))}
        </div>
      </div>
      <button
        className={`btn btn-chip ${form.favorite ? 'active' : ''}`}
        onClick={() => set('favorite', !form.favorite)}
      >
        <Pin size={16} /> {tr(lang, form.favorite ? 'Unfavorite' : 'Favorite')}
      </button>
      <div className="field">
        <span className="field-label">{tr(lang, 'Color')}</span>
        <ColorSwatches colors={CONTACT_COLORS} value={form.color} onChange={(c) => set('color', c)} />
      </div>
      <AttachmentSection
        attachments={form.attachments}
        onChange={(list) => set('attachments', list)}
        ownerId={currentUid()}
      />
    </ModalShell>
  );
}

// ---------------- Accounts ----------------

interface AccountForm {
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
  type_id: string;
  favorite: boolean;
  attachments: Attachment[];
}

export function AccountFormModal({ id }: { id?: string }) {
  const { data, lang, mutate, closeModal, currentUid, showToast } = useApp();
  const account = id ? data.accounts.find((a) => a.id === id) : null;
  const [loadingSecrets, setLoadingSecrets] = useState(Boolean(account));
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [form, setForm] = useState<AccountForm>(() => {
    if (account) {
      return {
        name: account.name,
        username: account.username,
        password: '',
        url: account.url,
        app: account.app,
        password_hint: account.password_hint,
        sec_q1: account.sec_q1,
        sec_a1: '',
        sec_q2: account.sec_q2,
        sec_a2: '',
        sec_q3: account.sec_q3,
        sec_a3: '',
        backup_codes: '',
        login_code: '',
        notes: account.notes,
        type_id: account.type_id,
        favorite: account.favorite,
        attachments: [...account.attachments],
      };
    }
    return {
      name: '',
      username: '',
      password: '',
      url: '',
      app: '',
      password_hint: '',
      sec_q1: '',
      sec_a1: '',
      sec_q2: '',
      sec_a2: '',
      sec_q3: '',
      sec_a3: '',
      backup_codes: '',
      login_code: '',
      notes: '',
      type_id: data.account_types[0]?.id ?? '',
      favorite: false,
      attachments: [],
    };
  });

  useEffect(() => {
    if (!account) return;
    let cancelled = false;
    api
      .decrypt({
        password: account.password,
        sec_a1: account.sec_a1,
        sec_a2: account.sec_a2,
        sec_a3: account.sec_a3,
        backup_codes: account.backup_codes,
        login_code: account.login_code,
      })
      .then((res) => {
        if (cancelled) return;
        setForm((prev) => ({
          ...prev,
          password: res.password ?? '',
          sec_a1: res.sec_a1 ?? '',
          sec_a2: res.sec_a2 ?? '',
          sec_a3: res.sec_a3 ?? '',
          backup_codes: (res.backup_codes ?? '').split('\n').join(', '),
          login_code: res.login_code ?? '',
        }));
      })
      .catch(() => {
        if (!cancelled) showToast('Could not decrypt account secrets', 'danger');
      })
      .finally(() => {
        if (!cancelled) setLoadingSecrets(false);
      });
    return () => {
      cancelled = true;
    };
  }, [account?.id]);

  function set<K extends keyof AccountForm>(key: K, value: AccountForm[K]) {
    setForm((prev) => ({ ...prev, [key]: value }));
  }

  async function save() {
    const name = form.name.trim();
    if (!name || saving) return;
    setSaving(true);
    setError(null);
    try {
      const backupPlain = form.backup_codes
        .split(/[,;\n]/)
        .map((c) => c.trim())
        .filter((c) => c.length > 0)
        .join('\n');
      const encrypted = await api.encrypt({
        password: form.password.trim(),
        sec_a1: form.sec_a1.trim(),
        sec_a2: form.sec_a2.trim(),
        sec_a3: form.sec_a3.trim(),
        backup_codes: backupPlain,
        login_code: form.login_code.trim(),
      });
      mutate((d) => {
        const now = nowSec();
        const fields = {
          name,
          username: form.username.trim(),
          password: encrypted.password ?? '',
          url: form.url.trim(),
          app: form.app.trim(),
          password_hint: form.password_hint.trim(),
          sec_q1: form.sec_q1.trim(),
          sec_a1: encrypted.sec_a1 ?? '',
          sec_q2: form.sec_q2.trim(),
          sec_a2: encrypted.sec_a2 ?? '',
          sec_q3: form.sec_q3.trim(),
          sec_a3: encrypted.sec_a3 ?? '',
          backup_codes: encrypted.backup_codes ?? '',
          login_code: encrypted.login_code ?? '',
          notes: form.notes.trim(),
          attachments: form.attachments,
          type_id: form.type_id.trim(),
          favorite: form.favorite,
          updated_at: now,
        };
        if (id) {
          const a = d.accounts.find((x) => x.id === id);
          if (a) Object.assign(a, fields);
        } else {
          d.accounts.push({
            id: uid(),
            owner_id: currentUid(),
            archived: false,
            created_at: now,
            ...fields,
          });
        }
      });
      closeModal();
    } catch (e) {
      setError(String((e as Error)?.message || e));
    } finally {
      setSaving(false);
    }
  }

  function remove() {
    if (!id) return;
    mutate((d) => {
      d.accounts = d.accounts.filter((a) => a.id !== id);
    });
    closeModal();
  }

  const input = (
    labelKey: string,
    placeholderKey: string,
    key: keyof AccountForm,
    type = 'text',
    mono = false
  ) => (
    <Field label={tr(lang, labelKey)}>
      <input
        className={`input ${mono ? 'mono' : ''}`}
        type={type}
        autoComplete="off"
        placeholder={tr(lang, placeholderKey)}
        value={String(form[key] ?? '')}
        onChange={(e) => set(key, e.target.value as never)}
      />
    </Field>
  );

  const sortedTypes = [...data.account_types].sort((a, b) => a.position - b.position);

  return (
    <ModalShell
      title={tr(lang, id ? 'Edit account' : 'New account')}
      onClose={closeModal}
      size="lg"
      footer={
        <div className="modal-foot-row">
          {id && (
            <button className="btn btn-danger btn-sm" onClick={remove}>
              <Trash2 size={16} /> {tr(lang, 'Delete')}
            </button>
          )}
          <span className="header-spacer" />
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Cancel')}
          </button>
          <button
            className="btn btn-primary"
            disabled={!form.name.trim() || saving || loadingSecrets}
            onClick={() => void save()}
          >
            {tr(lang, id ? 'Save changes' : 'Save account')}
          </button>
        </div>
      }
    >
      {loadingSecrets && (
        <div className="muted small">Decrypting secrets…</div>
      )}
      <div className="form-section-title">{tr(lang, 'Basic')}</div>
      <div className="two-col">
        {input('Account name', 'e.g. Gmail, Facebook...', 'name')}
        {input('Username / email', 'user@example.com', 'username')}
      </div>
      <div className="two-col">
        {input('Login URL', 'https://...', 'url', 'url')}
        {input('App login', 'App / extension / device...', 'app')}
      </div>
      <div className="two-col">
        {input('Password', '••••••••', 'password', 'password', true)}
        {input('Password hint', 'Hint to remember...', 'password_hint')}
      </div>

      <div className="form-section-title">{tr(lang, 'Security questions')}</div>
      <div className="two-col">
        {input('Question 1', "e.g. First pet's name", 'sec_q1')}
        {input('Answer 1', 'Answer...', 'sec_a1')}
      </div>
      <div className="two-col">
        {input('Question 2', 'e.g. City of birth', 'sec_q2')}
        {input('Answer 2', 'Answer...', 'sec_a2')}
      </div>
      <div className="two-col">
        {input('Question 3', "e.g. Mother's maiden name", 'sec_q3')}
        {input('Answer 3', 'Answer...', 'sec_a3')}
      </div>

      <div className="form-section-title">{tr(lang, 'Codes')}</div>
      <div className="two-col">
        {input('Backup codes', 'code1, code2, ...', 'backup_codes', 'text', true)}
        {input('Login code (2FA)', 'TOTP secret or current code', 'login_code', 'text', true)}
      </div>
      <Field label={tr(lang, 'Notes')}>
        <input
          className="input"
          placeholder={tr(lang, 'Extra notes...')}
          value={form.notes}
          onChange={(e) => set('notes', e.target.value)}
        />
      </Field>

      <AttachmentSection
        attachments={form.attachments}
        onChange={(list) => set('attachments', list)}
        ownerId={currentUid()}
      />

      <div className="field">
        <span className="field-label">{tr(lang, 'Type')}</span>
        <div className="tag-row">
          {sortedTypes.map((t) => (
            <button
              key={t.id}
              className={`btn btn-chip ${form.type_id === t.id ? 'active' : ''}`}
              onClick={() => set('type_id', t.id)}
            >
              <span className="dot" style={{ background: hexToColor(t.color) }} />
              {t.name}
            </button>
          ))}
          {data.account_types.length === 0 && (
            <span className="muted small">No account types</span>
          )}
        </div>
      </div>
      <button
        className={`btn btn-chip ${form.favorite ? 'active' : ''}`}
        onClick={() => set('favorite', !form.favorite)}
      >
        <Pin size={16} /> {tr(lang, form.favorite ? 'Unfavorite' : 'Favorite')}
      </button>
      {error && <div className="form-error">{error}</div>}
    </ModalShell>
  );
}

export function AccountTypesModal() {
  const { data, lang, mutate, openModal, closeModal } = useApp();
  const types = [...data.account_types].sort((a, b) => a.position - b.position);

  function remove(id: string) {
    mutate((d) => {
      d.account_types = d.account_types.filter((t) => t.id !== id);
      for (const a of d.accounts) {
        if (a.type_id === id) {
          a.type_id = '';
          a.updated_at = nowSec();
        }
      }
    });
  }

  return (
    <ModalShell
      title={tr(lang, 'Account types')}
      onClose={closeModal}
      size="md"
      footer={
        <div className="modal-foot-row">
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Cancel')}
          </button>
          <span className="header-spacer" />
          <button
            className="btn btn-primary"
            onClick={() => openModal({ type: 'accountTypeForm' })}
          >
            New type
          </button>
        </div>
      }
    >
      <div className="label-list">
        {types.map((t) => {
          const count = data.accounts.filter((a) => a.type_id === t.id && !a.archived).length;
          return (
            <div className="glass-row" key={t.id}>
              <span className="dot lg" style={{ background: hexToColor(t.color) }} />
              <span className="grow">{t.name}</span>
              <span className="muted small">{trf(lang, '{0} accounts', [count])}</span>
              <button
                className="icon-btn"
                title={tr(lang, 'Edit')}
                onClick={() => openModal({ type: 'accountTypeForm', id: t.id })}
              >
                <Pencil size={16} />
              </button>
              <button
                className="icon-btn danger"
                title={tr(lang, 'Delete')}
                onClick={() => remove(t.id)}
              >
                <Trash2 size={16} />
              </button>
            </div>
          );
        })}
        {types.length === 0 && (
          <div className="muted small">No account types yet.</div>
        )}
      </div>
    </ModalShell>
  );
}

export function AccountTypeFormModal({ id }: { id?: string }) {
  const { data, lang, mutate, openModal, closeModal, currentUid } = useApp();
  const type = id ? data.account_types.find((t) => t.id === id) : null;
  const [name, setName] = useState(type?.name ?? '');
  const [color, setColor] = useState(
    type?.color ?? ACCOUNT_TYPE_COLORS[data.account_types.length % ACCOUNT_TYPE_COLORS.length]
  );

  function save() {
    const n = name.trim();
    if (!n) return;
    mutate((d) => {
      const now = nowSec();
      if (id) {
        const t = d.account_types.find((x) => x.id === id);
        if (t) {
          t.name = n;
          t.color = color;
          t.updated_at = now;
        }
      } else {
        const maxPos = d.account_types.reduce((m, t) => Math.max(m, t.position), 0);
        d.account_types.push({
          id: uid(),
          owner_id: currentUid(),
          name: n,
          color,
          position: maxPos + 1000,
          created_at: now,
          updated_at: now,
        });
      }
    });
    openModal({ type: 'accountTypes' });
  }

  return (
    <ModalShell
      title={tr(lang, id ? 'Edit account type' : 'New account type')}
      onClose={closeModal}
      size="sm"
      footer={
        <div className="modal-foot-row">
          <span className="header-spacer" />
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Cancel')}
          </button>
          <button className="btn btn-primary" disabled={!name.trim()} onClick={save}>
            {tr(lang, 'Save')}
          </button>
        </div>
      }
    >
      <Field label={tr(lang, 'Type name')}>
        <input
          className="input"
          placeholder={tr(lang, 'e.g. Bank, Work, Personal...')}
          value={name}
          autoFocus
          onChange={(e) => setName(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              save();
            }
          }}
        />
      </Field>
      <div className="field">
        <span className="field-label">{tr(lang, 'Color')}</span>
        <ColorSwatches colors={ACCOUNT_TYPE_COLORS} value={color} onChange={setColor} />
      </div>
    </ModalShell>
  );
}

// ---------------- Account settings (owner sign-in email & password) ----------------

function authErrorText(lang: Lang, message: string): string {
  const known = [
    'Current password is incorrect',
    'Invalid email address',
    'New password must have at least 8 characters.',
    'New password is too long',
    'Too many failed attempts. Try again in 15 minutes.',
    'Could not save the new email. Try again.',
    'Could not save the new password. Try again.',
    'Server is not configured: set OWNER_EMAIL, OWNER_PASSWORD_HASH and PASETO_SECRET_KEY secrets.',
  ];
  return known.includes(message) ? tr(lang, message) : message;
}

export function AccountSettingsModal() {
  const { data, lang, closeModal, sessionEmail, changeEmail, changePassword, showToast } =
    useApp();
  const currentEmail = sessionEmail || data.user?.email || '';

  const [email, setEmail] = useState(currentEmail);
  const [emailPassword, setEmailPassword] = useState('');
  const [emailError, setEmailError] = useState<string | null>(null);
  const [emailBusy, setEmailBusy] = useState(false);

  const [currentPassword, setCurrentPassword] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [pwError, setPwError] = useState<string | null>(null);
  const [pwBusy, setPwBusy] = useState(false);

  async function submitEmail(e: React.FormEvent) {
    e.preventDefault();
    if (emailBusy) return;
    const next = email.trim().toLowerCase();
    if (!next && emailPassword.length === 0) return;
    setEmailBusy(true);
    setEmailError(null);
    const err = await changeEmail(emailPassword, next);
    setEmailBusy(false);
    if (err) {
      setEmailError(authErrorText(lang, err));
      return;
    }
    setEmailPassword('');
    setEmail(next);
    showToast(tr(lang, 'Email changed.'));
  }

  async function submitPassword(e: React.FormEvent) {
    e.preventDefault();
    if (pwBusy) return;
    setPwError(null);
    if (newPassword.length < 8) {
      setPwError(tr(lang, 'New password must have at least 8 characters.'));
      return;
    }
    if (newPassword !== confirmPassword) {
      setPwError(tr(lang, 'New password and confirmation do not match.'));
      return;
    }
    setPwBusy(true);
    const err = await changePassword(currentPassword, newPassword);
    setPwBusy(false);
    if (err) {
      setPwError(authErrorText(lang, err));
      return;
    }
    setCurrentPassword('');
    setNewPassword('');
    setConfirmPassword('');
    showToast(tr(lang, 'Password changed.'));
  }

  return (
    <ModalShell
      title={tr(lang, 'Account settings')}
      subtitle={tr(lang, 'Sign-in email and password')}
      onClose={closeModal}
      size="md"
    >
      <form className="account-settings-section" onSubmit={submitEmail}>
        <div className="form-section-title">{tr(lang, 'Email')}</div>
        <div className="muted small">{currentEmail}</div>
        <Field label={tr(lang, 'New email')}>
          <input
            className="input"
            type="email"
            inputMode="email"
            autoComplete="email"
            placeholder="you@example.com"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
          />
        </Field>
        <Field label={tr(lang, 'Current password')}>
          <input
            className="input"
            type="password"
            autoComplete="current-password"
            value={emailPassword}
            onChange={(e) => setEmailPassword(e.target.value)}
          />
        </Field>
        {emailError && <div className="form-error">{emailError}</div>}
        <div className="modal-foot-row">
          <span className="header-spacer" />
          <button
            className="btn btn-primary"
            type="submit"
            disabled={emailBusy || !email.trim() || !emailPassword}
          >
            {emailBusy ? <Loader2 size={18} className="spin" /> : null}
            {tr(lang, 'Change email')}
          </button>
        </div>
      </form>

      <form className="account-settings-section" onSubmit={submitPassword}>
        <div className="form-section-title">{tr(lang, 'Change password')}</div>
        <Field label={tr(lang, 'Current password')}>
          <input
            className="input"
            type="password"
            autoComplete="current-password"
            value={currentPassword}
            onChange={(e) => setCurrentPassword(e.target.value)}
          />
        </Field>
        <Field label={tr(lang, 'New password')}>
          <input
            className="input"
            type="password"
            autoComplete="new-password"
            placeholder={tr(lang, 'At least 8 characters.')}
            value={newPassword}
            onChange={(e) => setNewPassword(e.target.value)}
          />
        </Field>
        <Field label={tr(lang, 'Confirm new password')}>
          <input
            className="input"
            type="password"
            autoComplete="new-password"
            value={confirmPassword}
            onChange={(e) => setConfirmPassword(e.target.value)}
          />
        </Field>
        <div className="muted tiny">{tr(lang, 'Changing the password signs out other devices.')}</div>
        {pwError && <div className="form-error">{pwError}</div>}
        <div className="modal-foot-row">
          <span className="header-spacer" />
          <button
            className="btn btn-primary"
            type="submit"
            disabled={pwBusy || !currentPassword || !newPassword || !confirmPassword}
          >
            {pwBusy ? <Loader2 size={18} className="spin" /> : null}
            {tr(lang, 'Change password')}
          </button>
        </div>
      </form>
    </ModalShell>
  );
}
