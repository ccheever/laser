import { createReader, loadWasmReader, type Reader } from './reader.js';

// Both generated declarations and their helper are checked by the experiment runner.
import { inspect_bytes } from './moonbit-reader.js';

const file = document.querySelector<HTMLInputElement>('#file')!;
const backend = document.querySelector<HTMLSelectElement>('#backend')!;
const status = document.querySelector<HTMLElement>('#status')!;
const output = document.querySelector<HTMLElement>('#output')!;
const jsReader = createReader({ kind: 'bytes', inspect: inspect_bytes });
let wasmReader: Reader | undefined;
try {
  const response = await fetch('./moonbit-reader.wasm');
  if (!response.ok) throw new Error(`Wasm fetch returned ${response.status}`);
  wasmReader = await loadWasmReader(await response.arrayBuffer());
  status.textContent = 'Ready. JavaScript and WebAssembly loaded.';
} catch (error) {
  status.textContent = `JavaScript ready. WebAssembly unavailable: ${String(error)}`;
}
file.addEventListener('change', async () => {
  const selected = file.files?.[0];
  if (!selected) return;
  if (selected.size > 16 * 1024 * 1024) {
    status.textContent = 'File exceeds the 16 MiB experiment limit.';
    return;
  }
  const reader = backend.value === 'wasm' ? wasmReader : jsReader;
  if (!reader) { status.textContent = 'WebAssembly is unavailable in this browser.'; return; }
  const bytes = new Uint8Array(await selected.arrayBuffer());
  const started = performance.now();
  try {
    const result = reader.read(bytes);
    status.textContent = `${backend.value}: ${(performance.now() - started).toFixed(2)} ms · ${bytes.length} input bytes`;
    const preview = result.ok ? { ...result, tables: result.tables.map(t => ({ ...t, rowCount: t.rows.length, rows: t.rows.slice(0, 10) })) } : result;
    output.textContent = JSON.stringify(preview, null, 2);
  } catch (error) {
    status.textContent = `Host error: ${String(error)}`;
  }
});
