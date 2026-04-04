// React import not needed with modern JSX transform
import { Shortcut } from '../types';
import { ShortcutCard } from './ShortcutCard';

interface Props {
  shortcuts: Shortcut[];
  editMode: boolean;
  onEdit: (shortcut: Shortcut) => void;
  onDelete: (id: string) => void;
}

export function CardGrid({ shortcuts, editMode, onEdit, onDelete }: Props) {
  if (shortcuts.length === 0) {
    return (
      <div className="card-grid__empty">
        No shortcuts yet. Click "+ Add Shortcut" to get started.
      </div>
    );
  }

  return (
    <div className="card-grid">
      {shortcuts.map(shortcut => (
        <ShortcutCard
          key={shortcut.id}
          shortcut={shortcut}
          editMode={editMode}
          onEdit={() => onEdit(shortcut)}
          onDelete={() => onDelete(shortcut.id)}
        />
      ))}
    </div>
  );
}
