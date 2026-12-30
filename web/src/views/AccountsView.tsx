import { useMemo } from 'react';
import {
  Copy,
  ExternalLink,
  Eye,
  EyeOff,
  FolderOpen,
  KeyRound,
  Pencil,
  Pin,
  Plus,
  Settings,
  StickyNote,
  Trash2,
} from 'lucide-react';
import { api } from '../api';
import { useApp } from '../store';
import { tr, trf } from '../i18n';
import { getInitials, hexToColor, nowSec } from '../utils';
import type { Account } from '../types';

export function AccountsView() {
  const { data, lang, ui, patchUi, openModal, mutate, showToast, copyText } = useApp();
  const q = ui.accountQuery.trim().toLowerCase();

  const accounts = useMemo(() => {
    const typeName = (a: Account) =>
      data.account_types.find((t) => t.id === a.type_id)?.name.toLowerCase() || '';
    return data.accounts
      .filter((a) => !a.archived)
      .filter(
        (a) =>
          !q ||
          a.name.toLowerCase().includes(q) ||
          a.username.toLowerCase().includes(q) ||
          a.url.toLowerCase().includes(q) ||
          a.app.toLowerCase().includes(q) ||
          a.notes.toLowerCase().includes(q) ||
          typeName(a).includes(q)
      )
      .sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
  }, [data.accounts, data.account_types, q]);

  const sortedTypes = [...data.account_types].sort((a, b) => a.position - b.position);

  async function reveal(id: string) {
    if (ui.revealedAccount === id) {
      patchUi({ revealedAccount: null, revealedPassword: '' });
      return;
    }
    const a = data.accounts.find((x) => x.id === id);
    if (!a) return;
    let plain = '';
    if (a.password) {
      try {
        const res = await api.decrypt({ v: a.password });
        plain = res.v ?? '';
      } catch {
        plain = '';
      }
    }
    patchUi({ revealedAccount: id, revealedPassword: plain });
  }

  async function copySecret(blob: string) {
    if (!blob) return;
    try {
      const res = await api.decrypt({ v: blob });
      if (res.v === null) {
        showToast('Could not decrypt', 'danger');
        return;
      }
      await copyText(res.v);
    } catch (e) {
      showToast(`Could not decrypt: ${String((e as Error)?.message || e)}`, 'danger');
    }
  }

  function toggleFavorite(id: string) {
    mutate((d) => {
      const a = d.accounts.find((x) => x.id === id);
      if (a) {
        a.favorite = !a.favorite;
        a.updated_at = nowSec();
      }
    });
  }

  function remove(id: string) {
    mutate((d) => {
      d.accounts = d.accounts.filter((x) => x.id !== id);
    });
    if (ui.revealedAccount === id) patchUi({ revealedAccount: null, revealedPassword: '' });
  }

  function AccountCard({ account }: { account: Account }) {
    const type = data.account_types.find((t) => t.id === account.type_id);
    const typeColor = type ? hexToColor(type.color) : '#62708F';
    const revealed = ui.revealedAccount === account.id;
    const secCount = [account.sec_q1, account.sec_q2, account.sec_q3].filter(
      (s) => s && s.trim() !== ''
    ).length;

    return (
      <article className="glass-card account-card">
        <div className="account-head">
          <span
            className="avatar square-avatar"
            style={{ width: 36, height: 36, fontSize: 13, background: typeColor }}
          >
            {getInitials(account.name)}
          </span>
          <div className="account-title">
            <div className="card-heading">{account.name}</div>
            {type ? (
              <span className="type-chip" style={{ borderColor: typeColor }}>
                <span className="dot" style={{ background: typeColor }} />
                {type.name}
              </span>
            ) : (
              <span className="muted tiny">{tr(lang, 'Uncategorized')}</span>
            )}
          </div>
          <div className="card-actions-inline">
            <button
              className="icon-btn"
              title={tr(lang, account.favorite ? 'Unpin' : 'Favorite')}
              onClick={() => toggleFavorite(account.id)}
            >
              <Pin
                size={16}
                fill={account.favorite ? '#8B7CFF' : 'none'}
                color={account.favorite ? '#8B7CFF' : undefined}
              />
            </button>
            <button
              className="icon-btn"
              title={tr(lang, 'Edit')}
              onClick={() => openModal({ type: 'accountForm', id: account.id })}
            >
              <Pencil size={16} />
            </button>
            <button className="icon-btn danger" title={tr(lang, 'Delete')} onClick={() => remove(account.id)}>
              <Trash2 size={16} />
            </button>
          </div>
        </div>

        <div className="account-info">
          {account.username && (
            <div className="account-row">
              <span className="accent-text small truncate">{account.username}</span>
              <span className="header-spacer" />
              <button
                className="icon-btn"
                title="Copy username"
                onClick={() => void copyText(account.username)}
              >
                <Copy size={14} />
              </button>
            </div>
          )}
          {account.url && (
            <a
              className="meta-link"
              href={account.url}
              target="_blank"
              rel="noopener noreferrer"
            >
              <ExternalLink size={14} />
              <span className="truncate">{account.url}</span>
            </a>
          )}
          {account.app && (
            <div className="meta-line">
              <Settings size={14} /> {account.app}
            </div>
          )}
          {account.password_hint && (
            <div className="meta-line">
              <StickyNote size={14} /> {account.password_hint}
            </div>
          )}
          {account.attachments.length > 0 && (
            <div className="meta-line">
              {trf(lang, '{0} attachments', [account.attachments.length])}
            </div>
          )}
          {secCount > 0 && (
            <div className="meta-line">
              {trf(lang, '{0} security questions', [secCount])}
            </div>
          )}
        </div>

        <div className="account-footer">
          <div className="password-row">
            {!account.password ? (
              <span className="muted small">—</span>
            ) : revealed ? (
              <>
                <span className="password-text selectable">{ui.revealedPassword}</span>
                <span className="header-spacer" />
                <button className="icon-btn" title="Hide" onClick={() => void reveal(account.id)}>
                  <EyeOff size={16} />
                </button>
                <button
                  className="icon-btn"
                  title="Copy password"
                  onClick={() => void copyText(ui.revealedPassword)}
                >
                  <Copy size={14} />
                </button>
              </>
            ) : (
              <>
                <span className="muted small">••••••••</span>
                <span className="header-spacer" />
                <button className="icon-btn" title="Reveal" onClick={() => void reveal(account.id)}>
                  <Eye size={16} />
                </button>
                <button
                  className="icon-btn"
                  title="Copy password"
                  onClick={() => void copySecret(account.password)}
                >
                  <Copy size={14} />
                </button>
              </>
            )}
          </div>
          <div className="secret-btns">
            {account.backup_codes && (
              <button
                className="btn btn-ghost btn-xs"
                onClick={() => void copySecret(account.backup_codes)}
              >
                <KeyRound size={14} /> {tr(lang, 'Backup codes')}
              </button>
            )}
            {account.login_code && (
              <button
                className="btn btn-ghost btn-xs"
                onClick={() => void copySecret(account.login_code)}
              >
                <KeyRound size={14} /> {tr(lang, 'Login code')}
              </button>
            )}
          </div>
        </div>
      </article>
    );
  }

  function groupSection(label: string, items: Account[]) {
    if (items.length === 0) return null;
    return (
      <div className="group-section" key={label}>
        <div className="group-title">
          <span>{label}</span>
          <span className="pill count-pill">{items.length}</span>
        </div>
        <div className="card-grid">
          {items.map((a) => (
            <AccountCard key={a.id} account={a} />
          ))}
        </div>
      </div>
    );
  }

  const pinned = accounts.filter((a) => a.favorite);
  const other = accounts.filter(
    (a) =>
      !a.favorite &&
      (a.type_id === '' || !data.account_types.some((t) => t.id === a.type_id))
  );

  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <div className="page-title">{tr(lang, 'Accounts')}</div>
            <div className="muted small">
              {tr(lang, 'All your logins, codes and backup codes in one place')}
            </div>
          </div>
          <div className="header-spacer" />
          <div className="page-actions">
            <input
              className="input search-inline"
              placeholder={tr(lang, 'Search accounts...')}
              value={ui.accountQuery}
              onChange={(e) => patchUi({ accountQuery: e.target.value })}
            />
            <button
              className="btn btn-ghost btn-sm"
              onClick={() => openModal({ type: 'accountTypes' })}
            >
              <FolderOpen size={16} /> {tr(lang, 'Manage types')}
            </button>
            <button
              className="btn btn-primary btn-sm"
              onClick={() => openModal({ type: 'accountForm' })}
            >
              <Plus size={17} /> {tr(lang, 'New account')}
            </button>
          </div>
        </div>

        {accounts.length === 0 ? (
          <div className="empty-state">
            <KeyRound size={28} />
            <div>
              {q
                ? tr(lang, 'No accounts match your search.')
                : tr(lang, 'No accounts yet.')}
            </div>
            <button
              className="btn btn-primary"
              onClick={() => openModal({ type: 'accountForm' })}
            >
              <Plus size={17} /> {tr(lang, 'Create first account')}
            </button>
          </div>
        ) : (
          <div className="group-list">
            {groupSection(tr(lang, 'Pinned'), pinned)}
            {sortedTypes.map((t) =>
              groupSection(
                t.name,
                accounts.filter((a) => !a.favorite && a.type_id === t.id)
              )
            )}
            {groupSection(tr(lang, 'Other'), other)}
          </div>
        )}
      </div>
    </div>
  );
}
