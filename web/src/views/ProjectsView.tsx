import { FolderOpen, Kanban, Plus, Trash2 } from 'lucide-react';
import { useApp } from '../store';
import { tr, trf } from '../i18n';
import { hexToColor, nowSec } from '../utils';

export function ProjectsView() {
  const { data, lang, openModal, mutate } = useApp();
  const projects = data.projects.filter((p) => !p.archived);

  function deleteProject(id: string) {
    mutate((d) => {
      d.projects = d.projects.filter((p) => p.id !== id || p.is_default);
    });
  }

  return (
    <div className="page">
      <div className="page-inner">
        <div className="page-head">
          <div>
            <div className="page-title">{tr(lang, 'Projects')}</div>
            <div className="muted small">
              {tr(lang, 'Attach projects to cards to organize work')}
            </div>
          </div>
          <div className="header-spacer" />
          <div className="page-actions">
            <button
              className="btn btn-ghost btn-sm"
              onClick={() => openModal({ type: 'trelloImport' })}
            >
              <Kanban size={17} /> {tr(lang, 'Import Trello')}
            </button>
            <button
              className="btn btn-primary btn-sm"
              onClick={() => openModal({ type: 'projectForm' })}
            >
              <Plus size={17} /> {tr(lang, 'New project')}
            </button>
          </div>
        </div>

        {projects.length === 0 ? (
          <div className="empty-state">
            <FolderOpen size={28} />
            <div>{tr(lang, 'No projects yet.')}</div>
            <div className="muted small">
              {tr(lang, 'Create a project to attach to your Kanban cards.')}
            </div>
            <button
              className="btn btn-primary"
              onClick={() => openModal({ type: 'projectForm' })}
            >
              <Plus size={17} /> {tr(lang, 'Create first project')}
            </button>
          </div>
        ) : (
          <div className="card-grid">
            {projects.map((proj) => {
              const cardCount = data.cards.filter(
                (c) => c.project_id === proj.id && !c.archived
              ).length;
              return (
                <article className="glass-card project-card" key={proj.id}>
                  <div className="project-head">
                    <span
                      className="color-square"
                      style={{ background: hexToColor(proj.color) }}
                    />
                    <h3 className="card-heading">{proj.name}</h3>
                    <span className="pill count-pill">
                      {trf(lang, '{0} cards', [cardCount])}
                    </span>
                  </div>
                  {proj.description && <p className="card-desc">{proj.description}</p>}
                  {proj.tags.length > 0 && (
                    <div className="tag-row">
                      {proj.tags.map((t) => (
                        <span className="tag-pill" key={t}>
                          {t}
                        </span>
                      ))}
                    </div>
                  )}
                  <div className="card-actions">
                    <button
                      className="btn btn-ghost btn-sm"
                      onClick={() => openModal({ type: 'projectForm', id: proj.id })}
                    >
                      {tr(lang, 'Edit')}
                    </button>
                    {!proj.is_default && (
                      <button
                        className="icon-btn danger"
                        title={tr(lang, 'Delete')}
                        onClick={() => deleteProject(proj.id)}
                      >
                        <Trash2 size={17} />
                      </button>
                    )}
                  </div>
                </article>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}
