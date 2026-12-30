import { useEffect, useMemo, useRef, useState } from 'react';
import {
  Archive,
  Check,
  CheckCircle2,
  ChevronDown,
  Kanban,
  Pencil,
  Plus,
  RotateCcw,
  Trash2,
  X,
} from 'lucide-react';
import { useApp } from '../../store';
import { formatRelativeDate, tr, trf } from '../../i18n';
import {
  BACKGROUND_PRESETS,
  BOARD_LABELS,
  LABEL_COLORS,
  PRIORITY_META,
  PRIORITY_ORDER,
  PROJECT_COLORS,
} from '../../constants';
import {
  getInitials,
  hexToColor,
  isImageAttachment,
  nowSec,
  parseTrelloJson,
  truncateTitle,
  uid,
} from '../../utils';
import { api } from '../../api';
import { AttachmentSection, ColorSwatches, Field, MarkdownEditor, ModalShell } from '../ui';
import type { BoardLabel, BoardCard, CardPriority } from '../../types';

// ---------------- Card detail ----------------

export function CardDetailModal({ cardId }: { cardId: string }) {
  const {
    data,
    lang,
    openModal,
    closeModal,
    mutate,
    currentUid,
    currentUserName,
  } = useApp();
  const card = data.cards.find((c) => c.id === cardId);
  const [title, setTitle] = useState(card?.title ?? '');
  const [desc, setDesc] = useState(card?.description ?? '');
  const [due, setDue] = useState(card?.due_date ?? '');
  const [assignee, setAssignee] = useState(card?.assignee_name ?? '');
  const [checklistText, setChecklistText] = useState('');
  const [commentText, setCommentText] = useState('');
  const [dropdown, setDropdown] = useState<'project' | 'priority' | null>(null);
  const [ddQuery, setDdQuery] = useState('');
  const ddRef = useRef(dropdown);
  ddRef.current = dropdown;

  // Escape closes the open dropdown before closing the modal.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && ddRef.current) {
        e.preventDefault();
        e.stopPropagation();
        setDropdown(null);
        setDdQuery('');
      }
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, []);

  if (!card) {
    return (
      <ModalShell title={tr(lang, 'Card not found')} onClose={closeModal} size="md">
        <button className="btn btn-ghost" onClick={closeModal}>
          {tr(lang, 'Close')}
        </button>
      </ModalShell>
    );
  }

  const board = data.boards[0];
  const labels = board?.labels ?? [];
  const checklists = data.checklists
    .filter((i) => i.card_id === card.id)
    .sort((a, b) => a.position - b.position);
  const comments = data.comments
    .filter((c) => c.card_id === card.id)
    .sort((a, b) => b.created_at - a.created_at);
  const project = data.projects.find((p) => p.id === card.project_id);
  const firstImage = card.attachments.find((a) => isImageAttachment(a));

  function toggleLabel(labelId: string) {
    mutate((d) => {
      const c = d.cards.find((x) => x.id === cardId);
      if (!c) return;
      const pos = c.label_ids.indexOf(labelId);
      if (pos >= 0) c.label_ids.splice(pos, 1);
      else if (c.label_ids.length < LABEL_COLORS.length) c.label_ids.push(labelId);
      c.updated_at = nowSec();
    });
  }

  function setPriority(p: CardPriority) {
    mutate((d) => {
      const c = d.cards.find((x) => x.id === cardId);
      if (c) {
        c.priority = p;
        c.updated_at = nowSec();
      }
    });
    setDropdown(null);
    setDdQuery('');
  }

  function setProject(pid: string) {
    mutate((d) => {
      const c = d.cards.find((x) => x.id === cardId);
      if (c) {
        c.project_id = pid;
        c.updated_at = nowSec();
      }
    });
    setDropdown(null);
    setDdQuery('');
  }

  function toggleDone() {
    mutate((d) => {
      const c = d.cards.find((x) => x.id === cardId);
      if (c) {
        c.is_completed = !c.is_completed;
        c.updated_at = nowSec();
      }
    });
  }

  function addChecklist() {
    const text = checklistText.trim();
    if (!text) return;
    mutate((d) => {
      const now = nowSec();
      const maxPos = d.checklists
        .filter((i) => i.card_id === cardId)
        .reduce((m, i) => Math.max(m, i.position), 0);
      d.checklists.push({
        id: uid(),
        board_id: d.boards[0]?.id ?? '',
        card_id: cardId,
        owner_id: currentUid(),
        text,
        done: false,
        position: maxPos + 1000,
        created_at: now,
        updated_at: now,
      });
      const c = d.cards.find((x) => x.id === cardId);
      if (c) {
        c.checklist_total += 1;
        c.updated_at = now;
      }
    });
    setChecklistText('');
  }

  function recalcCard(d: typeof data, cardId: string) {
    const items = d.checklists.filter((i) => i.card_id === cardId);
    const c = d.cards.find((x) => x.id === cardId);
    if (c) {
      c.checklist_total = items.length;
      c.checklist_done = items.filter((i) => i.done).length;
      c.updated_at = nowSec();
    }
  }

  function toggleChecklist(itemId: string) {
    mutate((d) => {
      const item = d.checklists.find((i) => i.id === itemId);
      if (!item) return;
      item.done = !item.done;
      item.updated_at = nowSec();
      recalcCard(d, item.card_id);
    });
  }

  function deleteChecklist(itemId: string) {
    mutate((d) => {
      const item = d.checklists.find((i) => i.id === itemId);
      if (!item) return;
      const cid = item.card_id;
      d.checklists = d.checklists.filter((i) => i.id !== itemId);
      recalcCard(d, cid);
    });
  }

  function addComment() {
    const text = commentText.trim();
    if (!text) return;
    mutate((d) => {
      const now = nowSec();
      d.comments.push({
        id: uid(),
        board_id: d.boards[0]?.id ?? '',
        card_id: cardId,
        owner_id: currentUid(),
        author_name: currentUserName(),
        text,
        created_at: now,
        updated_at: now,
      });
      const c = d.cards.find((x) => x.id === cardId);
      if (c) {
        c.comment_count += 1;
        c.updated_at = now;
      }
    });
    setCommentText('');
  }

  function saveChanges() {
    mutate((d) => {
      const c = d.cards.find((x) => x.id === cardId);
      if (!c) return;
      const t = title.trim();
      if (t) c.title = t;
      c.description = desc;
      c.due_date = due.trim();
      c.assignee_name = assignee.trim();
      c.updated_at = nowSec();
    });
    closeModal();
  }

  function archiveCard() {
    mutate((d) => {
      const c = d.cards.find((x) => x.id === cardId);
      if (c) {
        c.archived = !c.archived;
        c.updated_at = nowSec();
      }
    });
    closeModal();
  }

  function deleteCard() {
    mutate((d) => {
      d.cards = d.cards.filter((c) => c.id !== cardId);
      d.checklists = d.checklists.filter((i) => i.card_id !== cardId);
      d.comments = d.comments.filter((c) => c.card_id !== cardId);
    });
    closeModal();
  }

  const ddMatchedProjects = data.projects.filter(
    (p) => !p.archived && p.name.toLowerCase().includes(ddQuery.trim().toLowerCase())
  );
  const ddNoProject =
    !ddQuery.trim() ||
    tr(lang, 'No project').toLowerCase().includes(ddQuery.trim().toLowerCase());
  const ddMatchedPriorities = PRIORITY_ORDER.filter((p) =>
    tr(lang, PRIORITY_META[p].label).toLowerCase().includes(ddQuery.trim().toLowerCase())
  );

  const header = (
    <div className="card-detail-header">
      <div className="modal-title-wrap">
        <div className="modal-title">{tr(lang, 'Card details')}</div>
        <div className="modal-subtitle truncate">{card.title}</div>
      </div>
      <div className="card-detail-head-actions">
        <button
          className={`btn btn-chip ${dropdown === 'project' ? 'active' : ''}`}
          onClick={() => {
            setDropdown(dropdown === 'project' ? null : 'project');
            setDdQuery('');
          }}
        >
          <span
            className="dot"
            style={{ background: project ? hexToColor(project.color) : '#62708F' }}
          />
          <span>{project ? project.name : tr(lang, 'Project')}</span>
          <ChevronDown size={12} />
        </button>
        <button
          className={`btn btn-chip ${dropdown === 'priority' ? 'active' : ''}`}
          onClick={() => {
            setDropdown(dropdown === 'priority' ? null : 'priority');
            setDdQuery('');
          }}
        >
          <span
            className="dot"
            style={{ background: PRIORITY_META[card.priority].color }}
          />
          <span>{tr(lang, PRIORITY_META[card.priority].label)}</span>
          <ChevronDown size={12} />
        </button>
        <button
          className={`btn btn-sm ${card.is_completed ? 'btn-primary' : 'btn-ghost'}`}
          onClick={toggleDone}
        >
          <CheckCircle2 size={13} />{' '}
          {tr(lang, card.is_completed ? 'Done' : 'Mark done')}
        </button>
      </div>
    </div>
  );

  return (
    <ModalShell
      header={header}
      onClose={closeModal}
      size="xl"
      className="card-detail-modal"
      footer={
        <div className="modal-foot-row">
          <button className="btn btn-ghost btn-sm" onClick={archiveCard}>
            <Archive size={13} /> {tr(lang, card.archived ? 'Restore' : 'Archive')}
          </button>
          <button className="btn btn-danger btn-sm" onClick={deleteCard}>
            <Trash2 size={13} /> {tr(lang, 'Delete card')}
          </button>
          <span className="header-spacer" />
          <button className="btn btn-primary" onClick={saveChanges}>
            {tr(lang, 'Save changes')}
          </button>
        </div>
      }
    >
      {dropdown && (
        <div className="card-dd-panel" ref={(el) => el?.scrollIntoView({ block: 'nearest' })}>
          <input
            className="input"
            placeholder={tr(lang, 'Search...')}
            value={ddQuery}
            autoFocus
            onChange={(e) => setDdQuery(e.target.value)}
          />
          <div className="card-dd-options">
            {dropdown === 'project' ? (
              <>
                {ddNoProject && (
                  <button className="card-dd-option" onClick={() => setProject('')}>
                    <span className="dot" style={{ background: '#62708F' }} />
                    <span>{tr(lang, 'No project')}</span>
                    <span className="header-spacer" />
                    {card.project_id === '' && <Check size={14} className="accent-text" />}
                  </button>
                )}
                {ddMatchedProjects.map((p) => (
                  <button
                    key={p.id}
                    className="card-dd-option"
                    onClick={() => setProject(p.id)}
                  >
                    <span className="dot" style={{ background: hexToColor(p.color) }} />
                    <span>{p.name}</span>
                    <span className="header-spacer" />
                    {card.project_id === p.id && <Check size={14} className="accent-text" />}
                  </button>
                ))}
                {!ddNoProject && ddMatchedProjects.length === 0 && (
                  <div className="muted small pad-8">{tr(lang, 'No results')}</div>
                )}
              </>
            ) : (
              <>
                {ddMatchedPriorities.map((p) => (
                  <button
                    key={p}
                    className="card-dd-option"
                    onClick={() => setPriority(p)}
                  >
                    <span className="dot" style={{ background: PRIORITY_META[p].color }} />
                    <span>{tr(lang, PRIORITY_META[p].label)}</span>
                    <span className="header-spacer" />
                    {card.priority === p && <Check size={14} className="accent-text" />}
                  </button>
                ))}
                {ddMatchedPriorities.length === 0 && (
                  <div className="muted small pad-8">{tr(lang, 'No results')}</div>
                )}
              </>
            )}
          </div>
        </div>
      )}

      {firstImage && (
        <div className="card-detail-cover">
          <img src={firstImage.url} alt="" />
        </div>
      )}

      <div className="card-detail-panes">
        <div className="card-detail-left">
          <Field label={tr(lang, 'Title')}>
            <input
              className="input"
              placeholder={tr(lang, 'Card title...')}
              value={title}
              onChange={(e) => setTitle(e.target.value)}
            />
          </Field>
          <Field label={tr(lang, 'Description')}>
            <MarkdownEditor
              value={desc}
              onChange={setDesc}
              placeholder={tr(lang, 'Add a detailed description...')}
            />
          </Field>
          <div className="two-col">
            <Field label={tr(lang, 'Due date (YYYY-MM-DD)')}>
              <input
                className="input"
                placeholder="2026-12-31"
                value={due}
                onChange={(e) => setDue(e.target.value)}
              />
            </Field>
            <Field label={tr(lang, 'Assignee')}>
              <input
                className="input"
                placeholder={tr(lang, 'Name...')}
                value={assignee}
                onChange={(e) => setAssignee(e.target.value)}
              />
            </Field>
          </div>

          <div className="field">
            <span className="field-label">{tr(lang, 'Labels')}</span>
            <div className="tag-row">
              {labels.map((l) => {
                const active = card.label_ids.includes(l.id);
                const lc = hexToColor(l.color);
                return (
                  <button
                    key={l.id}
                    className={`btn btn-chip ${active ? 'active' : ''}`}
                    onClick={() => toggleLabel(l.id)}
                  >
                    <span className="dot" style={{ background: lc }} />
                    <span>
                      {active ? `✓ ${tr(lang, l.name)}` : tr(lang, l.name)}
                    </span>
                  </button>
                );
              })}
              {labels.length === 0 && (
                <span className="muted small">{tr(lang, 'No labels yet.')}</span>
              )}
            </div>
          </div>

          <div className="field">
            <span className="field-label">{tr(lang, 'Checklist')}</span>
            <div className="checklist-rows">
              {checklists.map((item) => (
                <div className="checklist-row" key={item.id}>
                  <button className="checklist-toggle" onClick={() => toggleChecklist(item.id)}>
                    {item.done ? (
                      <CheckCircle2 size={14} className="success" />
                    ) : (
                      <X size={14} className="muted" />
                    )}
                    <span className={item.done ? 'done-text' : ''}>{item.text}</span>
                  </button>
                  <button
                    className="icon-btn"
                    title={tr(lang, 'Delete')}
                    onClick={() => deleteChecklist(item.id)}
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              ))}
            </div>
            <div className="row gap-8">
              <input
                className="input grow"
                placeholder={tr(lang, 'Add checklist item...')}
                value={checklistText}
                onChange={(e) => setChecklistText(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') {
                    e.preventDefault();
                    addChecklist();
                  }
                }}
              />
              <button className="btn btn-ghost btn-sm" onClick={addChecklist}>
                {tr(lang, 'Add')}
              </button>
            </div>
          </div>

          <AttachmentSection
            attachments={card.attachments}
            ownerId={currentUid()}
            onChange={(list) =>
              mutate((d) => {
                const c = d.cards.find((x) => x.id === cardId);
                if (c) {
                  c.attachments = list;
                  c.updated_at = nowSec();
                }
              })
            }
            onOpen={(index) =>
              openModal({
                type: 'lightbox',
                target: { kind: 'card', id: cardId },
                attachments: card.attachments,
                index,
              })
            }
          />
        </div>

        <aside className="card-detail-right">
          <div className="row gap-8">
            <input
              className="input grow"
              placeholder={tr(lang, 'Write a comment...')}
              value={commentText}
              onChange={(e) => setCommentText(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  addComment();
                }
              }}
            />
            <button className="btn btn-ghost btn-sm" onClick={addComment}>
              {tr(lang, 'Send')}
            </button>
          </div>
          <div className="field-label">{tr(lang, 'Comments')}</div>
          <div className="comments-list">
            {comments.map((cmt) => (
              <div className="comment-card" key={cmt.id}>
                <div className="comment-head">
                  <span className="avatar" style={{ width: 22, height: 22, fontSize: 9 }}>
                    {getInitials(cmt.author_name)}
                  </span>
                  <div>
                    <div className="accent-text tiny">{cmt.author_name}</div>
                    <div className="muted tiny">
                      {new Date(cmt.created_at * 1000).toLocaleTimeString([], {
                        hour: '2-digit',
                        minute: '2-digit',
                      })}{' '}
                      {formatRelativeDate(lang, cmt.created_at)}
                    </div>
                  </div>
                </div>
                <div className="comment-text">{cmt.text}</div>
              </div>
            ))}
            {comments.length === 0 && (
              <div className="muted small">{tr(lang, 'No comments yet.')}</div>
            )}
          </div>
        </aside>
      </div>
    </ModalShell>
  );
}

// ---------------- Board settings ----------------

export function BoardSettingsModal() {
  const { data, lang, mutate, closeModal, currentUid, showToast } = useApp();
  const board = data.boards[0];
  const [title, setTitle] = useState(board?.title ?? '');
  const [desc, setDesc] = useState(board?.description ?? '');
  const [bgType, setBgType] = useState(board?.background_type ?? 'image');
  const [bgValue, setBgValue] = useState(board?.background_value ?? '');
  const [uploading, setUploading] = useState(false);
  const fileRef = useRef<HTMLInputElement>(null);

  const isPreset = BACKGROUND_PRESETS.some((p) => p.value === bgValue);
  const customActive = bgType === 'image' && !isPreset;

  function save() {
    const t = title.trim();
    if (!t) return;
    mutate((d) => {
      const b = d.boards[0];
      if (!b) return;
      b.title = t;
      b.description = desc;
      b.background_type = bgType;
      b.background_value = bgValue;
      b.updated_at = nowSec();
    });
    closeModal();
  }

  async function uploadCustom(file: File) {
    setUploading(true);
    try {
      const dataUrl = await new Promise<string>((resolve, reject) => {
        const r = new FileReader();
        r.onload = () => resolve(String(r.result));
        r.onerror = () => reject(r.error);
        r.readAsDataURL(file);
      });
      setBgType('image');
      setBgValue(dataUrl);
    } catch (e) {
      showToast(`Failed: ${String((e as Error)?.message || e)}`, 'danger');
    } finally {
      setUploading(false);
    }
  }

  return (
    <ModalShell
      title={tr(lang, 'Board settings')}
      onClose={closeModal}
      size="lg"
      footer={
        <div className="modal-foot-row">
          <span className="header-spacer" />
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Cancel')}
          </button>
          <button className="btn btn-primary" onClick={save}>
            {tr(lang, 'Save changes')}
          </button>
        </div>
      }
    >
      <Field label={tr(lang, 'Board name')}>
        <input
          className="input"
          placeholder={tr(lang, 'Board name...')}
          value={title}
          onChange={(e) => setTitle(e.target.value)}
        />
      </Field>
      <Field label={tr(lang, 'Board description')}>
        <MarkdownEditor
          value={desc}
          onChange={setDesc}
          placeholder={tr(lang, 'Board description...')}
        />
      </Field>
      <div className="field">
        <span className="field-label">{tr(lang, 'Background')}</span>
        <div className="tag-row">
          {BACKGROUND_PRESETS.map((p) => (
            <button
              key={p.id}
              className={`btn btn-chip ${bgValue === p.value && bgType === p.type ? 'active' : ''}`}
              onClick={() => {
                setBgType(p.type);
                setBgValue(p.value);
              }}
            >
              {tr(lang, p.label)}
            </button>
          ))}
          <button
            className={`btn btn-chip ${customActive ? 'active' : ''}`}
            disabled={uploading}
            onClick={() => fileRef.current?.click()}
          >
            {uploading
              ? tr(lang, 'Uploading…')
              : customActive
                ? tr(lang, 'Custom image')
                : tr(lang, 'Custom image…')}
          </button>
          <input
            ref={fileRef}
            type="file"
            accept="image/*"
            hidden
            onChange={(e) => {
              const f = e.target.files?.[0];
              if (f) void uploadCustom(f);
              e.target.value = '';
            }}
          />
        </div>
        {customActive && (
          <div className="muted tiny">
            Custom images are stored in Cloudflare R2 and shared across devices.
          </div>
        )}
      </div>
    </ModalShell>
  );
}

// ---------------- Labels ----------------

export function LabelManagerModal() {
  const { data, lang, mutate, openModal, closeModal } = useApp();
  const board = data.boards[0];
  const labels = board?.labels ?? [];
  const [name, setName] = useState('');
  const [color, setColor] = useState(
    LABEL_COLORS[labels.length % LABEL_COLORS.length]
  );

  function addLabel() {
    const n = name.trim();
    if (!n) return;
    mutate((d) => {
      const b = d.boards[0];
      if (!b) return;
      b.labels.push({ id: uid(), name: n, color });
      b.updated_at = nowSec();
    });
    setName('');
    setColor(LABEL_COLORS[(labels.length + 1) % LABEL_COLORS.length]);
  }

  function deleteLabel(id: string) {
    mutate((d) => {
      const b = d.boards[0];
      if (b) {
        b.labels = b.labels.filter((l) => l.id !== id);
        b.updated_at = nowSec();
      }
      for (const c of d.cards) {
        const pos = c.label_ids.indexOf(id);
        if (pos >= 0) {
          c.label_ids.splice(pos, 1);
          c.updated_at = nowSec();
        }
      }
    });
  }

  return (
    <ModalShell
      title={tr(lang, 'Manage tags')}
      onClose={closeModal}
      size="md"
      footer={
        <div className="modal-foot-row">
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Close')}
          </button>
          <span className="header-spacer" />
          <button className="btn btn-primary" disabled={!name.trim()} onClick={addLabel}>
            <Plus size={14} /> {tr(lang, 'Add label')}
          </button>
        </div>
      }
    >
      <div className="label-list">
        {labels.map((l) => {
          const count = data.cards.filter(
            (c) => !c.archived && c.label_ids.includes(l.id)
          ).length;
          return (
            <div className="glass-row" key={l.id}>
              <span className="dot lg" style={{ background: hexToColor(l.color) }} />
              <span className="grow">{l.name}</span>
              <span className="muted small">{trf(lang, '{0} cards', [count])}</span>
              <button
                className="icon-btn"
                title={tr(lang, 'Edit label')}
                onClick={() => openModal({ type: 'labelForm', id: l.id })}
              >
                <Pencil size={13} />
              </button>
              <button
                className="icon-btn danger"
                title={tr(lang, 'Delete')}
                onClick={() => deleteLabel(l.id)}
              >
                <Trash2 size={13} />
              </button>
            </div>
          );
        })}
        {labels.length === 0 && (
          <div className="muted small">{tr(lang, 'No labels yet.')}</div>
        )}
      </div>
      <Field label={tr(lang, 'Tag name')}>
        <input
          className="input"
          placeholder={tr(lang, 'e.g. Design, Marketing...')}
          value={name}
          onChange={(e) => setName(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              addLabel();
            }
          }}
        />
      </Field>
      <div className="field">
        <span className="field-label">{tr(lang, 'Color')}</span>
        <ColorSwatches colors={LABEL_COLORS} value={color} onChange={setColor} />
      </div>
    </ModalShell>
  );
}

export function LabelFormModal({ id }: { id: string }) {
  const { data, lang, mutate, openModal, closeModal } = useApp();
  const label = data.boards[0]?.labels.find((l) => l.id === id);
  const [name, setName] = useState(label?.name ?? '');
  const [color, setColor] = useState(label?.color ?? LABEL_COLORS[0]);

  function save() {
    const n = name.trim();
    if (!n) return;
    mutate((d) => {
      const b = d.boards[0];
      if (!b) return;
      const l = b.labels.find((x) => x.id === id);
      if (l) {
        l.name = n;
        l.color = color;
      }
      b.updated_at = nowSec();
    });
    openModal({ type: 'labelManager' });
  }

  return (
    <ModalShell
      title={tr(lang, 'Edit label')}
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
      <Field label={tr(lang, 'Tag name')}>
        <input
          className="input"
          placeholder={tr(lang, 'e.g. Design, Marketing...')}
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
        <ColorSwatches colors={LABEL_COLORS} value={color} onChange={setColor} />
      </div>
    </ModalShell>
  );
}

// ---------------- Project form ----------------

export function ProjectFormModal({ id }: { id?: string }) {
  const { data, lang, mutate, closeModal, currentUid } = useApp();
  const project = id ? data.projects.find((p) => p.id === id) : null;
  const [name, setName] = useState(project?.name ?? '');
  const [desc, setDesc] = useState(project?.description ?? '');
  const [color, setColor] = useState(project?.color ?? PROJECT_COLORS[0]);
  const [tags, setTags] = useState((project?.tags ?? []).join(', '));

  function save() {
    const n = name.trim();
    if (!n) return;
    const tagList = tags
      .split(',')
      .map((t) => t.trim())
      .filter((t) => t.length > 0);
    mutate((d) => {
      const now = nowSec();
      if (id) {
        const p = d.projects.find((x) => x.id === id);
        if (p) {
          p.name = n;
          p.description = desc;
          p.color = color;
          p.tags = tagList;
          p.updated_at = now;
        }
      } else {
        const maxPos = d.projects.reduce((m, p) => Math.max(m, p.position), 0);
        d.projects.push({
          id: uid(),
          owner_id: currentUid(),
          name: n,
          description: desc,
          color,
          is_default: false,
          tags: tagList,
          archived: false,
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
      d.projects = d.projects.filter((p) => p.id !== id || p.is_default);
    });
    closeModal();
  }

  return (
    <ModalShell
      title={tr(lang, id ? 'Edit project' : 'New project')}
      onClose={closeModal}
      size="md"
      footer={
        <div className="modal-foot-row">
          {id && (
            <button className="btn btn-danger btn-sm" onClick={remove}>
              <Trash2 size={13} /> {tr(lang, 'Delete')}
            </button>
          )}
          <span className="header-spacer" />
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Cancel')}
          </button>
          <button className="btn btn-primary" disabled={!name.trim()} onClick={save}>
            {tr(lang, id ? 'Save' : 'New project')}
          </button>
        </div>
      }
    >
      <Field label={tr(lang, 'Project name')}>
        <input
          className="input"
          placeholder={tr(lang, 'Project name...')}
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
      <Field label={tr(lang, 'Description')}>
        <MarkdownEditor
          value={desc}
          onChange={setDesc}
          placeholder={tr(lang, 'Project description...')}
        />
      </Field>
      <Field label={tr(lang, 'Tags')}>
        <input
          className="input"
          placeholder={tr(lang, 'Tags (comma separated, e.g. personal, company)')}
          value={tags}
          onChange={(e) => setTags(e.target.value)}
        />
      </Field>
      <div className="field">
        <span className="field-label">{tr(lang, 'Color')}</span>
        <ColorSwatches colors={PROJECT_COLORS} value={color} onChange={setColor} />
      </div>
    </ModalShell>
  );
}

// ---------------- List form ----------------

export function ListFormModal({ id }: { id: string }) {
  const { data, lang, mutate, closeModal } = useApp();
  const list = data.lists.find((l) => l.id === id);
  const [title, setTitle] = useState(list?.title ?? '');
  const [wip, setWip] = useState(list && list.wip_limit > 0 ? String(list.wip_limit) : '');

  if (!list) {
    return (
      <ModalShell title={tr(lang, 'List not found')} onClose={closeModal} size="sm">
        <div />
      </ModalShell>
    );
  }

  function save() {
    const t = title.trim();
    if (!t) return;
    const wipNum = Math.max(0, parseInt(wip.trim() || '0', 10) || 0);
    mutate((d) => {
      const l = d.lists.find((x) => x.id === id);
      if (l) {
        l.title = t;
        l.wip_limit = wipNum;
        l.updated_at = nowSec();
      }
    });
    closeModal();
  }

  function toggleArchive() {
    mutate((d) => {
      const l = d.lists.find((x) => x.id === id);
      if (l) {
        l.archived = !l.archived;
        l.updated_at = nowSec();
      }
    });
    closeModal();
  }

  function remove() {
    mutate((d) => {
      d.lists = d.lists.filter((l) => l.id !== id);
      d.cards = d.cards.filter((c) => c.list_id !== id);
    });
    closeModal();
  }

  return (
    <ModalShell
      title={tr(lang, 'Edit list')}
      onClose={closeModal}
      size="md"
      footer={
        <div className="modal-foot-row wrap">
          <button className="btn btn-ghost btn-sm" onClick={toggleArchive}>
            {tr(lang, list.archived ? 'Restore' : 'Archive')}
          </button>
          <button className="btn btn-danger btn-sm" onClick={remove}>
            <Trash2 size={13} /> {tr(lang, 'Delete list')}
          </button>
          <span className="header-spacer" />
          <button className="btn btn-ghost" onClick={closeModal}>
            {tr(lang, 'Cancel')}
          </button>
          <button className="btn btn-primary" disabled={!title.trim()} onClick={save}>
            {tr(lang, 'Save changes')}
          </button>
        </div>
      }
    >
      <Field label={tr(lang, 'List name')}>
        <input
          className="input"
          placeholder={tr(lang, 'List name...')}
          value={title}
          autoFocus
          onChange={(e) => setTitle(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              save();
            }
          }}
        />
      </Field>
      <Field label={tr(lang, 'WIP limit (0 = no limit)')}>
        <input
          className="input"
          placeholder="5"
          inputMode="numeric"
          value={wip}
          onChange={(e) => setWip(e.target.value.replace(/[^0-9]/g, ''))}
        />
      </Field>
    </ModalShell>
  );
}

// ---------------- Archived ----------------

export function ArchivedModal() {
  const { data, lang, mutate, closeModal } = useApp();
  const boardId = data.boards[0]?.id ?? '';
  const cards = data.cards
    .filter((c) => c.archived && c.board_id === boardId)
    .sort((a, b) => b.updated_at - a.updated_at);
  const lists = data.lists
    .filter((l) => l.board_id === boardId && l.archived)
    .sort((a, b) => a.position - b.position);
  const isEmpty = cards.length === 0 && lists.length === 0;

  function restoreCard(id: string) {
    mutate((d) => {
      const c = d.cards.find((x) => x.id === id);
      if (c) {
        c.archived = false;
        c.updated_at = nowSec();
      }
    });
  }
  function deleteCard(id: string) {
    mutate((d) => {
      d.cards = d.cards.filter((c) => c.id !== id);
      d.checklists = d.checklists.filter((i) => i.card_id !== id);
      d.comments = d.comments.filter((c) => c.card_id !== id);
    });
  }
  function restoreList(id: string) {
    mutate((d) => {
      const l = d.lists.find((x) => x.id === id);
      if (l) {
        l.archived = false;
        l.updated_at = nowSec();
      }
    });
  }
  function deleteList(id: string) {
    mutate((d) => {
      d.lists = d.lists.filter((l) => l.id !== id);
      d.cards = d.cards.filter((c) => c.list_id !== id);
    });
  }

  return (
    <ModalShell title={tr(lang, 'Archived')} onClose={closeModal} size="md">
      {isEmpty ? (
        <div className="empty-state compact">
          <Archive size={28} />
          <div>{tr(lang, 'No archived items.')}</div>
        </div>
      ) : (
        <div className="archived-list">
          {cards.map((card) => {
            const listName = data.lists.find((l) => l.id === card.list_id)?.title ?? '';
            return (
              <div className="glass-row" key={card.id}>
                <div className="grow">
                  <div className="strong">{card.title}</div>
                  <div className="muted tiny">{listName}</div>
                </div>
                <button
                  className="btn btn-ghost btn-sm accent-text"
                  onClick={() => restoreCard(card.id)}
                >
                  <RotateCcw size={12} /> {tr(lang, 'Restore')}
                </button>
                <button className="icon-btn danger" onClick={() => deleteCard(card.id)}>
                  <Trash2 size={13} />
                </button>
              </div>
            );
          })}
          {lists.length > 0 && (
            <div className="muted small archived-section-label">
              {tr(lang, 'Archived lists')}
            </div>
          )}
          {lists.map((list) => {
            const count = data.cards.filter((c) => c.list_id === list.id).length;
            return (
              <div className="glass-row" key={list.id}>
                <div className="grow">
                  <div className="strong">{list.title}</div>
                  <div className="muted tiny">{trf(lang, '{0} cards', [count])}</div>
                </div>
                <button
                  className="btn btn-ghost btn-sm accent-text"
                  onClick={() => restoreList(list.id)}
                >
                  <RotateCcw size={12} /> {tr(lang, 'Restore')}
                </button>
                <button className="icon-btn danger" onClick={() => deleteList(list.id)}>
                  <Trash2 size={13} />
                </button>
              </div>
            );
          })}
        </div>
      )}
    </ModalShell>
  );
}

// ---------------- Context menus ----------------

export function CardMenuModal({ id }: { id: string }) {
  const { data, lang, openModal, closeModal, mutate } = useApp();
  const card = data.cards.find((c) => c.id === id);
  if (!card) {
    return (
      <ModalShell title={tr(lang, 'Card not found')} onClose={closeModal} size="sm">
        <div />
      </ModalShell>
    );
  }
  return (
    <ModalShell
      header={<div className="modal-title">{truncateTitle(card.title, 36)}</div>}
      onClose={closeModal}
      size="sm"
    >
      <div className="menu-list">
        <button
          className="menu-item"
          onClick={() => openModal({ type: 'cardDetail', id })}
        >
          <Kanban size={15} className="accent-text" /> {tr(lang, 'Open details')}
        </button>
        <button
          className="menu-item"
          onClick={() => openModal({ type: 'moveCard', id })}
        >
          <Kanban size={15} /> {tr(lang, 'Move to list')}
        </button>
        <button
          className="menu-item"
          onClick={() =>
            mutate((d) => {
              const c = d.cards.find((x) => x.id === id);
              if (c) {
                c.is_completed = !c.is_completed;
                c.updated_at = nowSec();
              }
            })
          }
        >
          <Check size={15} />{' '}
          {tr(lang, card.is_completed ? 'Reopen' : 'Mark done')}
        </button>
        <button
          className="menu-item"
          onClick={() => {
            mutate((d) => {
              const c = d.cards.find((x) => x.id === id);
              if (c) {
                c.archived = !c.archived;
                c.updated_at = nowSec();
              }
            });
            closeModal();
          }}
        >
          <Archive size={15} /> {tr(lang, card.archived ? 'Restore' : 'Archive')}
        </button>
        <button
          className="menu-item danger"
          onClick={() => {
            mutate((d) => {
              d.cards = d.cards.filter((c) => c.id !== id);
              d.checklists = d.checklists.filter((i) => i.card_id !== id);
              d.comments = d.comments.filter((c) => c.card_id !== id);
            });
            closeModal();
          }}
        >
          <Trash2 size={15} /> {tr(lang, 'Delete card')}
        </button>
      </div>
    </ModalShell>
  );
}

export function MoveCardModal({ id }: { id: string }) {
  const { data, lang, closeModal, mutate } = useApp();
  const card = data.cards.find((c) => c.id === id);
  if (!card) {
    return (
      <ModalShell title={tr(lang, 'Card not found')} onClose={closeModal} size="sm">
        <div />
      </ModalShell>
    );
  }
  const lists = data.lists
    .filter((l) => l.board_id === card.board_id && !l.archived)
    .sort((a, b) => a.position - b.position);

  function moveTo(listId: string) {
    mutate((d) => {
      const maxPos = d.cards
        .filter((c) => c.list_id === listId)
        .reduce((m, c) => Math.max(m, c.position), 0);
      const c = d.cards.find((x) => x.id === id);
      if (c) {
        c.list_id = listId;
        c.position = maxPos + 1000;
        c.updated_at = nowSec();
      }
    });
    closeModal();
  }

  return (
    <ModalShell title={tr(lang, 'Move card')} subtitle={card.title} onClose={closeModal} size="sm">
      <div className="menu-list">
        {lists.map((list) => {
          const active = list.id === card.list_id;
          const count = data.cards.filter((c) => c.list_id === list.id && !c.archived).length;
          return (
            <button
              key={list.id}
              className="menu-item"
              onClick={() => moveTo(list.id)}
            >
              <Kanban size={15} className={active ? 'accent-text' : ''} />
              <span className="grow">
                <span className="block">{list.title}</span>
                <span className="muted tiny">{trf(lang, '{0} cards', [count])}</span>
              </span>
              {active && <Check size={15} className="accent-text" />}
            </button>
          );
        })}
      </div>
    </ModalShell>
  );
}

export function TrelloImportModal() {
  const { data, lang, closeModal, mutate, currentUid, patchUi } = useApp();
  const [error, setError] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  async function handleFile(file: File) {
    setError(null);
    try {
      const text = await file.text();
      const mainBoardId = data.boards[0]?.id ?? '';
      const defaultProjectId =
        (data.projects.find((p) => p.is_default) || data.projects[0])?.id ?? '';
      // Parse before mutating so errors leave data untouched.
      const parsed = parseTrelloJson(text, currentUid(), defaultProjectId);
      for (const l of parsed.lists) l.board_id = mainBoardId;
      for (const c of parsed.cards) c.board_id = mainBoardId;
      for (const i of parsed.checklists) i.board_id = mainBoardId;
      mutate((d) => {
        d.lists.push(...parsed.lists);
        d.cards.push(...parsed.cards);
        d.checklists.push(...parsed.checklists);
      });
      patchUi({ section: 'kanban', viewMode: 'board' });
      closeModal();
    } catch (e) {
      setError(String((e as Error)?.message || e));
    }
  }

  return (
    <ModalShell title={tr(lang, 'Import from Trello.com')} onClose={closeModal} size="md">
      <div className="muted small">
        {tr(lang, 'Lists and cards will be merged into the current Kanban board.')}
      </div>
      <div className="muted small">
        {tr(
          lang,
          'In Trello, open your board, click Show menu, then Print and export → Export as JSON.'
        )}
      </div>
      {error && <div className="form-error">{error}</div>}
      <button className="btn btn-ghost" onClick={() => inputRef.current?.click()}>
        {tr(lang, 'Choose JSON file...')}
      </button>
      <input
        ref={inputRef}
        type="file"
        accept="application/json,.json"
        hidden
        onChange={(e) => {
          const f = e.target.files?.[0];
          if (f) void handleFile(f);
          e.target.value = '';
        }}
      />
    </ModalShell>
  );
}

export { BOARD_LABELS };
export type { BoardCard, BoardLabel };
