import { useMemo } from 'react';
import { ExternalLink, FolderOpen, Pencil, Pin, Plus, StickyNote, Trash2, Users } from 'lucide-react';
import { useApp } from '../store';
import { tr } from '../i18n';
import { CONTACT_CHANNEL_LABEL, CONTACT_CHANNELS, CONTACT_GROUPS } from '../constants';
import {
  contactChannelUrl,
  contactChannelValue,
  getInitials,
  hexToColor,
  nowSec,
} from '../utils';
import type { Contact } from '../types';

function ContactCard({ contact }: { contact: Contact }) {
  const { lang, openModal, mutate, copyText } = useApp();
  const color = hexToColor(contact.color);
  const channels = CONTACT_CHANNELS.map((ch) => ({
    ch,
    value: contactChannelValue(contact, ch).trim(),
  })).filter((x) => x.value.length > 0);

  function toggleFavorite() {
    mutate((d) => {
      const c = d.contacts.find((x) => x.id === contact.id);
      if (c) {
        c.favorite = !c.favorite;
        c.updated_at = nowSec();
      }
    });
  }
  function remove() {
    mutate((d) => {
      d.contacts = d.contacts.filter((x) => x.id !== contact.id);
    });
  }

  return (
    <article className="glass-card contact-card">
      <div className="contact-head">
        <span className="avatar" style={{ width: 42, height: 42, fontSize: 15, background: color }}>
          {getInitials(contact.name)}
        </span>
        <div className="contact-info">
          <div className="card-heading">{contact.name}</div>
          {contact.nickname && <div className="accent-text small">@{contact.nickname}</div>}
          {contact.company && (
            <div className="meta-line">
              <FolderOpen size={11} /> {contact.company}
            </div>
          )}
          {contact.address && (
            <div className="meta-line">
              <StickyNote size={11} /> {contact.address}
            </div>
          )}
        </div>
        <div className="card-actions-inline">
          <button
            className="icon-btn"
            title={tr(lang, contact.favorite ? 'Unpin' : 'Favorite')}
            onClick={toggleFavorite}
          >
            <Pin
              size={13}
              fill={contact.favorite ? '#8B7CFF' : 'none'}
              color={contact.favorite ? '#8B7CFF' : undefined}
            />
          </button>
          <button
            className="icon-btn"
            title={tr(lang, 'Edit')}
            onClick={() => openModal({ type: 'contactForm', id: contact.id })}
          >
            <Pencil size={13} />
          </button>
          <button className="icon-btn danger" title={tr(lang, 'Delete')} onClick={remove}>
            <Trash2 size={13} />
          </button>
        </div>
      </div>

      {channels.length === 0 ? (
        <div className="muted small">{tr(lang, 'No contact methods yet.')}</div>
      ) : (
        <div className="channel-list">
          {channels.map(({ ch, value }) => {
            const url = contactChannelUrl(value, ch);
            const content = (
              <>
                <span className="dot accent" />
                <span className="muted tiny">{tr(lang, CONTACT_CHANNEL_LABEL[ch])}</span>
                <span className="header-spacer" />
                <span className="accent-text small truncate">{value}</span>
                <ExternalLink size={11} className="muted" />
              </>
            );
            if (!url) return <div className="channel-row" key={ch}>{content}</div>;
            const external = url.startsWith('http');
            return (
              <a
                className="channel-row"
                key={ch}
                href={url}
                target={external ? '_blank' : undefined}
                rel={external ? 'noopener noreferrer' : undefined}
                onClick={() => {
                  if (ch === 'phone') {
                    void copyText(value);
                  }
                }}
              >
                {content}
              </a>
            );
          })}
        </div>
      )}
    </article>
  );
}

export function ContactsView() {
  const { data, lang, ui, patchUi, openModal } = useApp();
  const q = ui.contactQuery.trim().toLowerCase();

  const contacts = useMemo(() => {
    return data.contacts
      .filter((c) => !c.archived)
      .filter((c) => {
        if (!q) return true;
        const raw = ui.contactQuery.trim();
        return (
          c.name.toLowerCase().includes(q) ||
          c.nickname.toLowerCase().includes(q) ||
          c.company.toLowerCase().includes(q) ||
          c.phone.includes(raw)
        );
      })
      .sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
  }, [data.contacts, q, ui.contactQuery]);

  const pinned = contacts.filter((c) => c.favorite);

  function groupKey(c: Contact): string {
    return CONTACT_GROUPS.some((g) => g.key === c.group) ? c.group : 'other';
  }

  function section(label: string, items: Contact[]) {
    if (items.length === 0) return null;
    return (
      <div className="group-section" key={label}>
        <div className="group-title">
          <span>{label}</span>
          <span className="pill count-pill">{items.length}</span>
        </div>
        <div className="card-grid">
          {items.map((c) => (
            <ContactCard key={c.id} contact={c} />
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <div className="page-title">{tr(lang, 'Contacts')}</div>
            <div className="muted small">
              {tr(lang, 'All the ways to reach someone, in one place')}
            </div>
          </div>
          <div className="header-spacer" />
          <div className="page-actions">
            <input
              className="input search-inline"
              placeholder={tr(lang, 'Search contacts...')}
              value={ui.contactQuery}
              onChange={(e) => patchUi({ contactQuery: e.target.value })}
            />
            <button
              className="btn btn-primary btn-sm"
              onClick={() => openModal({ type: 'contactForm' })}
            >
              <Plus size={14} /> {tr(lang, 'New contact')}
            </button>
          </div>
        </div>

        {contacts.length === 0 ? (
          <div className="empty-state">
            <Users size={28} />
            <div>
              {q
                ? tr(lang, 'No contacts match your search.')
                : tr(lang, 'No contacts yet.')}
            </div>
            <button
              className="btn btn-primary"
              onClick={() => openModal({ type: 'contactForm' })}
            >
              <Plus size={14} /> {tr(lang, 'Create first contact')}
            </button>
          </div>
        ) : (
          <div className="group-list">
            {section(tr(lang, 'Pinned'), pinned)}
            {CONTACT_GROUPS.map((g) =>
              section(
                tr(lang, g.label),
                contacts.filter((c) => !c.favorite && groupKey(c) === g.key)
              )
            )}
          </div>
        )}
      </div>
    </div>
  );
}
