import { useEffect, useMemo, useRef, useState } from 'react';
import {
  Archive,
  Calendar as CalendarIcon,
  CheckSquare,
  GripVertical,
  LayoutGrid,
  MessageSquare,
  MoreHorizontal,
  Pencil,
  Plus,
  Settings,
  Tag,
  X,
} from 'lucide-react';
import { useApp } from '../store';
import { formatShortDate, tr, trf } from '../i18n';
import { PRIORITY_META } from '../constants';
import {
  activeBoard,
  filteredCards,
  sortByPosition,
} from '../selectors';
import {
  getDueState,
  getInitials,
  hexToColor,
  isImageAttachment,
  nowSec,
  uid,
} from '../utils';
import type { BoardCard, WorkspaceData } from '../types';

interface DropTarget {
  listId: string;
  cardId: string | null;
  top: boolean;
}

function CardVisual({
  card,
  data,
  ghost = false,
}: {
  card: BoardCard;
  data: WorkspaceData;
  ghost?: boolean;
}) {
  const { lang, resolveLabel, resolveProject } = useApp();
  const firstImage = card.attachments.find((a) => isImageAttachment(a));
  return (
    <div className={`kanban-card-visual ${ghost ? 'ghost' : ''}`}>
      {firstImage && (
        <div className="card-cover">
          <img src={firstImage.url} alt="" loading="lazy" draggable={false} />
        </div>
      )}
      <div className={firstImage ? 'card-inner with-cover' : 'card-inner'}>
        {card.label_ids.length > 0 && (
          <div className="card-labels">
            {card.label_ids.map((lid) => {
              const l = resolveLabel(lid);
              if (!l) return null;
              return (
                <span
                  key={lid}
                  className="label-badge"
                  style={{ background: hexToColor(l.color) }}
                >
                  {tr(lang, l.name)}
                </span>
              );
            })}
          </div>
        )}
        <div className="card-header-row">
          {card.project_id && (
            (() => {
              const p = resolveProject(card.project_id);
              if (!p) return null;
              return (
                <span className="pill badge project-pill" style={{ background: hexToColor(p.color) }}>
                  <span className="dot lg" style={{ background: hexToColor(p.color) }} />
                  {tr(lang, p.name)}
                </span>
              );
            })()
          )}
          {card.priority !== 'medium' && (
            <span
              className="pill badge"
              style={{ background: PRIORITY_META[card.priority].color }}
            >
              {tr(lang, PRIORITY_META[card.priority].label)}
            </span>
          )}
        </div>
        <div className={`card-title ${card.is_completed ? 'completed' : ''}`}>{card.title}</div>
        <div className="card-meta">
          {card.due_date && (
            <span className={`pill due-${getDueState(card.due_date, card.is_completed)}`}>
              {formatShortDate(lang, card.due_date)}
            </span>
          )}
          {card.checklist_total > 0 && (
            <span
              className={`meta-item ${
                card.checklist_done === card.checklist_total ? 'success' : ''
              }`}
            >
              <CheckSquare size={14} />
              {card.checklist_done}/{card.checklist_total}
            </span>
          )}
          {card.comment_count > 0 && (
            <span className="meta-item">
              <MessageSquare size={14} />
              {card.comment_count}
            </span>
          )}
          {card.assignee_name && (
            <span className="avatar" style={{ width: 20, height: 20, fontSize: 9 }}>
              {getInitials(card.assignee_name)}
            </span>
          )}
        </div>
      </div>
    </div>
  );
}

function adjustColor(hex: string, dark: boolean): string {
  const c = hexToColor(hex);
  const r = parseInt(c.slice(1, 3), 16);
  const g = parseInt(c.slice(3, 5), 16);
  const b = parseInt(c.slice(5, 7), 16);
  const adj = (v: number) => {
    const n = v / 255;
    const out = dark ? Math.max(n * 0.35, 0.02) : n + (1 - n) * 0.78;
    return Math.round(out * 255);
  };
  return `rgb(${adj(r)}, ${adj(g)}, ${adj(b)})`;
}

function backgroundUrl(value: string): string | null {
  if (!value) return null;
  if (/^(https?:)?\/\//i.test(value) || value.startsWith('/')) return value;
  if (value.startsWith('data:')) return value;
  return null;
}

export function KanbanView() {
  const { data, lang, ui, patchUi, openModal, mutate, currentUid, currentUserName } = useApp();
  const board = activeBoard(data);
  const boardId = board?.id ?? '';
  const [newListTitle, setNewListTitle] = useState('');
  const [newCardTitle, setNewCardTitle] = useState('');
  const [cardLimits, setCardLimits] = useState<Record<string, number>>({});

  // Drag state
  const [drag, setDrag] = useState<{
    cardId: string;
    x: number;
    y: number;
    drop: DropTarget | null;
  } | null>(null);
  const dragRef = useRef(drag);
  dragRef.current = drag;
  const suppressClickRef = useRef(0);
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const savedScrollLeft = useRef(0);

  useEffect(() => {
    const el = scrollRef.current;
    if (!el) return;
    const onScroll = () => {
      savedScrollLeft.current = el.scrollLeft;
    };
    el.addEventListener('scroll', onScroll);
    return () => el.removeEventListener('scroll', onScroll);
  }, []);

  useEffect(() => {
    const el = scrollRef.current;
    if (!el) return;
    const raf = requestAnimationFrame(() => {
      el.scrollLeft = savedScrollLeft.current;
    });
    return () => cancelAnimationFrame(raf);
  }, [ui.modal]);

  // List (column) drag state
  const [listDrag, setListDrag] = useState<{
    listId: string;
    x: number;
    y: number;
    drop: { listId: string; before: boolean } | null;
  } | null>(null);
  const listDragRef = useRef(listDrag);
  listDragRef.current = listDrag;

  const cards = useMemo(
    () => filteredCards(data, ui.kanbanFilter),
    [data, ui.kanbanFilter]
  );
  const openCount = cards.filter((c) => !c.is_completed).length;

  const lists = sortByPosition(
    data.lists.filter((l) => l.board_id === boardId && !l.archived)
  );

  const archivedCount =
    data.cards.filter((c) => c.archived && c.board_id === boardId).length +
    data.lists.filter((l) => l.archived && l.board_id === boardId).length;

  function addList() {
    const title = newListTitle.trim();
    if (!title) return;
    mutate((d) => {
      const now = nowSec();
      const maxPos = d.lists
        .filter((l) => l.board_id === boardId)
        .reduce((m, l) => Math.max(m, l.position), 0);
      d.lists.push({
        id: uid(),
        board_id: boardId,
        owner_id: currentUid(),
        title,
        position: maxPos + 1000,
        wip_limit: 0,
        archived: false,
        created_at: now,
        updated_at: now,
      });
    });
    setNewListTitle('');
    patchUi({ addingList: false });
  }

  function addCard(listId: string) {
    const title = newCardTitle.trim();
    if (!title) return;
    mutate((d) => {
      const now = nowSec();
      const maxPos = d.cards
        .filter((c) => c.list_id === listId)
        .reduce((m, c) => Math.max(m, c.position), 0);
      const proj =
        d.projects.find((p) => p.is_default) || d.projects[0] || null;
      d.cards.push({
        id: uid(),
        board_id: boardId,
        list_id: listId,
        project_id: proj?.id ?? '',
        owner_id: currentUid(),
        title,
        description: '',
        position: maxPos + 1000,
        priority: 'medium',
        label_ids: [],
        attached_bookmark_ids: [],
        due_date: '',
        is_completed: false,
        assignee_name: currentUserName(),
        checklist_total: 0,
        checklist_done: 0,
        comment_count: 0,
        attachments: [],
        archived: false,
        created_at: now,
        updated_at: now,
      });
    });
    setNewCardTitle('');
    patchUi({ addingCardListId: null });
  }

  function deleteList(listId: string) {
    mutate((d) => {
      d.lists = d.lists.filter((l) => l.id !== listId);
      d.cards = d.cards.filter((c) => c.list_id !== listId);
    });
  }

  function reorderCard(cardId: string, listId: string, beforeId: string | null) {
    mutate((d) => {
      const now = nowSec();
      const ids = sortByPosition(
        d.cards.filter(
          (c) => c.list_id === listId && c.id !== cardId && c.board_id === boardId && !c.archived
        )
      ).map((c) => c.id);
      let idx = beforeId ? ids.indexOf(beforeId) : -1;
      if (idx < 0) idx = ids.length;
      ids.splice(idx, 0, cardId);
      const dragged = d.cards.find((c) => c.id === cardId);
      if (dragged) {
        dragged.list_id = listId;
        dragged.updated_at = now;
      }
      ids.forEach((id, i) => {
        const c = d.cards.find((x) => x.id === id);
        if (c) c.position = (i + 1) * 1000;
      });
    });
  }

  function autoScroll(x: number) {
    const el = scrollRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const edge = 56;
    if (x < rect.left + edge) el.scrollLeft -= Math.max(8, (rect.left + edge - x) * 0.25);
    else if (x > rect.right - edge) el.scrollLeft += Math.max(8, (x - (rect.right - edge)) * 0.25);
  }

  function reorderList(listId: string, beforeListId: string | null) {
    mutate((d) => {
      const now = nowSec();
      const ids = sortByPosition(
        d.lists.filter((l) => l.board_id === boardId && !l.archived && l.id !== listId)
      ).map((l) => l.id);
      let idx = beforeListId ? ids.indexOf(beforeListId) : -1;
      if (idx < 0) idx = ids.length;
      ids.splice(idx, 0, listId);
      ids.forEach((id, i) => {
        const l = d.lists.find((x) => x.id === id);
        if (l) {
          l.position = (i + 1) * 1000;
          l.updated_at = now;
        }
      });
    });
  }

  function startListDrag(listId: string, e: React.PointerEvent) {
    if (e.button !== undefined && e.button !== 0) return;
    if (dragRef.current) return;
    e.preventDefault();
    e.stopPropagation();
    const startX = e.clientX;
    const startY = e.clientY;
    let active = false;

    const computeListDrop = (
      x: number,
      y: number
    ): { listId: string; before: boolean } | null => {
      const el = document.elementFromPoint(x, y);
      if (!el) return null;
      const colEl = el.closest('[data-col-id]') as HTMLElement | null;
      if (!colEl) return null;
      const targetId = colEl.dataset.colId || '';
      if (!targetId || targetId === listId) return null;
      const rect = colEl.getBoundingClientRect();
      return { listId: targetId, before: x < rect.left + rect.width / 2 };
    };

    const onMove = (ev: PointerEvent) => {
      if (!active && Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
      active = true;
      ev.preventDefault();
      autoScroll(ev.clientX);
      setListDrag({
        listId,
        x: ev.clientX,
        y: ev.clientY,
        drop: computeListDrop(ev.clientX, ev.clientY),
      });
    };
    const finish = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', finish);
      window.removeEventListener('pointercancel', finish);
      const d = listDragRef.current;
      if (active && d?.drop) {
        const drop = d.drop;
        const others = sortByPosition(
          data.lists.filter((l) => l.board_id === boardId && !l.archived && l.id !== listId)
        );
        let beforeListId: string | null = null;
        const idx = others.findIndex((l) => l.id === drop.listId);
        if (idx >= 0) beforeListId = drop.before ? drop.listId : others[idx + 1]?.id ?? null;
        reorderList(listId, beforeListId);
        suppressClickRef.current = Date.now();
      } else if (active) {
        suppressClickRef.current = Date.now();
      }
      setListDrag(null);
    };
    window.addEventListener('pointermove', onMove, { passive: false });
    window.addEventListener('pointerup', finish);
    window.addEventListener('pointercancel', finish);
  }

  function startDrag(cardId: string, e: React.PointerEvent) {
    if (e.button !== undefined && e.button !== 0) return;
    if (listDragRef.current) return;
    e.preventDefault();
    e.stopPropagation();
    const startX = e.clientX;
    const startY = e.clientY;
    let active = false;

    const computeDrop = (x: number, y: number): DropTarget | null => {
      const el = document.elementFromPoint(x, y);
      if (!el) return null;
      const cardEl = el.closest('[data-card-id]') as HTMLElement | null;
      if (cardEl) {
        const listId = cardEl.dataset.listId || '';
        const targetCardId = cardEl.dataset.cardId || '';
        if (!listId || targetCardId === cardId) return null;
        const rect = cardEl.getBoundingClientRect();
        return { listId, cardId: targetCardId, top: y < rect.top + rect.height / 2 };
      }
      const listEl = el.closest('[data-list-id]') as HTMLElement | null;
      if (listEl) {
        return { listId: listEl.dataset.listId || '', cardId: null, top: false };
      }
      return null;
    };

    const onMove = (ev: PointerEvent) => {
      const dx = ev.clientX - startX;
      const dy = ev.clientY - startY;
      if (!active && Math.hypot(dx, dy) < 6) return;
      active = true;
      ev.preventDefault();
      autoScroll(ev.clientX);
      const drop = computeDrop(ev.clientX, ev.clientY);
      setDrag({ cardId, x: ev.clientX, y: ev.clientY, drop });
    };
    const finish = (ev: PointerEvent) => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', finish as any);
      window.removeEventListener('pointercancel', finish as any);
      const d = dragRef.current;
      if (active && d?.drop) {
        const drop = d.drop;
        let beforeId: string | null = null;
        const listCards = sortByPosition(
          data.cards.filter(
            (c) => c.list_id === drop.listId && c.id !== cardId && c.board_id === boardId && !c.archived
          )
        );
        if (drop.cardId) {
          const idx = listCards.findIndex((c) => c.id === drop.cardId);
          if (idx >= 0) {
            beforeId = drop.top ? drop.cardId : listCards[idx + 1]?.id ?? null;
          }
        }
        reorderCard(cardId, drop.listId, beforeId);
        suppressClickRef.current = Date.now();
      } else if (active) {
        suppressClickRef.current = Date.now();
      }
      setDrag(null);
      void ev;
    };
    window.addEventListener('pointermove', onMove, { passive: false });
    window.addEventListener('pointerup', finish as any);
    window.addEventListener('pointercancel', finish as any);
  }

  // Cleanup listeners on unmount
  useEffect(() => {
    return () => setDrag(null);
  }, []);

  const draggedCard = drag ? data.cards.find((c) => c.id === drag.cardId) : null;

  const bg = board?.background_type;
  const bgImg = bg === 'image' && board ? backgroundUrl(board.background_value) : null;
  const bgColor =
    board && (bg === 'color' || bg === 'gradient')
      ? adjustColor(board.background_value, data.dark_mode)
      : undefined;

  return (
    <div
      className="kanban-view"
      style={
        bgImg
          ? {
              backgroundImage: `linear-gradient(rgba(5,8,16,0.55), rgba(5,8,16,0.55)), url(${bgImg})`,
            }
          : { background: bgColor ?? 'var(--bg-base)' }
      }
    >
      <div className="kanban-toolbar">
        <div className="toolbar-title">
          <div className="view-title">{board?.title || tr(lang, 'Kanban board')}</div>
          <div className="muted small">
            {trf(lang, '{0} open cards', [openCount])}
          </div>
        </div>
        <div className="toolbar-controls">
          <input
            className="input toolbar-search"
            placeholder={tr(lang, 'Search cards...')}
            value={ui.kanbanFilter}
            onChange={(e) => patchUi({ kanbanFilter: e.target.value })}
          />
          <div className="segmented">
            <button
              className={`seg-btn ${ui.viewMode === 'board' ? 'active' : ''}`}
              onClick={() => patchUi({ viewMode: 'board' })}
            >
              <LayoutGrid size={16} /> {tr(lang, 'Board')}
            </button>
            <button
              className={`seg-btn ${ui.viewMode === 'calendar' ? 'active' : ''}`}
              onClick={() => patchUi({ viewMode: 'calendar' })}
            >
              <CalendarIcon size={16} /> {tr(lang, 'Calendar')}
            </button>
          </div>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => openModal({ type: 'archived' })}
          >
            <Archive size={17} /> {tr(lang, 'Archived')} ({archivedCount})
          </button>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => openModal({ type: 'labelManager' })}
          >
            <Tag size={16} /> {tr(lang, 'Tags')}
          </button>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => openModal({ type: 'boardSettings' })}
          >
            <Settings size={17} /> {tr(lang, 'Customize')}
          </button>
        </div>
      </div>

      <div className="kanban-scroll" ref={scrollRef}>
        {lists.map((list) => {
          const listCards = sortByPosition(cards.filter((c) => c.list_id === list.id));
          const limit = cardLimits[list.id] ?? 100;
          const visible = listCards.slice(0, limit);
          const remaining = listCards.length - limit;
          const countLabel =
            list.wip_limit > 0 ? `${listCards.length}/${list.wip_limit}` : String(listCards.length);
          const isTarget = drag?.drop?.listId === list.id;
          const isListDragging = listDrag?.listId === list.id;
          const listDrop = listDrag?.drop?.listId === list.id ? listDrag.drop : null;
          return (
            <section
              key={list.id}
              className={`kanban-col ${isTarget ? 'drop-target' : ''} ${
                isListDragging ? 'list-dragging' : ''
              } ${listDrop?.before ? 'drop-before' : ''} ${
                listDrop && !listDrop.before ? 'drop-after' : ''
              }`}
              data-list-id={list.id}
              data-col-id={list.id}
            >
              <div
                className="kanban-col-head"
                onPointerDown={(e) => {
                  if (e.pointerType !== 'mouse') return;
                  if ((e.target as HTMLElement).closest('button, a, input, .col-drag-handle'))
                    return;
                  startListDrag(list.id, e);
                }}
              >
                <span
                  className="col-drag-handle"
                  title="Drag to reorder"
                  onPointerDown={(e) => startListDrag(list.id, e)}
                >
                  <GripVertical size={17} />
                </span>
                <div className="kanban-col-title">{list.title}</div>
                <span className="pill count-pill">{countLabel}</span>
                <button
                  className="icon-btn"
                  title={tr(lang, 'Edit list')}
                  onClick={() => openModal({ type: 'listForm', id: list.id })}
                >
                  <Pencil size={16} />
                </button>
                <button
                  className="icon-btn"
                  title={tr(lang, 'Delete list')}
                  onClick={() => deleteList(list.id)}
                >
                  <X size={17} />
                </button>
              </div>

              <div className="kanban-col-cards">
                {visible.map((card) => (
                  <div
                    key={card.id}
                    className={`kanban-card ${drag?.cardId === card.id ? 'dragging' : ''}`}
                    data-card-id={card.id}
                    data-list-id={list.id}
                    onClick={() => {
                      if (Date.now() - suppressClickRef.current < 350) return;
                      openModal({ type: 'cardDetail', id: card.id });
                    }}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      openModal({ type: 'cardMenu', id: card.id });
                    }}
                    onPointerDown={(e) => {
                      if (e.pointerType !== 'mouse') return;
                      if ((e.target as HTMLElement).closest('button, a, input, .card-drag-handle'))
                        return;
                      startDrag(card.id, e);
                    }}
                  >
                    <CardVisual card={card} data={data} />
                    <button
                      className="card-more"
                      title="Card menu"
                      onClick={(e) => {
                        e.stopPropagation();
                        openModal({ type: 'cardMenu', id: card.id });
                      }}
                    >
                      <MoreHorizontal size={17} />
                    </button>
                    <span
                      className="card-drag-handle"
                      title="Drag to move"
                      onPointerDown={(e) => startDrag(card.id, e)}
                    >
                      <GripVertical size={17} />
                    </span>
                  </div>
                ))}
                {remaining > 0 && (
                  <button
                    className="btn btn-ghost btn-block btn-sm"
                    onClick={() =>
                      setCardLimits((prev) => ({ ...prev, [list.id]: limit + 100 }))
                    }
                  >
                    {trf(lang, 'Show {0} more', [remaining])}
                  </button>
                )}
              </div>

              {ui.addingCardListId === list.id ? (
                <div className="add-card-form">
                  <input
                    className="input"
                    placeholder={tr(lang, 'Card title...')}
                    value={newCardTitle}
                    autoFocus
                    onChange={(e) => setNewCardTitle(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === 'Enter') {
                        e.preventDefault();
                        addCard(list.id);
                      }
                      if (e.key === 'Escape') {
                        e.stopPropagation();
                        patchUi({ addingCardListId: null });
                      }
                    }}
                  />
                  <div className="row gap-8">
                    <button className="btn btn-primary btn-sm" onClick={() => addCard(list.id)}>
                      {tr(lang, 'Add card')}
                    </button>
                    <button
                      className="btn btn-ghost btn-sm"
                      onClick={() => patchUi({ addingCardListId: null })}
                    >
                      {tr(lang, 'Cancel')}
                    </button>
                  </div>
                </div>
              ) : (
                <button
                  className="btn btn-ghost btn-block btn-sm add-card-btn"
                  onClick={() => {
                    setNewCardTitle('');
                    patchUi({ addingCardListId: list.id });
                  }}
                >
                  <Plus size={17} /> {tr(lang, 'Add card')}
                </button>
              )}
            </section>
          );
        })}

        {ui.addingList ? (
          <section className="kanban-col add-list-col">
            <input
              className="input"
              placeholder={tr(lang, 'List name...')}
              value={newListTitle}
              autoFocus
              onChange={(e) => setNewListTitle(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  addList();
                }
                if (e.key === 'Escape') {
                  e.stopPropagation();
                  patchUi({ addingList: false });
                }
              }}
            />
            <div className="row gap-8">
              <button className="btn btn-primary btn-sm" onClick={addList}>
                {tr(lang, 'Add list')}
              </button>
              <button
                className="btn btn-ghost btn-sm"
                onClick={() => patchUi({ addingList: false })}
              >
                {tr(lang, 'Cancel')}
              </button>
            </div>
          </section>
        ) : (
          <button
            className="btn btn-outline btn-add-list"
            onClick={() => {
              setNewListTitle('');
              patchUi({ addingList: true });
            }}
          >
            <Plus size={18} /> {tr(lang, 'Add list')}
          </button>
        )}
      </div>

      {drag && draggedCard && (
        <div
          className="drag-ghost"
          style={{ left: drag.x + 10, top: drag.y - 20 }}
        >
          <CardVisual card={draggedCard} data={data} ghost />
        </div>
      )}

      {listDrag && (() => {
        const list = data.lists.find((l) => l.id === listDrag.listId);
        if (!list) return null;
        const count = cards.filter((c) => c.list_id === list.id).length;
        const countLabel =
          list.wip_limit > 0 ? `${count}/${list.wip_limit}` : String(count);
        return (
          <div
            className="drag-ghost list-ghost"
            style={{ left: listDrag.x - 140, top: listDrag.y - 18 }}
          >
            <div className="kanban-col-head">
              <GripVertical size={17} />
              <div className="kanban-col-title">{list.title}</div>
              <span className="pill count-pill">{countLabel}</span>
            </div>
          </div>
        );
      })()}
    </div>
  );
}
