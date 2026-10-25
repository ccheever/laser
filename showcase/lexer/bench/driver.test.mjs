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
    const bins = ['a', 'b', 'c', 'd'].map((arm) => {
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
if (arm === 'd') console.error('image equality checked; fixture audit');
if (mode === '--spans') console.log('ntok 1 nref 0 consumed 3\\n' + (process.env.DIVERGE_ARM === arm ? '2' : '1') + ' 0 3 1 1');
else {
  const ns = ({ a: 100, b: 50, c: 200, d: 400 })[arm] * count;
  const name = arm === 'd' ? (process.env.STANDIN_ARM === arm ? 'arm-d-STANDIN-NOT-LEXER' : 'arm-d') : arm;
  console.log(JSON.stringify({ arm: name, file, bytes: statSync(file).size, bytes_consumed: 2, ns_median: ns, ns_min: ns - 1, ns_p90: ns + 1, iters: Number(process.argv[process.argv.indexOf('--iters') + 1]), batch: 4, tokens: 2, refusals: 0 }));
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
  const result = invoke('run.mjs', [...bins, ...inputs.flatMap((p) => ['--input', p]), '--rounds', '4', '--iters', '7', '--unofficial', '--out', out]);
  assert.equal(result.status, 0, result.stderr);
  const rows = readFileSync(out, 'utf8').trim().split('\n').map(JSON.parse);
  assert.equal(rows.length, 32);
  assert.equal(result.stdout, readFileSync(out, 'utf8'));
  assert.deepEqual(rows.map((r) => r.arm), [...'abcdabcd', ...'bcdabcda', ...'cdabcdab', ...'dabcdabc'].map((a) => a === 'd' ? 'arm-d' : a));
  assert.deepEqual(rows.map((r) => r.round), [1, 2, 3, 4].flatMap((r) => Array(8).fill(r)));
  assert(rows.every((r) => r.bytes_consumed === 2 && r.iters === 7 && r.batch === 4 && r.load_avg.length === 3 && r.uptime && r.timestamp_utc && r.official === false));
  assert(rows.filter((r) => r.arm === 'arm-d').every((r) => r.audit_stderr === 'image equality checked; fixture audit'));
  assert.match(result.stderr, /4\/4\t2\t250\.0\t8\.00\t1\.000/);
  assert.match(result.stderr, /4\/4\t2\t125\.0\t16\.00\t0\.500/);
  assert.match(result.stderr, /4\/4\t2\t1000\.0\t2\.00\t4\.000/);
  assert.equal(readFileSync(log, 'utf8').trim().split('\n').length, 32);
}));

test('run errors are recorded and later arms/inputs/rounds still run', () => fixture(({ dir, bins, inputs }) => {
  const out = join(dir, 'errors.jsonl');
  const result = invoke('run.mjs', [...bins, ...inputs.flatMap((p) => ['--input', p]), '--rounds', '2', '--iters', '1', '--out', out], { FAIL_ARM: 'b' });
  assert.equal(result.status, 1);
  const rows = readFileSync(out, 'utf8').trim().split('\n').map(JSON.parse);
  assert.equal(rows.length, 16);
  assert.equal(rows.filter((r) => r.error).length, 4);
  assert.match(result.stderr, /12 successful runs, 4 failures/);
}));

test('same-spans reports every dev difference; heldout is read only on explicit split', () => fixture(({ dir, log, bins }) => {
  const args = [...bins, '--corpus', dir];
  const result = invoke('same-spans.mjs', args, { DIVERGE_ARM: 'b' });
  assert.equal(result.status, 1);
  assert.match(result.stdout, /dev: 2 files, 4 arms, 2 differing files, 0 execution failures/);
  assert.match(result.stderr, /one/);
  assert.match(result.stderr, /two/);
  assert.match(result.stderr, /first differing token\/refusal 1 \(1-based\): "1 0 3 1 1" vs "2 0 3 1 1"/);
  const calls = readFileSync(log, 'utf8').trim().split('\n').map(JSON.parse);
  assert.equal(calls.length, 8);
  assert(calls.every((r) => r.file.includes('/dev/')));
  const heldout = invoke('same-spans.mjs', [...args, '--split', 'heldout']);
  assert.equal(heldout.status, 0, heldout.stderr);
  assert.match(heldout.stdout, /heldout: 1 files, 4 arms, 0 differing files/);
}));

test('explicit span inputs bypass corpus discovery, including the sealed split', () => fixture(({ dir, log, bins, inputs }) => {
  const result = invoke('same-spans.mjs', [...bins, '--corpus', join(dir, 'absent'), '--input', inputs[1]]);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /inputs: 1 files, 4 arms, 0 differing files/);
  const calls = readFileSync(log, 'utf8').trim().split('\n').map(JSON.parse);
  assert.equal(calls.length, 4);
  assert(calls.every((r) => r.file === inputs[1]));
}));

test('a stand-in cannot become a successful arm-d benchmark row', () => fixture(({ dir, bins, inputs }) => {
  const out = join(dir, 'standin.jsonl');
  const result = invoke('run.mjs', [...bins, '--input', inputs[0], '--rounds', '1', '--iters', '1', '--out', out], { STANDIN_ARM: 'd' });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /arm-d stand-in is not the lexer/);
  assert.match(result.stderr, /3 successful runs, 1 failures/);
}));

test('ladder comparison checks explicit test/cat inputs without discovering a corpus', () => fixture(({ dir, inputs }) => {
  const oracle = '{"token":{"ident":"abc"},"line":1,"col":1,"end_col":4}';
  const ladder = join(dir, 'ladder');
  const arm = join(dir, 'arm-d');
  writeFileSync(ladder, `#!/usr/bin/env node\nconsole.log(${JSON.stringify(oracle)});\n`, { mode: 0o755 });
  writeFileSync(arm, `#!/usr/bin/env node\nconsole.log(process.argv[2] === '--spans' ? 'ntok 1 nref 0 consumed 3\\n1 0 3 1 1' : ${JSON.stringify(oracle)});\n`, { mode: 0o755 });
  const result = invoke('compare-ladder.mjs', [arm, ladder, join(dir, 'absent'), ...inputs.flatMap((p) => ['--input', p])]);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /inputs: 2 files \(2 accepted, 0 refused\), 0 disagreements/);
}));
