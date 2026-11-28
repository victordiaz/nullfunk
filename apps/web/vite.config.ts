import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '../..');
const packagesDir = path.resolve(repoRoot, 'packages');

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      '@nullfunk/wasm': path.resolve(packagesDir, 'wasm-pkg/nullfunk_wasm.js'),
    },
  },
  server: {
    fs: {
      allow: [__dirname, packagesDir, repoRoot],
    },
    proxy: {
      '/api/llm': {
        target: 'http://127.0.0.1:8080',
        changeOrigin: true,
        rewrite: (p) => p.replace(/^\/api\/llm/, ''),
      },
    },
  },
});
