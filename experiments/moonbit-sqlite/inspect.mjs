#!/usr/bin/env node
import { readFile, stat } from 'node:fs/promises';
import { createReader, loadWasmReader } from './generated/web/reader.js';
import { inspect_bytes } from './generated/web/moonbit-reader.js';

const path = process.argv[2];
const backend = process.argv[3] ?? 'js';
if (!path || !['js', 'wasm'].includes(backend)) {
  console.error('Usage: node inspect.mjs <checkpointed.sqlite> [js|wasm] (run npm test first)');
  process.exitCode = 2;
} else {
  const metadata = await stat(path);
  const reader = backend === 'js' ? createReader({ kind: 'bytes', inspect: inspect_bytes })
    : await loadWasmReader(await readFile(new URL('./generated/web/moonbit-reader.wasm', import.meta.url)));
  const result = metadata.size > 16 * 1024 * 1024
    ? { ok: false, error: { code: 'limit', message: 'Input exceeds 16 MiB experiment limit' } }
    : reader.read(await readFile(path));
  console.log(JSON.stringify(result, null, 2));
  process.exitCode = result.ok ? 0 : 1;
}
