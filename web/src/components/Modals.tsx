import { useApp } from '../store';
import {
  ArchivedModal,
  BoardSettingsModal,
  CardDetailModal,
  CardMenuModal,
  LabelFormModal,
  LabelManagerModal,
  ListFormModal,
  MoveCardModal,
  ProjectFormModal,
  TrelloImportModal,
} from './modals/KanbanModals';
import {
  AccountFormModal,
  AccountSettingsModal,
  AccountTypeFormModal,
  AccountTypesModal,
  BookmarkFormModal,
  BookmarkMenuModal,
  CollectionFormModal,
  CommandPaletteModal,
  ContactFormModal,
  NoteMenuModal,
} from './modals/OtherModals';

export function Modals() {
  const { ui } = useApp();
  const modal = ui.modal;
  if (!modal) return null;
  switch (modal.type) {
    case 'cardDetail':
      return <CardDetailModal key={modal.id} cardId={modal.id} />;
    case 'boardSettings':
      return <BoardSettingsModal />;
    case 'labelManager':
      return <LabelManagerModal />;
    case 'labelForm':
      return <LabelFormModal key={modal.id} id={modal.id} />;
    case 'projectForm':
      return <ProjectFormModal key={modal.id ?? 'new'} id={modal.id} />;
    case 'listForm':
      return <ListFormModal key={modal.id} id={modal.id} />;
    case 'archived':
      return <ArchivedModal />;
    case 'cardMenu':
      return <CardMenuModal key={modal.id} id={modal.id} />;
    case 'moveCard':
      return <MoveCardModal key={modal.id} id={modal.id} />;
    case 'bookmarkForm':
      return <BookmarkFormModal key={modal.id ?? 'new'} id={modal.id} />;
    case 'collectionForm':
      return <CollectionFormModal key={modal.id ?? 'new'} id={modal.id} />;
    case 'bookmarkMenu':
      return <BookmarkMenuModal key={modal.id} id={modal.id} />;
    case 'noteMenu':
      return <NoteMenuModal key={modal.id} id={modal.id} />;
    case 'commandPalette':
      return <CommandPaletteModal />;
    case 'trelloImport':
      return <TrelloImportModal />;
    case 'contactForm':
      return <ContactFormModal key={modal.id ?? 'new'} id={modal.id} />;
    case 'accountForm':
      return <AccountFormModal key={modal.id ?? 'new'} id={modal.id} />;
    case 'accountTypes':
      return <AccountTypesModal />;
    case 'accountSettings':
      return <AccountSettingsModal />;
    case 'accountTypeForm':
      return <AccountTypeFormModal key={modal.id ?? 'new'} id={modal.id} />;
    case 'lightbox':
      return null;
    default:
      return null;
  }
}

