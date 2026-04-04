// React import not needed with modern JSX transform

interface Props {
  editMode: boolean;
  onToggleEditMode: () => void;
  onAddClick: () => void;
}

export function TopBar({ editMode, onToggleEditMode, onAddClick }: Props) {
  return (
    <div className="top-bar">
      <span className="top-bar__title">Junction</span>
      <div className="top-bar__actions">
        <button
          className={`top-bar__edit-btn ${editMode ? 'top-bar__edit-btn--active' : ''}`}
          onClick={onToggleEditMode}
        >
          {editMode ? 'Done' : 'Edit'}
        </button>
        <button className="top-bar__add-btn" onClick={onAddClick}>
          + Add Shortcut
        </button>
      </div>
    </div>
  );
}
