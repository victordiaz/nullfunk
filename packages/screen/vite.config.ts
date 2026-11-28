import { resolve } from 'node:path';
import { defineConfig, type Plugin } from 'vite';

/** Rename faceplate.html -> index.html in the emitted bundle so Android WebView can load index.html directly. */
function renameFaceplateToIndex(): Plugin {
  return {
    name: 'rename-faceplate-to-index',
    enforce: 'post',
    generateBundle(_options, bundle) {
      const html = bundle['faceplate.html'];
      if (html) {
        html.fileName = 'index.html';
        bundle['index.html'] = html;
        delete bundle['faceplate.html'];
      }
    },
  };
}

export default defineConfig({
  base: './',
  plugins: [renameFaceplateToIndex()],
  build: {
    outDir: 'dist-faceplate',
    emptyOutDir: true,
    rollupOptions: {
      input: resolve(__dirname, 'faceplate.html'),
    },
  },
});
