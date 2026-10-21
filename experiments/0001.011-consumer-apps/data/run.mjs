import { DatabaseSync } from 'node:sqlite';
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve, join } from 'node:path';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { isDeepStrictEqual } from 'node:util';
import * as manual from './manual.ts';
import * as descriptor from './descriptor.ts';
import { createStorage, read } from './storage.ts';

const root = dirname(fileURLToPath(import.meta.url));
const flag = name => {
  const i = process.argv.indexOf(name);
  return i < 0 ? undefined : process.argv[i + 1];
};
const outputArg = flag('--out');
const compiler = flag('--tsc') ?? process.env.TS_COMPILER;
if (!outputArg || !compiler) throw new Error('Usage: node data/run.mjs --out UNIQUE_DIRECTORY --tsc /path/to/typescript/lib/tsc.js');
const output = resolve(outputArg);
if (existsSync(output)) throw new Error('Output directory exists; preserve earlier evidence and choose a new one');
mkdirSync(output, { recursive: true });
const report = { node: process.version, pid: process.pid, compiler: resolve(compiler), oracle: {}, typechecks: [], cases: [], summary: {} };
const oracleBytes = readFileSync(join(root, 'oracle.json'));
const digest = createHash('sha256').update(oracleBytes).digest('hex');
const expectedDigest = readFileSync(join(root, 'oracle.sha256'), 'utf8').split(' ')[0];
report.oracle = { actual: digest, expected: expectedDigest, pass: digest === expectedDigest };
const oracle = JSON.parse(oracleBytes);
const flags = ['--noEmit', '--strict', '--exactOptionalPropertyTypes', '--noUncheckedIndexedAccess', '--target', 'ES2023', '--module', 'nodenext', '--moduleResolution', 'nodenext', '--allowImportingTsExtensions', '--skipLibCheck', 'false', '--types', '', '--ignoreConfig'];
// No tsconfig or installed ambient types can silently weaken this invocation.
function typecheck(name, files, expectedCode) {
  const args = [...flags, 'sqlite.d.ts', ...files];
  const child = spawnSync(process.execPath, [resolve(compiler), ...args], { cwd: root, encoding: 'utf8', timeout: 30000 });
  const diagnostics = `${child.stdout ?? ''}${child.stderr ?? ''}${child.error ?? ''}`;
  writeFileSync(join(output, `${name}.txt`), diagnostics);
  const pass = expectedCode ? child.status !== 0 && diagnostics.includes(`error TS${expectedCode}:`) && diagnostics.includes(files[0])
    : child.status === 0;
  report.typechecks.push({ name, pid: child.pid, command: [process.execPath, resolve(compiler), ...args], exit: child.status, expectedCode, pass });
}
const version = spawnSync(process.execPath, [resolve(compiler), '--version'], { encoding: 'utf8' });
report.compilerVersion = `${version.stdout ?? ''}${version.stderr ?? ''}`.trim();
typecheck('positive', ['contracts.ts', 'storage.ts', 'manual.ts', 'descriptor.ts']);
for (const arm of ['manual', 'descriptor']) {
  typecheck(`${arm}-value`, [`negative/${arm}-value.ts`], '2322');
  typecheck(`${arm}-private`, [`negative/${arm}-private.ts`], '2353');
  typecheck(`${arm}-unvalidated`, [`negative/${arm}-unvalidated.ts`], '2322');
}
function oldReader(wire) {
  const raw = JSON.parse(wire);
  if (!raw || typeof raw.id !== 'number' || typeof raw.name !== 'string') throw new Error('old reader cannot decode');
  return { id: raw.id, name: raw.name };
}
function edited(text) { return text === null ? { state: 'untouched' } : { state: 'editing', text }; }
function broken(service, db, mode) {
  function request(json) {
    let raw;
    try { raw = JSON.parse(json); } catch { return service.request(json); }
    if (mode === 'omit-null' && raw && typeof raw === 'object' && raw.nickname === null) {
      delete raw.nickname;
      return service.request(JSON.stringify(raw));
    }
    if (mode === 'accept-invalid' && raw && typeof raw === 'object' && typeof raw.nickname === 'number') {
      db.prepare('UPDATE profile SET nickname = ? WHERE id = 1').run(raw.nickname);
      return service.request('{}');
    }
    const trace = service.request(json);
    if (mode === 'leak-private' && trace.result.ok) {
      trace.wire = JSON.stringify({ ...JSON.parse(trace.wire), secretNote: read(db).secretNote });
    }
    return trace;
  }
  return { request, submit(form) {
    const raw = {};
    if (form.name.state === 'editing') raw.name = form.name.text;
    if (form.nickname.state === 'editing') raw.nickname = form.nickname.text === '' ? null : form.nickname.text;
    return request(JSON.stringify(raw));
  } };
}
for (const [arm, implementation] of Object.entries({ manual, descriptor })) {
  for (const mode of ['baseline', 'omit-null', 'leak-private', 'accept-invalid']) {
    for (const test of oracle.cases) {
      const failures = [];
      const observations = [];
      const db = new DatabaseSync(':memory:');
      const expect = (value, expected, label) => {
        if (!isDeepStrictEqual(value, expected)) failures.push({ label, actual: value, expected });
      };
      try {
        createStorage(db, test.storageVersion, test.initialNickname);
        const service = implementation.create(db);
        const target = mode === 'baseline' ? service : broken(service, db, mode);
        for (const [index, step] of test.steps.entries()) {
          const trace = step.kind === 'request' ? target.request(step.json) : target.submit({ name: edited(step.name), nickname: edited(step.nickname) });
          observations.push(trace);
          expect(trace.result, step.expected, `step ${index} outcome`);
          if (trace.result.ok) {
            const wireValue = JSON.parse(trace.wire);
            expect(wireValue, step.expected.value, `step ${index} exact public wire`);
            expect(oldReader(trace.wire), { id: trace.result.value.id, name: trace.result.value.name }, `step ${index} old reader`);
          }
        }
        const stored = read(db);
        expect({ id: stored.id, name: stored.name, nickname: stored.nickname }, test.final, 'persisted row');
        expect(stored.email, 'private@example.test', 'existing private unchanged');
        expect(stored.secretNote, test.storageVersion === 'old' ? null : 'private new field', 'new private unchanged');
      } catch (error) { failures.push({ label: 'exception', error: String(error), stack: error.stack }); }
      finally { db.close(); }
      report.cases.push({ arm, mode, id: test.id, pass: failures.length === 0, observations, failures });
    }
  }
}
const baseline = report.cases.filter(c => c.mode === 'baseline');
const controls = ['omit-null', 'leak-private', 'accept-invalid'].flatMap(mode => ['manual', 'descriptor'].map(arm => {
  const rejected = report.cases.filter(c => c.mode === mode && c.arm === arm && !c.pass).map(c => c.id);
  const required = { 'omit-null': 'clear-nullable', 'leak-private': 'new-private', 'accept-invalid': 'wrong-nullable-type' }[mode];
  // Private leakage is exposed on every success, including the no-change request.
  const witness = mode === 'leak-private' ? 'omit-preserves' : required;
  return { arm, mode, witness, rejected, pass: rejected.includes(witness) };
}));
report.summary = {
  baselineCases: baseline.length, baselinePassed: baseline.filter(c => c.pass).length,
  typechecks: report.typechecks.length, typechecksPassed: report.typechecks.filter(t => t.pass).length,
  controls, pass: report.oracle.pass && baseline.every(c => c.pass) && report.typechecks.every(t => t.pass) && controls.every(c => c.pass),
};
writeFileSync(join(output, 'report.json'), JSON.stringify(report, null, 2) + '\n');
console.log(JSON.stringify(report.summary, null, 2));
process.exitCode = report.summary.pass ? 0 : 1;
