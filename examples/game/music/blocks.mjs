import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {readFileSync} from "node:fs";

const [control, cli, wasm] = process.argv.slice(2);
const corpus = execFileSync(control, {maxBuffer: 2 ** 22});
const {instance} = await WebAssembly.instantiate(readFileSync(wasm));
const {memory, original, encoded, decoded, probe} = instance.exports;
const bytes = Buffer.from(memory.buffer);
let at = 0;
function take(n) {
  const result = corpus.subarray(at, at + n);
  assert.equal(result.length, n);
  at += n;
  return result;
}
for (let i = 0; i < 96; ++i) {
  const ch = take(1)[0];
  assert.equal(ch, i < 48 ? 1 : 2);
  const input = take(4096 * ch);
  const block = take(ch === 1 ? 516 : 1031);
  const pcm = take(8192);
  bytes.set(input, original.value);
  assert.equal(probe(ch), 0);
  assert.ok(bytes.subarray(encoded.value, encoded.value + block.length).equals(block), "encode " + i);
  assert.ok(bytes.subarray(decoded.value, decoded.value + pcm.length).equals(pcm), "decode " + i);
  let hash = 2166136261;
  for (let j = 0; j < pcm.length; j += 4) {
    hash = Math.imul(hash ^ pcm.readUInt32LE(j), 16777619) >>> 0;
  }
  const output = execFileSync(cli, [String(ch)], {input: block, encoding:"utf8"});
  assert.equal(Number(output), hash);
}
assert.equal(at, corpus.length);
console.log("96 mono/stereo blocks matched Rust. Wasm compared bytes and stereo samples. K CLI compared decoded checksums.");
