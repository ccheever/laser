// [inferred] CLI tests exercise ordering, aggregation, complete reporting and split isolation.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const script = (name) => fileURLToPath(new URL(name, import.meta.url));
function fixture(fn) {
  const dir = mkdtempSync(join(tmpdir(), 'lexer-driver-'));
  try {
    const log = join(dir, 'calls.jsonl');
    writeFileSync(log, '');
    const bins = ['a', 'b', 'c'].map((arm) => {
      const path = join(dir, arm);
      writeFileSync(path, `#!/usr/bin/env node
import { appendFileSync, readFileSync, statSync } from 'node:fs';
const arm = ${JSON.stringify(arm)};
const log = ${JSON.stringify(log)};
const [mode, file] = process.argv.slice(2);
const prior = readFileSync(log, 'utf8').split('\\n').filter(Boolean).map(JSON.parse);
const count = prior.filter((r) => r.arm === arm && r.file === file).length + 1;
appendFileSync(log, JSON.stringify({ arm, file, mode }) + '\\n');
if (process.env.FAIL_ARM === arm) process.exit(2);
if (mode === '--spans') console.log(process.env.DIVERGE_ARM === arm ? 'different' : 'same');
else {
  const ns = ({ a: 100, b: 50, c: 200 })[arm] * count;
  console.log(JSON.stringify({ arm, file, bytes: statSync(file).size, bytes_consumed: 2, ns_median: ns, ns_min: ns - 1, ns_p90: ns + 1, iters: Number(process.argv[process.argv.indexOf('--iters') + 1]), batch: 4, tokens: 2, refusals: 0 }));
}
`, { mode: 0o755 });
      return path;
    });
    mkdirSync(join(dir, 'dev'));
    mkdirSync(join(dir, 'heldout'));
    for (const file of ['one', 'two']) writeFileSync(join(dir, 'dev', file), 'abc');
    writeFileSync(join(dir, 'heldout', 'reserved'), 'abc');
    const inputs = ['one', 'two'].map((file) => join(dir, 'dev', file));
    fn({ dir, log, bins, inputs });
  } finally { rmSync(dir, { recursive: true, force: true }); }
}
const invoke = (name, args, env = {}) => spawnSync(process.execPath, [script(name), ...args], { encoding: 'utf8', env: { ...process.env, ...env } });

test('rounds rotate all arms on every input; summary uses round medians and consumed bytes', () => fixture(({ dir, log, bins, inputs }) => {
  const out = join(dir, 'results.jsonl');
  const result = invoke('run.mjs', [...bins, ...inputs.flatMap((p) => ['--input', p]), '--rounds', '3', '--iters', '7', '--out', out]);
  assert.equal(result.status, 0, result.stderr);
  const rows = readFileSync(out, 'utf8').trim().split('\n').map(JSON.parse);
  assert.equal(rows.length, 18);
  assert.equal(result.stdout, readFileSync(out, 'utf8'));
  assert.deepEqual(rows.map((r) => r.arm), [...'abcabc', ...'bcabca', ...'cabcab']);
  assert.deepEqual(rows.map((r) => r.round), [...Array(6).fill(1), ...Array(6).fill(2), ...Array(6).fill(3)]);
  assert(rows.every((r) => r.bytes_consumed === 2 && r.iters === 7 && r.batch === 4 && r.load_avg.length === 3 && r.uptime && r.timestamp_utc));
  assert.match(result.stderr, /3\/3\t2\t200\.0\t10\.00\t1\.000/);
  assert.match(result.stderr, /3\/3\t2\t100\.0\t20\.00\t0\.500/);
  assert.equal(readFileSync(log, 'utf8').trim().split('\n').length, 18);
}));

test('run errors are recorded and later arms/inputs/rounds still run', () => fixture(({ dir, bins, inputs }) => {
  const out = join(dir, 'errors.jsonl');
  const result = invoke('run.mjs', [...bins, ...inputs.flatMap((p) => ['--input', p]), '--rounds', '2', '--iters', '1', '--out', out], { FAIL_ARM: 'b' });
  assert.equal(result.status, 1);
  const rows = readFileSync(out, 'utf8').trim().split('\n').map(JSON.parse);
  assert.equal(rows.length, 12);
  assert.equal(rows.filter((r) => r.error).length, 4);
  assert.match(result.stderr, /8 successful runs, 4 failures/);
}));

test('same-spans reports every dev difference; heldout is read only on explicit split', () => fixture(({ dir, log, bins }) => {
  const args = [...bins, '--corpus', dir];
  const result = invoke('same-spans.mjs', args, { DIVERGE_ARM: 'b' });
  assert.equal(result.status, 1);
  assert.match(result.stdout, /dev: 2 files, 3 arms, 2 differing files, 0 execution failures/);
  assert.match(result.stderr, /one/);
  assert.match(result.stderr, /two/);
  const calls = readFileSync(log, 'utf8').trim().split('\n').map(JSON.parse);
  assert.equal(calls.length, 6);
  assert(calls.every((r) => r.file.includes('/dev/')));
  const heldout = invoke('same-spans.mjs', [...args, '--split', 'heldout']);
  assert.equal(heldout.status, 0, heldout.stderr);
  assert.match(heldout.stdout, /heldout: 1 files, 3 arms, 0 differing files/);
}));
