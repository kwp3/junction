import { useState, useEffect, useCallback } from 'react';
import { Shortcut } from '../types';
import { loadConfig, saveConfig, getDefaults } from '../lib/invoke';

export interface UseShortcutsReturn {
  shortcuts: Shortcut[];
  configError: boolean;
  addShortcut: (data: Omit<Shortcut, 'id'>) => void;
  updateShortcut: (id: string, data: Omit<Shortcut, 'id'>) => void;
  deleteShortcut: (id: string) => void;
}

export function useShortcuts(): UseShortcutsReturn {
  const [shortcuts, setShortcuts] = useState<Shortcut[]>([]);
  const [configError, setConfigError] = useState(false);

  useEffect(() => {
    async function init() {
      try {
        const json = await loadConfig();
        if (json) {
          const config = JSON.parse(json);
          setShortcuts(config.shortcuts ?? []);
        } else {
          setShortcuts(await getDefaults());
        }
      } catch {
        setConfigError(true);
        try {
          setShortcuts(await getDefaults());
        } catch {
          setShortcuts([]);
        }
      }
    }
    init();
  }, []);

  const persist = useCallback(async (next: Shortcut[]) => {
    try {
      await saveConfig(JSON.stringify({ shortcuts: next }));
    } catch {
      // Persist failures are silent — config is still in memory
    }
  }, []);

  const addShortcut = useCallback((data: Omit<Shortcut, 'id'>) => {
    const newShortcut: Shortcut = { ...data, id: crypto.randomUUID() };
    setShortcuts(prev => {
      const next = [...prev, newShortcut];
      persist(next);
      return next;
    });
  }, [persist]);

  const updateShortcut = useCallback((id: string, data: Omit<Shortcut, 'id'>) => {
    setShortcuts(prev => {
      const next = prev.map(s => s.id === id ? { ...data, id } : s);
      persist(next);
      return next;
    });
  }, [persist]);

  const deleteShortcut = useCallback((id: string) => {
    setShortcuts(prev => {
      const next = prev.filter(s => s.id !== id);
      persist(next);
      return next;
    });
  }, [persist]);

  return { shortcuts, configError, addShortcut, updateShortcut, deleteShortcut };
}
