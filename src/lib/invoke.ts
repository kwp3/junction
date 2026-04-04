import { invoke } from '@tauri-apps/api/core';
import { Shortcut } from '../types';

export async function getUsername(): Promise<string> {
  return invoke<string>('get_username');
}

export async function loadConfig(): Promise<string> {
  return invoke<string>('load_config');
}

export async function saveConfig(json: string): Promise<void> {
  return invoke<void>('save_config', { json });
}

export async function getDefaults(): Promise<Shortcut[]> {
  return invoke<Shortcut[]>('get_defaults');
}

export async function openInExplorer(path: string): Promise<void> {
  return invoke<void>('open_in_explorer', { path });
}

export async function openInTerminal(path: string): Promise<void> {
  return invoke<void>('open_in_terminal', { path });
}

export async function openInVscode(path: string): Promise<void> {
  return invoke<void>('open_in_vscode', { path });
}
