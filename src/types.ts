// src/types.ts

export type OsTag = 'windows' | 'wsl2';

export type Action = 'explorer' | 'terminal' | 'vscode' | 'clipboard';

export interface Shortcut {
  id: string;
  name: string;
  path: string;
  action: Action;
  osTag: OsTag;
}

export interface Config {
  shortcuts: Shortcut[];
}
