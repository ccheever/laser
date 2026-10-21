import { fork } from 'node:child_process';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
import { openStores, inspect } from './coordinator.mjs';
import { probeOriginal } from './original.mjs';

function children(root, broken, records) {
  return function launch(command, pause) {
    const child = fork(new URL('./worker.mjs', import.meta.url), [JSON.stringify({ root, command, pause, broken })], { stdio: ['ignore', 'ignore', 'pipe', 'ipc'] });
    const record = { pid: child.pid, command, pause: pause ?? null, checkpoints: [], stderr: '' };
    records.push(record);
    child.stderr.on('data', chunk => { record.stderr += chunk; });
    let message;
    let reached;
    let rejectReached;
    const at = new Promise((resolveAt, rejectAt) => { reached = resolveAt; rejectReached = rejectAt; });
    at.catch(() => {});
    const done = new Promise((resolveDone, rejectDone) => {
      // A deadline is a liveness guard only; all ordering and death decisions use IPC.
      const guard = setTimeout(() => { record.timedOut = true; child.kill('SIGKILL'); }, 15000);
      child.on('message', value => {
        if (value.checkpoint) { record.checkpoints.push(value); reached(value); }
        else message = value;
      });
      child.on('error', rejectDone);
      child.on('exit', (code, signal) => {
        clearTimeout(guard);
        Object.assign(record, { code, signal, message });
        if (!record.checkpoints.length && pause) rejectReached(Error('child exited before checkpoint'));
        if (record.timedOut) rejectDone(Error('child exceeded liveness deadline'));
        else if (message?.error) rejectDone(Error(message.error));
        else if (code !== 0 && !record.expectedKill) rejectDone(Error(`unexpected child exit ${code}/${signal}`));
        else resolveDone(message?.result);
      });
    });
    done.catch(() => {});
    return { at, done, resume() { child.send({ continue: true }); }, kill() { record.expectedKill = true; child.kill('SIGKILL'); } };
  };
}

async function scenario(name, root, broken, records) {
  const stores = openStores(root);
  const launch = children(root, broken, records);
  const scope = { actor: 'alice', backend: 'b1', prompt: 'q' };
  const run = command => launch(command).done;
  const edit = body => run({ kind: 'edit', ...scope, body });
  const enqueue = () => run({ kind: 'enqueue', ...scope, id: 'op-1', body: 'old', rev: 1 });
  const send = offline => run({ kind: 'deliver', id: 'op-1', offline });
  const interrupt = async (command, point) => {
    const task = launch(command, point);
    await task.at;
    task.kill();
    await task.done;
  };
  const permission = allowed => stores.server.prepare("UPDATE permissions SET allowed=? WHERE actor='alice'").run(allowed);
  let bindingRefusals = 0;
  try {
    if (name === 'draft-commit-death') {
      await interrupt({ kind: 'edit', ...scope, body: 'old' }, 'draft-commit');
      return inspect(stores);
    }
    await edit('old');
    if (name === 'enqueue-commit-death') {
      await interrupt({ kind: 'enqueue', ...scope, id: 'op-1', body: 'old', rev: 1 }, 'enqueue-commit');
      return inspect(stores);
    }
    await enqueue();
    if (name === 'unknown-ack-retry') {
      await interrupt({ kind: 'deliver', id: 'op-1' }, 'server-commit');
      await send(false);
    } else if (name === 'ack-commit-death') {
      await interrupt({ kind: 'deliver', id: 'op-1' }, 'ack-commit');
      await send(false);
    } else if (name === 'revoke-before-publish') {
      permission(0);
      await send(false);
    } else if (name === 'switch-account-late-callback') {
      const task = launch({ kind: 'deliver', id: 'op-1' }, 'server-commit');
      await task.at;
      stores.local.prepare("UPDATE view SET actor='bob',feedback='' WHERE singleton=1").run();
      task.resume();
      await task.done;
    } else if (name === 'newer-edit-old-failure') {
      const task = launch({ kind: 'deliver', id: 'op-1' }, 'before-server');
      await task.at;
      permission(0);
      await edit('new');
      task.resume();
      await task.done;
    } else if (name === 'queue-progress') {
      permission(0);
      await send(true);
      const offline = inspect(stores);
      if (offline.queued !== 1 || offline.posts !== 0 || offline.draft !== 'old') throw Error('offline work did not remain durably queued');
      permission(1);
      await send(false);
    } else if (name === 'immutable-operation-binding') {
      try { await run({ kind: 'enqueue', ...scope, id: 'op-1', body: 'tampered', rev: 1 }); } catch (error) {
        if (!error.message.includes('already bound')) throw error;
        bindingRefusals++;
      }
      await send(false);
      const op = stores.local.prepare("SELECT * FROM operations WHERE id='op-1'").get();
      for (const changed of [{ ...op, body: 'tampered' }, { ...op, actor: 'bob' }]) {
        try { await run({ kind: 'publish', ...changed }); } catch (error) {
          if (!error.message.includes('already bound')) throw error;
          bindingRefusals++;
        }
      }
      const snapshot = inspect(stores);
      return { ...snapshot, draft: snapshot.draft, bindingRefusals };
    } else throw Error(`unknown scenario ${name}`);
    return inspect(stores);
  } finally { stores.close(); }
}

function differences(actual, expected) {
  return Object.entries(expected).filter(([key, value]) => JSON.stringify(actual[key]) !== JSON.stringify(value))
    .map(([key, value]) => ({ key, expected: value, actual: actual[key] }));
}

async function main() {
  const here = dirname(fileURLToPath(import.meta.url));
  const outIndex = process.argv.indexOf('--out');
  if (outIndex < 0 || !process.argv[outIndex + 1]) throw Error('usage: node run.mjs --out NEW_DIRECTORY');
  const out = resolve(process.argv[outIndex + 1]);
  await mkdir(out, { recursive: false });
  const oracleBytes = await readFile(`${here}/oracle.json`);
  const oracle = JSON.parse(oracleBytes);
  const source = await readFile(`${here}/drafts.ts`);
  const hash = bytes => createHash('sha256').update(bytes).digest('hex');
  const report = { node: process.version, platform: process.platform, pid: process.pid, command: process.argv,
    oracleSha256: hash(oracleBytes), sourceSha256: hash(source), original: null, scenarios: [], controls: [], processes: [], failures: [] };
  if (hash(source) !== oracle.sourceSha256) report.failures.push({ probe: 'source-pin', reason: 'original source hash mismatch' });
  const originalRoot = `${out}/original`;
  await mkdir(originalRoot);
  try {
    const runChild = command => children(originalRoot, null, report.processes)(command).done;
    const actual = await probeOriginal(originalRoot, runChild);
    const failures = differences(actual, oracle.original);
    if (JSON.stringify(actual.order.slice(0, 2)) !== JSON.stringify(['new-first', 'old-after-new'])) failures.push({ reason: 'overlap barrier order not observed', order: actual.order });
    report.original = { actual, failures };
    if (failures.length) report.failures.push({ probe: 'original', failures });
  } catch (error) { report.failures.push({ probe: 'original', error: error.stack }); }
  for (const item of oracle.coordinator) {
    for (const broken of [null, ...(item.broken ? [item.broken] : [])]) {
      const root = `${out}/${item.name}${broken ? `--${broken}` : ''}`;
      await mkdir(root);
      const result = { name: item.name, broken, expected: item.expect };
      try {
        result.actual = await scenario(item.name, root, broken, report.processes);
        result.failures = differences(result.actual, item.expect);
      } catch (error) { result.error = error.stack; result.failures = [{ error: error.message }]; }
      if (broken) {
        result.detected = !result.error && result.failures.length > 0;
        report.controls.push(result);
        if (!result.detected) report.failures.push({ probe: item.name, broken, reason: 'broken control did not fail an observable assertion', result });
      } else {
        report.scenarios.push(result);
        if (result.failures.length) report.failures.push({ probe: item.name, failures: result.failures });
      }
    }
  }
  report.ok = report.failures.length === 0;
  await writeFile(`${out}/result.json`, JSON.stringify(report, null, 2) + '\n');
  process.stdout.write(JSON.stringify({ ok: report.ok, scenarios: report.scenarios.length, controls: report.controls.length, processes: report.processes.length, failures: report.failures, result: `${out}/result.json` }, null, 2) + '\n');
  if (!report.ok) process.exitCode = 1;
}

main().catch(error => { process.stderr.write(error.stack + '\n'); process.exitCode = 1; });
