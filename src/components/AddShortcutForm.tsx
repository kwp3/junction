import React, { useState, useEffect } from 'react';
import { Shortcut, OsTag, Action } from '../types';
import { detectOsTag } from '../lib/pathUtils';

interface Props {
  initial?: Shortcut;
  onSubmit: (data: Omit<Shortcut, 'id'>) => void;
  onCancel: () => void;
}

export function AddShortcutForm({ initial, onSubmit, onCancel }: Props) {
  const [name, setName] = useState(initial?.name ?? '');
  const [path, setPath] = useState(initial?.path ?? '');
  const [action, setAction] = useState<Action>(initial?.action ?? 'explorer');
  const [osTag, setOsTag] = useState<OsTag>(initial?.osTag ?? 'windows');
  const [osTagManual, setOsTagManual] = useState(false);

  useEffect(() => {
    if (!osTagManual && path) {
      setOsTag(detectOsTag(path));
    }
  }, [path, osTagManual]);

  function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!name.trim() || !path.trim()) return;
    onSubmit({ name: name.trim(), path: path.trim(), action, osTag });
  }

  return (
    <div className="form-overlay">
      <form className="add-form" onSubmit={handleSubmit}>
        <h2>{initial ? 'Edit Shortcut' : 'Add Shortcut'}</h2>
        <label>
          Name
          <input
            placeholder="Name"
            value={name}
            onChange={e => setName(e.target.value)}
            required
            autoFocus
          />
        </label>
        <label>
          Path
          <input
            placeholder="Path (e.g. ~/dev or C:\\Users\\ken)"
            value={path}
            onChange={e => setPath(e.target.value)}
            required
          />
        </label>
        <label>
          Action
          <select value={action} onChange={e => setAction(e.target.value as Action)}>
            <option value="explorer">Open in Explorer</option>
            <option value="terminal">Open in WSL2 Terminal</option>
            <option value="vscode">Open in VS Code</option>
            <option value="clipboard">Copy Path to Clipboard</option>
          </select>
        </label>
        <div className="add-form__os-tag">
          <span>OS: <strong>{osTag}</strong></span>
          <button
            type="button"
            className="add-form__os-override"
            onClick={() => {
              setOsTagManual(true);
              setOsTag(t => t === 'windows' ? 'wsl2' : 'windows');
            }}
          >
            Override
          </button>
        </div>
        <div className="add-form__buttons">
          <button type="submit">Save</button>
          <button type="button" onClick={onCancel}>Cancel</button>
        </div>
      </form>
    </div>
  );
}
