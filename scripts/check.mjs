#!/usr/bin/env node
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const started = performance.now();
const checks = [
  ['budgets', process.execPath, ['scripts/caps.mjs']],
  ['caps tests', process.execPath, ['scripts/caps.test.mjs']],
  ['issues', process.execPath, ['scripts/issue.mjs', 'check']],
  ['LLP references and metadata', 'python3', ['ref-check']],
];
let failed = 0;
for (const [name, command, args] of checks) {
  console.log(`\nChecking ${name}`);
  const result = spawnSync(command, args, {
    cwd: root,
    stdio: 'inherit',
    timeout: Math.max(1, Math.ceil(60_000 - (performance.now() - started))),
  });
  if (result.error) console.error(`${name}: ${result.error.message}`);
  if (result.status !== 0 || result.error) failed += 1;
}
const elapsed = performance.now() - started;
if (elapsed > 60_000) {
  console.error('Gate exceeded its 60-second budget.');
  failed += 1;
}
console.log(`\n${failed ? `${failed} check(s) failed` : 'All checks passed'} in ${(elapsed / 1000).toFixed(2)}s.`);
process.exitCode = failed ? 1 : 0;
