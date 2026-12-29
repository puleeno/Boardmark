import { useState } from 'react';
import {
  Bookmark,
  FolderOpen,
  KeyRound,
  LayoutGrid,
  LogOut,
  Menu,
  Moon,
  Search,
  Settings,
  StickyNote,
  Sun,
  Users,
  X,
} from 'lucide-react';
import { useApp } from '../store';
import { tr } from '../i18n';
import { Avatar } from './ui';
import type { Section } from '../types';

const NAV: { id: Section; label: string; Icon: typeof LayoutGrid }[] = [
  { id: 'kanban', label: 'Kanban', Icon: LayoutGrid },
  { id: 'bookmarks', label: 'Bookmarks', Icon: Bookmark },
  { id: 'notes', label: 'Notes', Icon: StickyNote },
  { id: 'projects', label: 'Projects', Icon: FolderOpen },
  { id: 'contacts', label: 'Contacts', Icon: Users },
  { id: 'accounts', label: 'Accounts', Icon: KeyRound },
];

export function Header() {
  const { data, lang, ui, patchUi, openModal, mutate, logout, currentUserName, sessionEmail } =
    useApp();
  const [menuOpen, setMenuOpen] = useState(false);

  function toggleTheme() {
    mutate((d) => {
      d.dark_mode = !d.dark_mode;
    });
    setMenuOpen(false);
  }
  function toggleLang() {
    mutate((d) => {
      d.language = d.language === 'vi' ? 'en' : 'vi';
    });
    setMenuOpen(false);
  }

  return (
    <header className="app-header">
      <button
        className="brand-btn"
        onClick={() => patchUi({ section: 'kanban' })}
        aria-label="Boardmark"
      >
        <span className="brand-logo">
          <img src="/icons/icon-192.png" alt="" />
        </span>
        <span className="brand-text">
          <span className="brand-name">Boardmark</span>
          <span className="brand-sub">{tr(lang, 'Workspace')}</span>
        </span>
      </button>

      <nav className="nav-pills" aria-label="Sections">
        {NAV.map(({ id, label, Icon }) => (
          <button
            key={id}
            className={`nav-pill ${ui.section === id ? 'active' : ''}`}
            onClick={() => patchUi({ section: id })}
          >
            <Icon size={15} />
            <span>{tr(lang, label)}</span>
          </button>
        ))}
      </nav>

      <div className="header-spacer" />

      <button
        className="nav-pill command-btn"
        onClick={() => openModal({ type: 'commandPalette' })}
        title="⌘K"
      >
        <Search size={14} />
        <span className="nav-label">{tr(lang, 'Search')}</span>
        <span className="kbd">⌘K</span>
      </button>

      <button
        className="user-chip desktop-only"
        title={tr(lang, 'Account settings')}
        onClick={() => openModal({ type: 'accountSettings' })}
      >
        <Avatar name={currentUserName()} size={28} />
        <span className="user-chip-name">{currentUserName()}</span>
      </button>

      <button
        className="nav-pill icon-only desktop-only"
        onClick={toggleLang}
        title="Language"
      >
        <span className="lang-code">{lang.toUpperCase()}</span>
      </button>
      <button
        className="nav-pill icon-only desktop-only"
        onClick={toggleTheme}
        title="Theme"
      >
        {data.dark_mode ? <Sun size={15} /> : <Moon size={15} />}
      </button>
      <button
        className="nav-pill icon-only desktop-only"
        onClick={() => void logout()}
        title={tr(lang, 'Sign out')}
      >
        <LogOut size={15} />
      </button>

      <button
        className="nav-pill icon-only mobile-only"
        onClick={() => openModal({ type: 'commandPalette' })}
        aria-label={tr(lang, 'Search')}
      >
        <Search size={17} />
      </button>
      <button
        className="nav-pill icon-only mobile-only"
        onClick={() => setMenuOpen((v) => !v)}
        aria-label="Menu"
      >
        {menuOpen ? <X size={17} /> : <Menu size={17} />}
      </button>

      {menuOpen && (
        <div className="mobile-menu" onMouseLeave={() => setMenuOpen(false)}>
          <div className="mobile-menu-user">
            <Avatar name={currentUserName()} size={32} />
            <div>
              <div className="strong">{currentUserName()}</div>
              <div className="muted tiny">{sessionEmail || data.user?.email}</div>
            </div>
          </div>
          <button
            className="menu-row"
            onClick={() => {
              setMenuOpen(false);
              openModal({ type: 'accountSettings' });
            }}
          >
            <Settings size={15} />
            <span>{tr(lang, 'Account settings')}</span>
          </button>
          <button className="menu-row" onClick={toggleTheme}>
            {data.dark_mode ? <Sun size={15} /> : <Moon size={15} />}
            <span>{data.dark_mode ? 'Light mode' : 'Dark mode'}</span>
          </button>
          <button className="menu-row" onClick={toggleLang}>
            <span className="lang-code">{lang.toUpperCase()}</span>
            <span>{lang === 'en' ? 'Tiếng Việt' : 'English'}</span>
          </button>
          <button
            className="menu-row"
            onClick={() => {
              setMenuOpen(false);
              void logout();
            }}
          >
            <LogOut size={15} />
            <span>{tr(lang, 'Sign out')}</span>
          </button>
        </div>
      )}
    </header>
  );
}

export function BottomNav() {
  const { lang, ui, patchUi } = useApp();
  return (
    <nav className="bottom-nav" aria-label="Sections">
      {NAV.map(({ id, label, Icon }) => (
        <button
          key={id}
          className={`bottom-nav-item ${ui.section === id ? 'active' : ''}`}
          onClick={() => patchUi({ section: id })}
        >
          <Icon size={19} />
          <span>{tr(lang, label)}</span>
        </button>
      ))}
    </nav>
  );
}

export function StatusBar() {
  const { lang, ui, syncNow } = useApp();
  const status = ui.syncStatus;
  const colorKind = status ? status.kind : 'none';
  const label = status ? status.text : tr(lang, 'Turso: not synced yet');
  return (
    <footer className="status-bar">
      <span className={`status-dot status-${colorKind}`} />
      <span className="status-text" title={label}>
        {label}
      </span>
      {!ui.online && <span className="offline-badge">Offline</span>}
      <span className="header-spacer" />
      <button
        className="btn btn-ghost btn-sm status-sync"
        disabled={ui.syncing}
        onClick={() => void syncNow()}
      >
        {tr(lang, 'Sync now')}
      </button>
    </footer>
  );
}
