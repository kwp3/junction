// React import not needed with modern JSX transform
import { Shortcut, Action } from '../types';
import { truncatePath } from '../lib/pathUtils';
import { openInExplorer, openInTerminal, openInVscode } from '../lib/invoke';
import { useToast } from './Toast';

interface Props {
  shortcut: Shortcut;
  editMode: boolean;
  onEdit: () => void;
  onDelete: () => void;
}

const ACTION_LABELS: Record<Action, string> = {
  explorer: 'Opens in Explorer',
  terminal: 'Opens in WSL2 Terminal',
  vscode: 'Opens in VS Code',
  clipboard: 'Copy Path',
};

export function ShortcutCard({ shortcut, editMode, onEdit, onDelete }: Props) {
  const { showToast } = useToast();

  async function handleClick() {
    if (editMode) {
      onEdit();
      return;
    }
    try {
      switch (shortcut.action) {
        case 'explorer':
          await openInExplorer(shortcut.path);
          break;
        case 'terminal':
          await openInTerminal(shortcut.path);
          break;
        case 'vscode':
          await openInVscode(shortcut.path);
          break;
        case 'clipboard':
          await navigator.clipboard.writeText(shortcut.path);
          showToast('Path copied to clipboard');
          break;
      }
    } catch (err: unknown) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  }

  return (
    <div
      className={`shortcut-card shortcut-card--${shortcut.osTag}`}
      onClick={handleClick}
      role="button"
      tabIndex={0}
      onKeyDown={e => e.key === 'Enter' && handleClick()}
    >
      {editMode && (
        <button
          className="shortcut-card__delete"
          onClick={e => { e.stopPropagation(); onDelete(); }}
          aria-label="Delete shortcut"
        >
          ×
        </button>
      )}
      <div className="shortcut-card__icon">📁</div>
      <div className="shortcut-card__name">{shortcut.name}</div>
      <div className="shortcut-card__path" title={shortcut.path}>
        {truncatePath(shortcut.path)}
      </div>
      <div className="shortcut-card__action">{ACTION_LABELS[shortcut.action]}</div>
    </div>
  );
}
