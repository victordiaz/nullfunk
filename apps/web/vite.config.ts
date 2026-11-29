import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig, type Plugin } from 'vite';
import react from '@vitejs/plugin-react';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '../..');
const packagesDir = path.resolve(repoRoot, 'packages');
const distilDir = path.resolve(repoRoot, 'distil');
const distilModelsDir = path.resolve(distilDir, 'models');
const wllamaWasmPath = path.resolve(
  __dirname,
  'node_modules/@wllama/wllama/esm/wasm/wllama.wasm'
);
const ortDistDir = path.resolve(__dirname, 'node_modules/onnxruntime-web/dist');

function mimeForModelFile(filePath: string): string {
  if (filePath.endsWith('.json')) return 'application/json';
  if (filePath.endsWith('.txt') || filePath.endsWith('.jinja')) return 'text/plain; charset=utf-8';
  if (filePath.endsWith('.mjs') || filePath.endsWith('.js')) return 'application/javascript; charset=utf-8';
  if (filePath.endsWith('.wasm')) return 'application/wasm';
  return 'application/octet-stream';
}

function pipeStreamWithCleanup(
  stream: fs.ReadStream,
  res: {
    statusCode: number;
    writableEnded?: boolean;
    headersSent?: boolean;
    end(chunk?: unknown): void;
    on?(event: string, listener: () => void): void;
  }
) {
  res.on?.('close', () => {
    if (!stream.destroyed) {
      stream.destroy();
    }
  });
  stream.on('error', () => {
    if (!res.writableEnded) {
      if (!res.headersSent) {
        res.statusCode = 500;
      }
      res.end('Error reading asset');
    }
    if (!stream.destroyed) {
      stream.destroy();
    }
  });
  stream.pipe(res as unknown as NodeJS.WritableStream);
}

function serveFileWithRange(
  req: { method?: string; headers: Record<string, string | string[] | undefined> },
  res: {
    statusCode: number;
    writableEnded?: boolean;
    headersSent?: boolean;
    setHeader(name: string, value: string | number): void;
    end(chunk?: unknown): void;
    on?(event: string, listener: () => void): void;
  },
  filePath: string,
  contentType: string
) {
  let stat: fs.Stats;
  try {
    stat = fs.statSync(filePath);
  } catch {
    res.statusCode = 404;
    res.end('Not found');
    return;
  }
  if (!stat.isFile()) {
    res.statusCode = 404;
    res.end('Not found');
    return;
  }
  const total = stat.size;
  res.setHeader('Accept-Ranges', 'bytes');
  res.setHeader('Content-Type', contentType);
  res.setHeader('Cache-Control', 'public, max-age=3600');

  if (req.method === 'HEAD') {
    res.statusCode = 200;
    res.setHeader('Content-Length', total);
    res.end();
    return;
  }

  const rangeHeader = typeof req.headers.range === 'string' ? req.headers.range : undefined;
  if (rangeHeader) {
    const match = /^bytes=(\d*)-(\d*)$/.exec(rangeHeader.trim());
    if (!match) {
      res.statusCode = 416;
      res.setHeader('Content-Range', `bytes */${total}`);
      res.end();
      return;
    }
    const start = match[1] ? parseInt(match[1], 10) : 0;
    const end = match[2] ? Math.min(total - 1, parseInt(match[2], 10)) : total - 1;
    if (Number.isNaN(start) || Number.isNaN(end) || start > end || start >= total) {
      res.statusCode = 416;
      res.setHeader('Content-Range', `bytes */${total}`);
      res.end();
      return;
    }
    res.statusCode = 206;
    res.setHeader('Content-Range', `bytes ${start}-${end}/${total}`);
    res.setHeader('Content-Length', end - start + 1);
    pipeStreamWithCleanup(fs.createReadStream(filePath, { start, end }), res);
    return;
  }

  res.statusCode = 200;
  res.setHeader('Content-Length', total);
  pipeStreamWithCleanup(fs.createReadStream(filePath), res);
}

interface StaticAssetEntry {
  filePath: string;
  mime: string;
}

function collectAllowedAssets(): Map<string, StaticAssetEntry> {
  const assets = new Map<string, StaticAssetEntry>();

  if (fs.existsSync(wllamaWasmPath)) {
    assets.set('/wllama/wllama.wasm', {
      filePath: wllamaWasmPath,
      mime: 'application/wasm',
    });
  }

  const walkIntoMap = (rootDir: string, urlPrefix: string) => {
    if (!fs.existsSync(rootDir)) return;
    const stack: Array<{ dir: string; rel: string }> = [{ dir: rootDir, rel: '' }];
    while (stack.length > 0) {
      const current = stack.pop()!;
      for (const entry of fs.readdirSync(current.dir, { withFileTypes: true })) {
        if (entry.isSymbolicLink()) continue;
        const fullPath = path.join(current.dir, entry.name);
        const relPath = current.rel ? `${current.rel}/${entry.name}` : entry.name;
        if (entry.isDirectory()) {
          stack.push({ dir: fullPath, rel: relPath });
        } else if (entry.isFile()) {
          assets.set(`${urlPrefix}${relPath}`, {
            filePath: fullPath,
            mime: mimeForModelFile(fullPath),
          });
        }
      }
    }
  };

  walkIntoMap(ortDistDir, '/ort/');
  walkIntoMap(path.join(distilModelsDir, 'onnx-qwen3-0.6b-v2'), '/models/onnx-qwen3-0.6b-v2/');
  walkIntoMap(path.join(distilModelsDir, 'onnx-qwen3-0.6b-v3'), '/models/onnx-qwen3-0.6b-v3/');

  if (fs.existsSync(distilDir)) {
    for (const entry of fs.readdirSync(distilDir, { withFileTypes: true })) {
      if (entry.isFile() && !entry.isSymbolicLink() && entry.name.endsWith('.gguf')) {
        assets.set(`/models/${entry.name}`, {
          filePath: path.join(distilDir, entry.name),
          mime: 'application/octet-stream',
        });
      }
    }
  }

  return assets;
}

function attachBrowserWasmAssetsMiddleware(middlewares: {
  use: (
    fn: (
      req: { url?: string; method?: string; headers: Record<string, string | string[] | undefined> },
      res: {
        statusCode: number;
        writableEnded?: boolean;
        headersSent?: boolean;
        setHeader(name: string, value: string | number): void;
        end(chunk?: unknown): void;
        on?(event: string, listener: () => void): void;
      },
      next: () => void
    ) => void
  ) => void;
}) {
  const allowedAssets = collectAllowedAssets();

  middlewares.use((req, res, next) => {
    const rawUrl = req.url?.split('?')[0] ?? '';
    const entry = allowedAssets.get(rawUrl);
    if (entry) {
      serveFileWithRange(req, res, entry.filePath, entry.mime);
      return;
    }
    // Unknown model-runtime paths stop here; other /models/ files (the presenters'
    // .glb holograms in public/models/) fall through to Vite's static server.
    if (
      rawUrl === '/wllama/wllama.wasm' ||
      rawUrl.startsWith('/ort/') ||
      rawUrl.startsWith('/models/onnx-') ||
      (rawUrl.startsWith('/models/') && rawUrl.endsWith('.gguf'))
    ) {
      res.statusCode = 404;
      res.end('Asset not found');
      return;
    }
    next();
  });
}

function browserWasmAssetsPlugin(): Plugin {
  return {
    name: 'nullfunk-browser-wasm-assets',
    configureServer(server) {
      attachBrowserWasmAssetsMiddleware(server.middlewares);
    },
    configurePreviewServer(server) {
      attachBrowserWasmAssetsMiddleware(server.middlewares);
    },
  };
}

const crossOriginHeaders = {
  'Cross-Origin-Opener-Policy': 'same-origin',
  'Cross-Origin-Embedder-Policy': 'credentialless',
};

const llmProxy = {
  '/api/llm': {
    target: 'http://127.0.0.1:8080',
    changeOrigin: true,
    rewrite: (p: string) => p.replace(/^\/api\/llm/, ''),
  },
};

export default defineConfig({
  plugins: [react(), browserWasmAssetsPlugin()],
  resolve: {
    alias: {
      '@nullfunk/wasm': path.resolve(packagesDir, 'wasm-pkg/nullfunk_wasm.js'),
    },
  },
  server: {
    allowedHosts: ['.trycloudflare.com'],
    headers: crossOriginHeaders,
    fs: {
      allow: [__dirname, packagesDir, repoRoot],
    },
    proxy: llmProxy,
  },
  preview: {
    allowedHosts: ['.trycloudflare.com'],
    headers: crossOriginHeaders,
    proxy: llmProxy,
  },
});
