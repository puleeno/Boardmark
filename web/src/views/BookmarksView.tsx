import { useMemo } from 'react';
import {
  Archive,
  Bookmark as BookmarkIcon,
  ExternalLink,
  MoreHorizontal,
  Plus,
  Settings,
  Star,
  Tag,
} from 'lucide-react';
import { useApp } from '../store';
import { formatRelativeDate, tr, trf } from '../i18n';
import { BOOKMARK_TYPE_META } from '../constants';
import { searchWorkspace } from '../search';
import { hexToColor, nowSec, uid } from '../utils';
import type { Bookmark, BookmarkScope, BookmarkSortMode } from '../types';

const SCOPES: { id: BookmarkScope['kind']; label: string }[] = [
  { id: 'all', label: 'All' },
  { id: 'favorites', label: 'Favorites' },
  { id: 'inbox', label: 'Unsorted' },
  { id: 'archived', label: 'Archived' },
];

function scopeEq(a: BookmarkScope, kind: BookmarkScope['kind'], id = ''): boolean {
  return a.kind === kind && (kind !== 'collection' || (a.kind === 'collection' && a.id === id));
}

export function BookmarksView() {
  const { data, lang, ui, patchUi, openModal, mutate } = useApp();
  const q = ui.bmSearch.trim();
  const results = useMemo(() => (q ? searchWorkspace(data, q) : null), [data, q]);

  const items = useMemo(() => {
    const list = data.bookmarks.filter((bm) => {
      let scopeOk = false;
      switch (ui.bmScope.kind) {
        case 'all':
          scopeOk = !bm.archived;
          break;
        case 'favorites':
          scopeOk = !bm.archived && bm.favorite;
          break;
        case 'inbox':
          scopeOk = !bm.archived && bm.collection_id === '';
          break;
        case 'archived':
          scopeOk = bm.archived;
          break;
        case 'collection':
          scopeOk = !bm.archived && bm.collection_id === ui.bmScope.id;
          break;
      }
      if (!scopeOk) return false;
      if (results && !results.bookmarks.has(bm.id)) return false;
      return true;
    });
    const sorted = [...list];
    switch (ui.bmSort) {
      case 'newest':
        sorted.sort((a, b) => b.created_at - a.created_at);
        break;
      case 'oldest':
        sorted.sort((a, b) => a.created_at - b.created_at);
        break;
      case 'title':
        sorted.sort((a, b) => a.title.localeCompare(b.title));
        break;
      case 'domain':
        sorted.sort((a, b) => a.domain.localeCompare(b.domain));
        break;
    }
    return sorted;
  }, [data, ui.bmScope, ui.bmSort, results]);

  const nextSort = (m: BookmarkSortMode): BookmarkSortMode =>
    m === 'newest' ? 'oldest' : m === 'oldest' ? 'title' : m === 'title' ? 'domain' : 'newest';
  const sortLabel = (m: BookmarkSortMode) =>
    tr(
      lang,
      m === 'newest' ? 'Newest' : m === 'oldest' ? 'Oldest' : m === 'title' ? 'Title A-Z' : 'Domain'
    );

  function toggleFavorite(id: string) {
    mutate((d) => {
      const bm = d.bookmarks.find((b) => b.id === id);
      if (bm) {
        bm.favorite = !bm.favorite;
        bm.updated_at = nowSec();
      }
    });
  }
  function toggleArchive(id: string) {
    mutate((d) => {
      const bm = d.bookmarks.find((b) => b.id === id);
      if (bm) {
        bm.archived = !bm.archived;
        bm.updated_at = nowSec();
      }
    });
  }

  function BookmarkCard({ bm }: { bm: Bookmark }) {
    const meta = BOOKMARK_TYPE_META[bm.content_type];
    const typeColor = hexToColor(meta.color);
    return (
      <article
        className="glass-card bookmark-card"
        onContextMenu={(e) => {
          e.preventDefault();
          openModal({ type: 'bookmarkMenu', id: bm.id });
        }}
      >
        <div className="bookmark-head">
          <span className="dot" style={{ background: typeColor }} />
          <h3 className="card-heading">{bm.title}</h3>
          <button
            className="icon-btn"
            title={tr(lang, bm.favorite ? 'Unfavorite' : 'Favorite')}
            onClick={() => toggleFavorite(bm.id)}
          >
            <Star
              size={15}
              fill={bm.favorite ? '#FBBF24' : 'none'}
              color={bm.favorite ? '#FBBF24' : undefined}
            />
          </button>
          <button
            className="icon-btn"
            title="Menu"
            onClick={() => openModal({ type: 'bookmarkMenu', id: bm.id })}
          >
            <MoreHorizontal size={15} />
          </button>
        </div>
        <div className="bookmark-sub">
          <span className="accent-text">{bm.domain}</span>
          <span className="muted">·</span>
          <span className="muted">{formatRelativeDate(lang, bm.created_at)}</span>
        </div>
        {bm.excerpt && <p className="bookmark-excerpt">{bm.excerpt}</p>}
        <div className="tag-row">
          <span className="pill badge" style={{ background: typeColor }}>
            {tr(lang, meta.label)}
          </span>
          {bm.tags.map((t) => (
            <span className="tag-pill" key={t}>
              <Tag size={10} /> {t}
            </span>
          ))}
        </div>
        <div className="bookmark-actions">
          <a
            className="btn btn-primary btn-sm"
            href={bm.url}
            target="_blank"
            rel="noopener noreferrer"
          >
            <ExternalLink size={12} /> {tr(lang, 'Open link')}
          </a>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => openModal({ type: 'bookmarkForm', id: bm.id })}
          >
            {tr(lang, 'Edit')}
          </button>
          <button className="btn btn-ghost btn-sm" onClick={() => toggleArchive(bm.id)}>
            {tr(lang, bm.archived ? 'Restore' : 'Archive')}
          </button>
        </div>
      </article>
    );
  }

  return (
    <div className="split-view">
      <aside className="side-panel">
        <div className="side-head">
          <div>
            <div className="side-title">{tr(lang, 'Bookmarks')}</div>
            <div className="muted tiny">{tr(lang, 'Collections & filters')}</div>
          </div>
        </div>
        <div className="scope-row">
          {SCOPES.map((s) => (
            <button
              key={s.id}
              className={`scope-btn ${scopeEq(ui.bmScope, s.id) ? 'active' : ''}`}
              onClick={() => patchUi({ bmScope: { kind: s.id } as BookmarkScope })}
            >
              {tr(lang, s.label)}
            </button>
          ))}
        </div>
        <div className="side-section-head">
          <span className="muted tiny">{tr(lang, 'Collections')}</span>
          <button
            className="icon-btn"
            title={tr(lang, 'New collection')}
            onClick={() => openModal({ type: 'collectionForm' })}
          >
            <Plus size={14} />
          </button>
        </div>
        <div className="collection-list">
          {data.collections.map((col) => {
            const active = ui.bmScope.kind === 'collection' && ui.bmScope.id === col.id;
            return (
              <div className="collection-row" key={col.id}>
                <span className="dot" style={{ background: hexToColor(col.color) }} />
                <button
                  className={`scope-btn fill ${active ? 'active' : ''}`}
                  onClick={() => patchUi({ bmScope: { kind: 'collection', id: col.id } })}
                >
                  {col.name}
                </button>
                <button
                  className="icon-btn"
                  title={tr(lang, 'Edit collection')}
                  onClick={() => openModal({ type: 'collectionForm', id: col.id })}
                >
                  <Settings size={12} />
                </button>
              </div>
            );
          })}
          {data.collections.length === 0 && (
            <div className="muted tiny pad-6">{tr(lang, 'No collections yet.')}</div>
          )}
        </div>
      </aside>

      <section className="main-panel">
        <div className="page-toolbar">
          <input
            className="input toolbar-search grow"
            placeholder={tr(lang, 'Search bookmarks, URLs, tags...')}
            value={ui.bmSearch}
            onChange={(e) => patchUi({ bmSearch: e.target.value })}
          />
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => patchUi({ bmSort: nextSort(ui.bmSort) })}
          >
            ⇅ {sortLabel(ui.bmSort)}
          </button>
          <button
            className="btn btn-primary btn-sm"
            onClick={() => openModal({ type: 'bookmarkForm' })}
          >
            <BookmarkIcon size={13} /> {tr(lang, 'Save bookmark')}
          </button>
        </div>
        <div className="scroll-area">
          {items.length === 0 ? (
            <div className="empty-state">
              <BookmarkIcon size={28} />
              <div>{tr(lang, 'No bookmarks in this section.')}</div>
            </div>
          ) : (
            <div className="bookmark-list">
              {items.map((bm) => (
                <BookmarkCard key={bm.id} bm={bm} />
              ))}
            </div>
          )}
        </div>
      </section>
    </div>
  );
}
