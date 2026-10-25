// [inferred] Portable interleaved timing; no repository or machine-specific paths.
// @ref LLP 0002.003#36-benchmark-discipline — rotate arms each round; report consumed bytes
import { execFileSync, spawnSync } from 'node:child_process';
import { closeSync, openSync, writeSync } from 'node:fs';
import { loadavg, uptime } from 'node:os';
import { resolve } from 'node:path';

function median(xs) {
  const sorted = [...xs].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

function main() {
  const args = process.argv.slice(2);
  const bins = [];
  const inputs = [];
  let rounds;
  let iters;
  let warmup = 5;
  let unofficial = false;
  let output = resolve('bench-results.jsonl');
  for (let i = 0; i < args.length; i += 1) {
    const arg = args[i];
    if (!arg.startsWith('--')) { bins.push(resolve(arg)); continue; }
    if (arg === '--unofficial') { unofficial = true; continue; }
    const value = args[++i];
    if (value === undefined) throw new Error(`missing value for ${arg}`);
    switch (arg) {
      case '--arm': bins.push(resolve(value)); break;
      case '--input': inputs.push(resolve(value)); break;
      case '--out': output = resolve(value); break;
      case '--rounds': rounds = Number(value); break;
      case '--iters': iters = Number(value); break;
      case '--warmup': warmup = Number(value); break;
      default: throw new Error(`unknown option ${arg}`);
    }
  }
  if (!bins.length || !inputs.length || !Number.isSafeInteger(rounds) || rounds < 1 || !Number.isSafeInteger(iters) || iters < 1 || !Number.isSafeInteger(warmup) || warmup < 0) {
    throw new Error('usage: run.mjs <binA> [<binB> …] --input <file> [--input <file> …] --rounds R --iters N [--warmup W] [--unofficial] [--out results.jsonl]');
  }
  if (new Set(bins).size !== bins.length || new Set(inputs).size !== inputs.length) throw new Error('duplicate binary/input path');
  const fd = openSync(output, 'w');
  const results = [];
  let failures = 0;
  try {
    for (let round = 0; round < rounds; round += 1) {
      const arms = [...bins.slice(round % bins.length), ...bins.slice(0, round % bins.length)];
      for (const file of inputs) {
        for (const binary of arms) {
          const timestamp_utc = new Date().toISOString();
          let uptimeText;
          try { uptimeText = execFileSync('uptime', [], { encoding: 'utf8' }).trim(); }
          catch { uptimeText = `${uptime().toFixed(0)} seconds up`; }
          const load_avg = loadavg();
          const context = { round: round + 1, binary, input: file, timestamp_utc, uptime: uptimeText, load_avg, ...(unofficial ? { official: false } : {}) };
          console.error(`[${timestamp_utc}] round ${round + 1}/${rounds} ${binary} ${file}: ${uptimeText}; loadavg ${load_avg.join(' ')}`);
          let row;
          try {
            const result = spawnSync(binary, ['--bench', file, '--iters', String(iters), '--warmup', String(warmup)], { encoding: 'utf8', maxBuffer: 1024 * 1024, stdio: ['ignore', 'pipe', 'pipe'] });
            if (result.error) throw result.error;
            if (result.status !== 0) throw new Error(`${binary}: exit ${result.status}, signal ${result.signal}: ${result.stderr.trim()}`);
            row = JSON.parse(result.stdout.trim());
            if (row.arm === 'arm-d-STANDIN-NOT-LEXER') throw new Error('arm-d stand-in is not the lexer');
            if (typeof row.arm !== 'string' || row.file !== file || row.iters !== iters
                || !Number.isSafeInteger(row.batch) || row.batch < 1 || row.batch > 2 ** 20
                || !Number.isInteger(Math.log2(row.batch))
                || !['bytes', 'bytes_consumed', 'ns_median', 'ns_min', 'ns_p90', 'tokens', 'refusals'].every((k) => Number.isFinite(row[k]) && row[k] >= 0)
                || row.bytes_consumed > row.bytes || row.ns_median <= 0 || row.ns_min > row.ns_median || row.refusals > 20) {
              throw new Error('invalid harness result');
            }
            // @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain arm-d's full file/loaded comparison for this timed executable
            row = { ...row, ...context, ...(result.stderr.trim() ? { audit_stderr: result.stderr.trim() } : {}) };
            results.push(row);
          } catch (error) {
            failures += 1;
            row = { ...context, error: error.message };
            console.error(`run failed: ${error.message}`);
          }
          const line = `${JSON.stringify(row)}\n`;
          writeSync(fd, line);
          process.stdout.write(line);
        }
      }
    }
  } finally { closeSync(fd); }
  const summaries = [];
  for (const file of inputs) {
    for (const binary of bins) {
      const rows = results.filter((r) => r.input === file && r.binary === binary);
      if (!rows.length) continue;
      const first = rows[0];
      if (rows.some((r) => r.arm !== first.arm || r.bytes !== first.bytes || r.bytes_consumed !== first.bytes_consumed || r.tokens !== first.tokens || r.refusals !== first.refusals)) {
        failures += 1;
        console.error(`inconsistent output across rounds: ${binary} ${file}`);
      }
      const ns = median(rows.map((r) => r.ns_median));
      summaries.push({ arm: first.arm, binary, input: file, rounds: rows.length, bytes_consumed: first.bytes_consumed, ns_median: ns, mb_s: first.bytes_consumed * 1000 / ns });
    }
  }
  console.error('\narm\tinput\trounds\tconsumed\tns median\tMB/s\ttime/a');
  for (const s of summaries) {
    const baselines = summaries.filter((r) => r.input === s.input && r.arm === 'a');
    const ratio = baselines.length === 1 ? (s.ns_median / baselines[0].ns_median).toFixed(3) : 'n/a';
    console.error(`${s.arm}\t${s.input}\t${s.rounds}/${rounds}\t${s.bytes_consumed}\t${s.ns_median.toFixed(1)}\t${s.mb_s.toFixed(2)}\t${ratio}`);
  }
  console.error(`JSONL: ${output}; ${results.length} successful runs, ${failures} failures`);
  if (failures) process.exitCode = 1;
}

try { main(); } catch (error) { console.error(error.message); process.exitCode = 1; }
