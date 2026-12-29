import { useMemo, useState } from 'react';
import {
  ArrowLeft,
  CheckSquare,
  ListChecks,
  MoreHorizontal,
  Pin,
  Plus,
  StickyNote,
  Trash2,
  X,
} from 'lucide-react';
import { useApp } from '../store';
import { formatRelativeDate, tr, trf } from '../i18n';
import { searchWorkspace } from '../search';
import { hexToColor, nowSec, uid } from '../utils';
import { AttachmentSection } from '../components/ui';
import type { Note } from '../types';

export function NotesView() {
  const { data, lang, ui, patchUi, openModal, mutate, currentUid, deleteAttachment } = useApp();
  const [checklistText, setChecklistText] = useState('');

  const q = ui.noteSearch.trim();
  const results = useMemo(() => (q ? searchWorkspace(data, q) : null), [data, q]);

  const notes = useMemo(() => {
    return data.notes
      .filter((n) => !n.archived && (!results || results.notes.has(n.id)))
      .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.updated_at - a.updated_at);
  }, [data, results]);

  const activeNote = ui.activeNoteId
    ? data.notes.find((n) => n.id === ui.activeNoteId) ?? null
    : null;

  function createNote() {
    const now = nowSec();
    const id = uid();
    mutate((d) => {
      d.notes.unshift({
        id,
        owner_id: currentUid(),
        title: tr(lang, 'New note title'),
        content: '',
        checklist: [],
        attachments: [],
        color: '#1D63D8',
        pinned: false,
        archived: false,
        created_at: now,
        updated_at: now,
      });
    });
    patchUi({ activeNoteId: id });
    setChecklistText('');
  }

  function updateNote(id: string, fn: (n: Note) => void) {
    mutate((d) => {
      const note = d.notes.find((n) => n.id === id);
      if (!note) return;
      fn(note);
      note.updated_at = nowSec();
    });
  }

  function deleteNote(id: string) {
    mutate((d) => {
      d.notes = d.notes.filter((n) => n.id !== id);
    });
    if (ui.activeNoteId === id) patchUi({ activeNoteId: null });
  }

  function addChecklist() {
    const text = checklistText.trim();
    if (!text || !activeNote) return;
    updateNote(activeNote.id, (n) => {
      const maxPos = n.checklist.reduce((m, i) => Math.max(m, i.position), 0);
      n.checklist.push({ id: uid(), text, done: false, position: maxPos + 1000 });
    });
    setChecklistText('');
  }

  const sortedChecklist = activeNote
    ? [...activeNote.checklist].sort((a, b) => a.position - b.position)
    : [];
  const checklistDone = sortedChecklist.filter((i) => i.done).length;

  return (
    <div className={`split-view notes-layout ${activeNote ? 'has-note' : ''}`}>
      <aside className="side-panel notes-sidebar">
        <div className="side-head">
          <div className="side-title">{tr(lang, 'Notes')}</div>
          <button className="btn btn-primary btn-sm" onClick={createNote}>
            <Plus size={13} /> {tr(lang, 'New')}
          </button>
        </div>
        <input
          className="input"
          placeholder={tr(lang, 'Search notes...')}
          value={ui.noteSearch}
          onChange={(e) => patchUi({ noteSearch: e.target.value })}
        />
        <div className="notes-list scroll-area-x">
          {notes.map((note) => {
            const isActive = ui.activeNoteId === note.id;
            const preview = (note.content.split('\n')[0] || '').slice(0, 48);
            return (
              <div
                key={note.id}
                className={`note-item ${isActive ? 'active' : ''}`}
                onClick={() => {
                  patchUi({ activeNoteId: note.id });
                  setChecklistText('');
                }}
                onContextMenu={(e) => {
                  e.preventDefault();
                  openModal({ type: 'noteMenu', id: note.id });
                }}
              >
                <div className="note-item-title">
                  {note.pinned ? (
                    <Pin size={12} color="#FBBF24" fill="#FBBF24" />
                  ) : (
                    <StickyNote size={12} />
                  )}
                  <span className="truncate">
                    {note.title.trim() ? note.title : tr(lang, 'Untitled note')}
                  </span>
                </div>
                <div className="muted tiny truncate">
                  {preview || tr(lang, 'No content')}
                </div>
              </div>
            );
          })}
        </div>
      </aside>

      <section className="main-panel notes-editor-panel">
        {!activeNote ? (
          <div className="empty-state fill">
            <StickyNote size={30} />
            <div>{tr(lang, 'Select a note or create a new one')}</div>
            <button className="btn btn-primary" onClick={createNote}>
              <Plus size={14} /> {tr(lang, 'New note')}
            </button>
          </div>
        ) : (
          <div className="note-editor glass-card">
            <div className="note-top">
              <button
                className="icon-btn mobile-only back-btn"
                onClick={() => patchUi({ activeNoteId: null })}
                aria-label="Back"
              >
                <ArrowLeft size={17} />
              </button>
              <input
                className="input note-title-input"
                placeholder={tr(lang, 'Note title...')}
                value={activeNote.title}
                onChange={(e) => {
                  const v = e.target.value;
                  updateNote(activeNote.id, (n) => {
                    n.title = v;
                  });
                }}
              />
              <button
                className="btn btn-ghost btn-sm"
                onClick={() => updateNote(activeNote.id, (n) => (n.pinned = !n.pinned))}
              >
                <Pin
                  size={14}
                  fill={activeNote.pinned ? '#FBBF24' : 'none'}
                  color={activeNote.pinned ? '#FBBF24' : undefined}
                />
                <span className="hide-sm">{activeNote.pinned ? tr(lang, 'Pinned') : tr(lang, 'Pin')}</span>
              </button>
              <button
                className="icon-btn"
                title="Menu"
                onClick={() => openModal({ type: 'noteMenu', id: activeNote.id })}
              >
                <MoreHorizontal size={16} />
              </button>
              <button
                className="icon-btn danger"
                title={tr(lang, 'Delete note')}
                onClick={() => deleteNote(activeNote.id)}
              >
                <Trash2 size={15} />
              </button>
            </div>
            <div className="note-meta">
              <span className="dot" style={{ background: hexToColor(activeNote.color) }} />
              <span className="muted small">
                {trf(lang, 'Updated: {0}', [formatRelativeDate(lang, activeNote.updated_at)])}
              </span>
            </div>
            <textarea
              className="textarea note-content"
              placeholder={tr(lang, 'Write your note here...')}
              value={activeNote.content}
              onChange={(e) => {
                const v = e.target.value;
                updateNote(activeNote.id, (n) => {
                  n.content = v;
                });
              }}
            />

            <div className="note-checklist">
              <div className="note-section-head">
                <ListChecks size={14} />
                <span>{tr(lang, 'Checklist')}</span>
                <span className="header-spacer" />
                <span className="muted tiny">
                  {checklistDone}/{activeNote.checklist.length}
                </span>
              </div>
              {sortedChecklist.length === 0 ? (
                <div className="muted small">{tr(lang, 'No checklist items yet.')}</div>
              ) : (
                <div className="checklist-rows">
                  {sortedChecklist.map((item) => (
                    <div className="checklist-row" key={item.id}>
                      <button
                        className="checklist-toggle"
                        onClick={() =>
                          updateNote(activeNote.id, (n) => {
                            const it = n.checklist.find((x) => x.id === item.id);
                            if (it) {
                              it.done = !it.done;
                              n.updated_at = nowSec();
                            }
                          })
                        }
                      >
                        {item.done ? (
                          <CheckSquare size={14} className="success" />
                        ) : (
                          <X size={14} className="muted" />
                        )}
                        <span className={item.done ? 'done-text' : ''}>{item.text}</span>
                      </button>
                      <button
                        className="icon-btn"
                        onClick={() =>
                          updateNote(activeNote.id, (n) => {
                            n.checklist = n.checklist.filter((x) => x.id !== item.id);
                            n.updated_at = nowSec();
                          })
                        }
                      >
                        <Trash2 size={13} />
                      </button>
                    </div>
                  ))}
                </div>
              )}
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
              attachments={activeNote.attachments}
              ownerId={currentUid()}
              onChange={(list) =>
                updateNote(activeNote.id, (n) => {
                  n.attachments = list;
                })
              }
              onOpen={(index) =>
                openModal({
                  type: 'lightbox',
                  target: { kind: 'note', id: activeNote.id },
                  attachments: activeNote.attachments,
                  index,
                })
              }
            />
          </div>
        )}
        <div className="sr-only">{deleteAttachment ? '' : ''}</div>
      </section>
    </div>
  );
}
