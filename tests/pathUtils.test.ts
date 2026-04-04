import { describe, it, expect } from 'vitest';
import { detectOsTag, truncatePath } from '../src/lib/pathUtils';

describe('detectOsTag', () => {
  it('detects Windows paths with drive letter and backslash', () => {
    expect(detectOsTag('C:\\Users\\ken')).toBe('windows');
    expect(detectOsTag('D:\\Projects')).toBe('windows');
  });

  it('detects Windows paths with drive letter and forward slash', () => {
    expect(detectOsTag('C:/Users/ken')).toBe('windows');
  });

  it('detects WSL2 paths starting with tilde', () => {
    expect(detectOsTag('~')).toBe('wsl2');
    expect(detectOsTag('~/dev')).toBe('wsl2');
  });

  it('detects WSL2 paths starting with forward slash', () => {
    expect(detectOsTag('/')).toBe('wsl2');
    expect(detectOsTag('/mnt/c/Users/ken')).toBe('wsl2');
  });

  it('handles paths with leading whitespace', () => {
    expect(detectOsTag('  C:\\Users\\ken')).toBe('windows');
    expect(detectOsTag('  ~/dev')).toBe('wsl2');
  });

  it('returns wsl2 for empty string', () => {
    expect(detectOsTag('')).toBe('wsl2');
  });
});

describe('truncatePath', () => {
  it('returns path unchanged when shorter than maxLength', () => {
    expect(truncatePath('~/dev', 32)).toBe('~/dev');
  });

  it('truncates long paths with leading ellipsis', () => {
    const long = '/home/user/very/long/path/to/somewhere/deep/in/filesystem';
    const result = truncatePath(long, 20);
    expect(result.length).toBeLessThanOrEqual(20);
    expect(result.startsWith('...')).toBe(true);
  });

  it('uses default maxLength of 32', () => {
    const long = 'C:\\Users\\ken\\AppData\\Roaming\\Junction\\config.json';
    const result = truncatePath(long);
    expect(result.length).toBeLessThanOrEqual(32);
  });

  it('returns path unchanged when length exactly equals maxLength', () => {
    const path = 'C:\\Users\\ken\\Desktop';
    expect(truncatePath(path, path.length)).toBe(path);
  });

  it('truncated result starts with ... and ends with path suffix', () => {
    const result = truncatePath('/home/user/projects/my-app', 20);
    expect(result).toBe('...' + '/home/user/projects/my-app'.slice(-17));
  });
});
