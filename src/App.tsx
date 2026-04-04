import React, { useState } from 'react';
import { Shortcut } from './types';
import { useShortcuts } from './hooks/useShortcuts';
import { ToastProvider } from './components/Toast';
import { TopBar } from './components/TopBar';
import { CardGrid } from './components/CardGrid';
import { AddShortcutForm } from './components/AddShortcutForm';

function AppInner() {
  const { shortcuts, configError, addShortcut, updateShortcut, deleteShortcut } = useShortcuts();
  const [editMode, setEditMode] = useState(false);
  const [formOpen, setFormOpen] = useState(false);
  const [editingShortcut, setEditingShortcut] = useState<Shortcut | undefined>();

  function openAdd() {
    setEditingShortcut(undefined);
    setFormOpen(true);
  }

  function openEdit(shortcut: Shortcut) {
    setEditingShortcut(shortcut);
    setFormOpen(true);
  }

  function handleFormSubmit(data: Omit<Shortcut, 'id'>) {
    if (editingShortcut) {
      updateShortcut(editingShortcut.id, data);
    } else {
      addShortcut(data);
    }
    setFormOpen(false);
  }

  return (
    <div className="app">
      {configError && (
        <div className="config-error-banner">
          Could not load your shortcuts — defaults restored.
        </div>
      )}
      <TopBar
        editMode={editMode}
        onToggleEditMode={() => setEditMode(m => !m)}
        onAddClick={openAdd}
      />
      <main className="app__content">
        <CardGrid
          shortcuts={shortcuts}
          editMode={editMode}
          onEdit={openEdit}
          onDelete={deleteShortcut}
        />
      </main>
      {formOpen && (
        <AddShortcutForm
          initial={editingShortcut}
          onSubmit={handleFormSubmit}
          onCancel={() => setFormOpen(false)}
        />
      )}
    </div>
  );
}

export default function App() {
  return (
    <ToastProvider>
      <AppInner />
    </ToastProvider>
  );
}
