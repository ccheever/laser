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
  let split = 'dev';
  let corpus = fileURLToPath(new URL('./raw/', import.meta.url));
  for (let i = 0; i < args.length; i += 1) {
    const arg = args[i];
    if (arg === '--split' || arg === '--corpus') {
      const value = args[++i];
      if (!value) throw new Error(`missing value for ${arg}`);
      if (arg === '--split') split = value;
      else corpus = resolve(value);
    } else if (arg.startsWith('--')) throw new Error(`unknown option ${arg}`);
    else bins.push(resolve(arg));
  }
  if (bins.length < 2 || !['dev', 'heldout'].includes(split)) {
    throw new Error('usage: same-spans.mjs <binA> <binB> … [--split dev|heldout] [--corpus <raw-dir>]');
  }
  const dir = join(corpus, split);
  const files = readdirSync(dir, { withFileTypes: true }).filter((e) => e.isFile()).map((e) => e.name).sort();
  if (!files.length) throw new Error(`no corpus files in ${dir}`);
  let different = 0;
  let failures = 0;
  for (const name of files) {
    const file = join(dir, name);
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
        differing.push(`${bins[i]} differs from ${bins[baseline]} at byte ${at}`);
      }
    }
    if (differing.length || results.some((r) => r === null)) {
      different += 1;
      console.error(`${file}: ${differing.join('; ') || 'arm execution failed'}`);
    }
  }
  console.log(`${split}: ${files.length} files, ${bins.length} arms, ${different} differing files, ${failures} execution failures`);
  if (different) process.exitCode = 1;
}

try { main(); } catch (error) { console.error(error.message); process.exitCode = 1; }
