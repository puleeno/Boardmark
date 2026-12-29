import { useEffect } from 'react';
import { AppProvider, useApp } from './store';
import { BottomNav, Header, StatusBar } from './components/Shell';
import {
  Lightbox,
  LoadingScreen,
  LoginScreen,
  ProfileGate,
  Toast,
} from './components/ui';
import { Modals } from './components/Modals';
import { KanbanView } from './views/KanbanView';
import { CalendarView } from './views/CalendarView';
import { BookmarksView } from './views/BookmarksView';
import { NotesView } from './views/NotesView';
import { ProjectsView } from './views/ProjectsView';
import { ContactsView } from './views/ContactsView';
import { AccountsView } from './views/AccountsView';
import type { Section } from './types';

const SECTIONS: Section[] = ['kanban', 'bookmarks', 'notes', 'projects', 'contacts', 'accounts'];

function Workspace() {
  const { data, ui, patchUi, openModal, closeModal } = useApp();

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (ui.modal?.type === 'lightbox') return; // Lightbox handles its own keys.
      const mod = e.metaKey || e.ctrlKey;
      if (mod && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        if (ui.modal?.type === 'commandPalette') closeModal();
        else openModal({ type: 'commandPalette' });
        return;
      }
      if (mod && /^[1-6]$/.test(e.key)) {
        e.preventDefault();
        patchUi({ section: SECTIONS[Number(e.key) - 1] });
        return;
      }
      if (e.key === 'Escape' && ui.modal) {
        closeModal();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [ui.modal, openModal, closeModal, patchUi]);

  let main: React.ReactNode;
  switch (ui.section) {
    case 'kanban':
      main = ui.viewMode === 'calendar' ? <CalendarView /> : <KanbanView />;
      break;
    case 'bookmarks':
      main = <BookmarksView />;
      break;
    case 'notes':
      main = <NotesView />;
      break;
    case 'projects':
      main = <ProjectsView />;
      break;
    case 'contacts':
      main = <ContactsView />;
      break;
    case 'accounts':
      main = <AccountsView />;
      break;
  }

  return (
    <div className="app-shell">
      <Header />
      <main className="app-main" key={ui.section}>
        {main}
      </main>
      <StatusBar />
      <BottomNav />
      {ui.modal && ui.modal.type !== 'lightbox' && <Modals />}
      <Lightbox />
      <Toast />
      {data.user === null && null}
    </div>
  );
}

function Root() {
  const { authState, data } = useApp();
  if (authState === 'loading') return <LoadingScreen />;
  if (authState === 'login') return <LoginScreen />;
  if (!data) return <LoadingScreen />;
  if (!data.user) return <ProfileGate />;
  return <Workspace />;
}

export default function App() {
  return (
    <AppProvider>
      <Root />
    </AppProvider>
  );
}
