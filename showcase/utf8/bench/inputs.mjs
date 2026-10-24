// @ref LLP 0002.003#36-benchmark-discipline — pinned simdutf inputs plus reproducible adversarial cases
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, '../../..');
const raw = join(here, 'raw');
const DATASET = 'b0f1d0c1cb0cb168fc08dbf0e3b7100cdec517dc';
const TARBALL_SHA256 = 'cc6461bddb7143d1d6deb5f7b3a23e175db19330374e52c2372ce4803f4e4d2b';
const hash = bytes => createHash('sha256').update(bytes).digest('hex');

function main() {
  const args = process.argv.slice(2);
  if (args.length > 1 || (args.length === 1 && args[0] !== '--json')) {
    throw new Error('usage: node bench/inputs.mjs [--json]');
  }
  const tarball = join(raw, 'unicode_lipsum-b0f1d0c.tgz');
  const actual = hash(readFileSync(tarball));
  if (actual !== TARBALL_SHA256) throw new Error(`dataset tarball SHA-256 mismatch: ${actual}`);
  const selected = [];
  for (const directory of ['lipsum', 'wikipedia_mars']) {
    const folder = join(raw, 'unicode_lipsum', directory);
    for (const name of readdirSync(folder).sort()) {
      if (name.endsWith('.utf8.txt') || (directory === 'wikipedia_mars' && name.endsWith('.html'))) {
        selected.push({ path: join(folder, name), group: directory, expected: true, parity: true });
      }
    }
  }
  const generated = join(raw, 'generated');
  mkdirSync(generated, { recursive: true });
  const add = (name, data, expected, parity = false) => {
    const path = join(generated, name);
    writeFileSync(path, data);
    selected.push({ path, group: 'generated', expected, parity });
  };
  const devPath = join(repo, 'showcase/lexer/bench/raw/dev.cat');
  if (!existsSync(devPath)) {
    execFileSync('node', [join(repo, 'showcase/lexer/bench/corpus.mjs')], { stdio: 'inherit' });
  }
  const dev = readFileSync(devPath);
  add('exact2-dev.cat', dev, true, true);
  // [inferred] Keep a guaranteed ASCII control even if exact2 adds Unicode source text.
  add('ascii.bin', Buffer.from(dev.map(byte => byte < 128 ? byte : 0x20)), true, true);
  add('empty.bin', Buffer.alloc(0), true);
  const classes = {
    'stray-continuation': [0x80],
    'overlong-2': [0xc0, 0xaf],
    'overlong-3': [0xe0, 0x9f, 0xbf],
    'overlong-4': [0xf0, 0x8f, 0xbf, 0xbf],
    surrogate: [0xed, 0xa0, 0x80],
    'above-unicode': [0xf4, 0x90, 0x80, 0x80],
    'illegal-lead': [0xf5, 0x80, 0x80, 0x80],
    'illegal-ff': [0xff],
    'bad-continuation-2': [0xc2, 0x41],
    'bad-continuation-3': [0xe1, 0x80, 0x41],
    'bad-continuation-4': [0xf1, 0x80, 0x80, 0x41],
  };
  // [inferred] One malformed sequence per otherwise-ASCII input; positions straddle 16/64-byte boundaries.
  const positions = [['start', 0], ['middle', 512], ['last', 1023],
    ...[15, 16, 17, 31, 32, 63, 64, 65, 127, 128].map(n => [`at-${n}`, n])];
  for (const [kind, sequence] of Object.entries(classes)) {
    for (const [label, pos] of positions) {
      const bytes = Buffer.alloc(Math.max(1024, pos + sequence.length), 0x61);
      Buffer.from(sequence).copy(bytes, pos);
      add(`invalid-${kind}-${label}.bin`, bytes, false);
    }
  }
  for (const [name, sequence] of Object.entries({
    'truncated-2': [0xc2], 'truncated-3-one': [0xe1], 'truncated-3-two': [0xe1, 0x80],
    'truncated-4-one': [0xf1], 'truncated-4-two': [0xf1, 0x80], 'truncated-4-three': [0xf1, 0x80, 0x80],
  })) {
    for (const length of [1, 15, 16, 17, 63, 64, 65, 1024]) {
      const bytes = Buffer.concat([Buffer.alloc(Math.max(0, length - sequence.length), 0x61), Buffer.from(sequence)]);
      add(`invalid-${name}-length-${bytes.length}.bin`, bytes, false);
    }
  }
  for (const [name, bytes] of Object.entries({
    'valid-boundaries': [0, 0x7f, 0xc2, 0x80, 0xdf, 0xbf, 0xe0, 0xa0, 0x80,
      0xed, 0x9f, 0xbf, 0xee, 0x80, 0x80, 0xef, 0xbf, 0xbf,
      0xf0, 0x90, 0x80, 0x80, 0xf4, 0x8f, 0xbf, 0xbf],
  })) add(`${name}.bin`, Buffer.from(bytes), true);
  const files = selected.map(({ path, ...rest }) => {
    const bytes = readFileSync(path);
    return { path: resolve(path), bytes: bytes.length, sha256: hash(bytes), ...rest };
  });
  const manifest = { dataset_commit: DATASET, tarball_sha256: actual, files };
  writeFileSync(join(generated, 'manifest.json'), `${JSON.stringify(manifest, null, 2)}\n`);
  // [inferred] Correctness fixtures cannot contribute to the realistic-input parity bar.
  writeFileSync(join(generated, 'inputs.txt'), `${files.map(f => f.path).join('\n')}\n`);
  writeFileSync(join(generated, 'parity-inputs.txt'), `${files.filter(f => f.parity).map(f => f.path).join('\n')}\n`);
  if (args.includes('--json')) console.log(JSON.stringify(manifest));
  else for (const file of files) console.log(file.path);
}
main();
