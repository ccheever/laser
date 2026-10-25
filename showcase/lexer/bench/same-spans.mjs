// [inferred] Compare observable records only, with every mismatch reported.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — projection-independent arm identity
// @ref LLP 0002.003#36-benchmark-discipline — heldout requires an explicit split
import { execFileSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

function main() {
  const args = process.argv.slice(2);
  const bins = [];
  const inputs = [];
  let split = 'dev';
  let corpus = fileURLToPath(new URL('./raw/', import.meta.url));
  for (let i = 0; i < args.length; i += 1) {
    const arg = args[i];
    if (arg === '--split' || arg === '--corpus' || arg === '--input') {
      const value = args[++i];
      if (!value) throw new Error(`missing value for ${arg}`);
      if (arg === '--split') split = value;
      else if (arg === '--input') inputs.push(resolve(value));
      else corpus = resolve(value);
    } else if (arg.startsWith('--')) throw new Error(`unknown option ${arg}`);
    else bins.push(resolve(arg));
  }
  if (bins.length < 2 || !['dev', 'heldout'].includes(split)) {
    throw new Error('usage: same-spans.mjs <binA> <binB> … [--split dev|heldout] [--corpus <raw-dir>] [--input FILE …]');
  }
  const dir = join(corpus, split);
  // Explicit inputs bypass corpus discovery, so test fixtures and accepted
  // concatenations never require opening either corpus split.
  const files = inputs.length ? inputs : readdirSync(dir, { withFileTypes: true }).filter((e) => e.isFile()).map((e) => join(dir, e.name)).sort();
  if (!files.length) throw new Error(`no corpus files in ${dir}`);
  let different = 0;
  let failures = 0;
  for (const file of files) {
    const results = bins.map((bin) => {
      try { return execFileSync(bin, ['--spans', file], { maxBuffer: 256 * 1024 * 1024, stdio: ['ignore', 'pipe', 'pipe'] }); }
      catch (error) { failures += 1; console.error(`${file}: ${bin}: ${error.message}`); return null; }
    });
    const baseline = results.findIndex((r) => r !== null);
    const differing = [];
    for (let i = 0; i < results.length; i += 1) {
      if (results[i] === null || i === baseline) continue;
      if (!results[i].equals(results[baseline])) {
        const a = results[baseline];
        const b = results[i];
        let at = 0;
        while (at < Math.min(a.length, b.length) && a[at] === b[at]) at += 1;
        const left = a.toString('utf8').trimEnd().split('\n');
        const right = b.toString('utf8').trimEnd().split('\n');
        let record = 1;
        while (record < Math.max(left.length, right.length) && left[record] === right[record]) record += 1;
        const detail = record < Math.max(left.length, right.length)
          ? `first differing token/refusal ${record} (1-based): ${JSON.stringify(left[record] ?? '<end>')} vs ${JSON.stringify(right[record] ?? '<end>')}`
          : 'token/refusal records are equal';
        differing.push(`${bins[i]} differs from ${bins[baseline]} at byte ${at}; headers ${JSON.stringify(left[0])} vs ${JSON.stringify(right[0])}; ${detail} (baseline vs actual)`);
      }
    }
    if (differing.length || results.some((r) => r === null)) {
      different += 1;
      console.error(`${file}: ${differing.join('; ') || 'arm execution failed'}`);
    }
  }
  console.log(`${inputs.length ? 'inputs' : split}: ${files.length} files, ${bins.length} arms, ${different} differing files, ${failures} execution failures`);
  if (different) process.exitCode = 1;
}

try { main(); } catch (error) { console.error(error.message); process.exitCode = 1; }
