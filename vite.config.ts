/// <reference types="vitest" />
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  // Standard Tauri dev settings: `tauri dev` waits for devUrl
  // (http://localhost:1420 in src-tauri/tauri.conf.json), so Vite must serve
  // exactly there, and must not watch src-tauri/ (Cargo's target/ files are
  // locked during builds and crash the watcher with EBUSY on Windows).
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: ['./src/test-setup.ts'],
  },
});
