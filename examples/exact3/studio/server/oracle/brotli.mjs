// Only the stdin reader of the Rust canvas measurement needs Bun.
// Run its unchanged JS expression under Node as a separately labeled check.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
const [flag, expression] = process.argv.slice(2);
if (flag !== '-e' || !expression.includes('brotliCompressSync') ||
    !expression.includes('await Bun.stdin.arrayBuffer()')) process.exit(2);
const input = readFileSync(0);
const Bun = {stdin:{arrayBuffer:async()=> input.buffer.slice(input.byteOffset,input.byteOffset+input.length)}};
const AsyncFunction = Object.getPrototypeOf(async()=>{}).constructor;
await new AsyncFunction('Bun','require', expression)(Bun, createRequire(import.meta.url));
