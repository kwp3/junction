import { OsTag } from '../types';

export function detectOsTag(path: string): OsTag {
  const trimmed = path.trim();
  if (/^[A-Za-z]:[\\\//]/.test(trimmed)) return 'windows';
  return 'wsl2';
}

export function truncatePath(path: string, maxLength = 32): string {
  if (path.length <= maxLength) return path;
  return '...' + path.slice(path.length - (maxLength - 3));
}
