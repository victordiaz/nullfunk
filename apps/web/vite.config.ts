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
  middlewares.use((req, res, next) => {
    const rawUrl = req.url?.split('?')[0] ?? '';
    if (rawUrl === '/wllama/wllama.wasm') {
      serveFileWithRange(req, res, wllamaWasmPath, 'application/wasm');
      return;
    }
    if (rawUrl.startsWith('/ort/')) {
      const rel = rawUrl.slice('/ort/'.length);
      const resolved = path.resolve(ortDistDir, rel);
      if (!resolved.startsWith(ortDistDir + path.sep)) {
        res.statusCode = 400;
        res.end('Invalid ORT asset path');
        return;
      }
      serveFileWithRange(req, res, resolved, mimeForModelFile(resolved));
      return;
    }
    if (rawUrl.startsWith('/models/onnx-qwen3-0.6b-v2/') || rawUrl.startsWith('/models/onnx-qwen3-0.6b-v3/')) {
      const rel = rawUrl.slice('/models/'.length);
      const resolved = path.resolve(distilModelsDir, rel);
      const allowedV2 = path.resolve(distilModelsDir, 'onnx-qwen3-0.6b-v2') + path.sep;
      const allowedV3 = path.resolve(distilModelsDir, 'onnx-qwen3-0.6b-v3') + path.sep;
      if (!resolved.startsWith(allowedV2) && !resolved.startsWith(allowedV3)) {
        res.statusCode = 400;
        res.end('Invalid ONNX model path');
        return;
      }
      serveFileWithRange(req, res, resolved, mimeForModelFile(resolved));
      return;
    }
    if (rawUrl.startsWith('/models/') && rawUrl.endsWith('.gguf')) {
      const filename = path.basename(rawUrl);
      if (filename !== rawUrl.slice('/models/'.length) || filename.includes('..')) {
        res.statusCode = 400;
        res.end('Invalid model path');
        return;
      }
      const resolved = path.join(distilDir, filename);
      serveFileWithRange(req, res, resolved, 'application/octet-stream');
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
