// @ref LLP 0002.003#36-benchmark-discipline — interleaved rounds, rotated order, load and nominal bytes
import { spawnSync } from 'node:child_process';
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { arch, cpus, hostname, loadavg, platform, release } from 'node:os';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const names = ['a-std', 'b-simdutf', 'b-simdutf-errors', 'c-laser-o3', 'c-laser-o0', 'd-proto'];
const binaries = ['arm-a', 'arm-b', 'arm-b-errors', 'arm-c-o3', 'arm-c-o0', 'arm-d'];
const median = values => [...values].sort((a, b) => a - b)[Math.ceil(values.length / 2) - 1];

function options(args) {
  const result = { arms: [], inputs: [], rounds: 7, iters: 31, warmup: 10,
    out: resolve(here, 'results/runs.jsonl'), binDir: resolve(here, '../harness/target/release') };
  for (let i = 0; i < args.length; i += 2) {
    const [flag, value] = args.slice(i, i + 2);
    if (value === undefined) throw new Error(`missing value for ${flag}`);
    switch (flag) {
      case '--arm': {
        const equal = value.indexOf('=');
        if (equal < 1) throw new Error('--arm requires NAME=PATH');
        result.arms.push({ name: value.slice(0, equal), binary: resolve(value.slice(equal + 1)) });
        break;
      }
      case '--input': result.inputs.push(resolve(value)); break;
      case '--inputs': result.inputs.push(...readFileSync(value, 'utf8').split('\n').filter(Boolean).map(path => resolve(path))); break;
      case '--bin-dir': result.binDir = resolve(value); break;
      case '--out': result.out = resolve(value); break;
      case '--rounds': case '--iters': case '--warmup': {
        const number = Number(value);
        if (!Number.isSafeInteger(number) || number < (flag === '--warmup' ? 0 : 1)) throw new Error(`bad ${flag}`);
        result[flag.slice(2)] = number;
        break;
      }
      default: throw new Error(`unknown argument ${flag}`);
    }
  }
  if (!result.arms.length) result.arms = names.map((name, i) => ({ name, binary: resolve(result.binDir, binaries[i]) }));
  if (!result.inputs.length) result.inputs = readFileSync(resolve(here, 'raw/generated/parity-inputs.txt'), 'utf8').split('\n').filter(Boolean).map(path => resolve(path));
  if (!result.arms.some(arm => arm.name === 'b-simdutf')) throw new Error('baseline must be named b-simdutf');
  if (new Set(result.arms.map(a => a.name)).size !== result.arms.length) throw new Error('duplicate arm names');
  result.inputs = [...new Set(result.inputs)];
  return result;
}

function main() {
  const config = options(process.argv.slice(2));
  mkdirSync(dirname(config.out), { recursive: true });
  // [inferred] Refuse overwriting recorded evidence; use a fresh output path for each run.
  writeFileSync(config.out, '', { flag: 'wx' });
  const emit = record => appendFileSync(config.out, `${JSON.stringify(record)}\n`);
  emit({ type: 'environment', timestamp: new Date().toISOString(), unofficial: true,
    machine: { hostname: hostname(), platform: platform(), release: release(), arch: arch(),
      cpu: cpus()[0]?.model, logical_cpus: cpus().length }, config });
  const results = [];
  const failures = [];
  function invoke(arm, args, context) {
    const timestamp = new Date().toISOString();
    const load = loadavg();
    console.error(`${timestamp} load=${load.map(x => x.toFixed(2)).join(',')} ${arm.name} ${context.file} ${context.type}${context.round === undefined ? '' : ` round=${context.round}`}`);
    const child = spawnSync(arm.binary, args, { encoding: 'utf8', maxBuffer: 4 * 1024 * 1024 });
    const base = { ...context, timestamp, loadavg: load, arm: arm.name, binary: arm.binary };
    if (child.error || child.status !== 0) {
      const error = { ...base, type: 'failure', status: child.status, error: String(child.error ?? ''), stderr: child.stderr };
      failures.push(error); emit(error); return null;
    }
    return { base, stdout: child.stdout.trim(), stderr: child.stderr.trim() };
  }
  // [inferred] Record runtime dispatch and check all selected inputs outside timing.
  const expectations = new Map();
  for (const file of config.inputs) {
    for (const arm of config.arms) {
      const check = invoke(arm, ['--check', file], { type: 'check', file });
      if (!check) continue;
      emit({ ...check.base, result: check.stdout, stderr: check.stderr });
      if (!['valid', 'invalid'].includes(check.stdout)) failures.push({ file, arm: arm.name, error: 'malformed check output' });
      if (expectations.has(file) && expectations.get(file) !== check.stdout) failures.push({ file, arm: arm.name, error: 'arms disagree during check' });
      expectations.set(file, check.stdout);
    }
  }
  for (let round = 0; round < config.rounds; round++) {
    for (let input = 0; input < config.inputs.length; input++) {
      const fileIndex = (input + round) % config.inputs.length;
      const file = config.inputs[fileIndex];
      for (let position = 0; position < config.arms.length; position++) {
        const arm = config.arms[(position + round + fileIndex) % config.arms.length];
        const child = invoke(arm, ['--bench', file, '--iters', String(config.iters), '--warmup', String(config.warmup)],
          { type: 'run', round, position, file });
        if (!child) continue;
        try {
          const measurement = JSON.parse(child.stdout);
          if (measurement.arm !== arm.name || measurement.file !== file || measurement.iters !== config.iters
              || !Number.isSafeInteger(measurement.batch) || measurement.batch < 1 || measurement.batch > 2 ** 20
              || !Number.isInteger(Math.log2(measurement.batch))
              || !Number.isSafeInteger(measurement.bytes) || measurement.bytes < 0
              || !Number.isSafeInteger(measurement.bytes_consumed) || measurement.bytes_consumed < 0
              || measurement.bytes_consumed > measurement.bytes || typeof measurement.valid !== 'boolean'
              || !['ns_median', 'ns_min', 'ns_p90'].every(key => Number.isFinite(measurement[key]) && measurement[key] >= 0)
              || measurement.ns_min > measurement.ns_median || measurement.ns_median > measurement.ns_p90
              || (measurement.valid ? 'valid' : 'invalid') !== expectations.get(file)) {
            throw new Error('invalid measurement or changed validity');
          }
          const row = { ...child.base, ...measurement, stderr: child.stderr };
          results.push(row); emit(row);
        } catch (error) {
          const failure = { ...child.base, type: 'failure', error: String(error), stdout: child.stdout };
          failures.push(failure); emit(failure);
        }
      }
    }
  }
  const summaries = [];
  for (const file of config.inputs) {
    const groups = config.arms.map(arm => {
      const rows = results.filter(r => r.file === file && r.arm === arm.name);
      if (!rows.length) return null;
      return { arm: arm.name, file, bytes: rows[0].bytes, bytes_consumed: rows[0].bytes_consumed,
        valid: rows[0].valid, ns_median: median(rows.map(r => r.ns_median)),
        ns_min: Math.min(...rows.map(r => r.ns_min)), ns_p90: median(rows.map(r => r.ns_p90)), rounds: rows.length };
    }).filter(Boolean);
    const baseline = groups.find(r => r.arm === 'b-simdutf');
    for (const group of groups) {
      const row = { ...group, gb_per_second_on_bytes: group.ns_median > 0 ? group.bytes / group.ns_median : null,
        ns_ratio_to_b: baseline?.ns_median > 0 ? group.ns_median / baseline.ns_median : null };
      summaries.push(row); emit({ type: 'summary', ...row });
    }
  }
  const table = ['| Input | Arm | Median ns | GB/s (bytes) | ns / b | Consumed / bytes |',
    '|---|---|---:|---:|---:|---:|', ...summaries.map(r =>
      `| ${r.file.replaceAll('|', '\\|')} | ${r.arm} | ${r.ns_median} | ${r.gb_per_second_on_bytes?.toFixed(3) ?? 'n/a'} | ${r.ns_ratio_to_b?.toFixed(3) ?? 'n/a'} | ${r.bytes_consumed} / ${r.bytes} |`)];
  const summaryPath = config.out.replace(/\.jsonl$/, '') + '.summary.md';
  writeFileSync(summaryPath, `[observed] Unofficial local measurements from ${config.out}; load averages are recorded before each invocation.\n\n${table.join('\n')}\n`);
  emit({ type: 'complete', timestamp: new Date().toISOString(), failures, measurements: results.length });
  console.log(table.join('\n'));
  console.error(`JSONL: ${config.out}\nSummary: ${summaryPath}\nFailures: ${failures.length}`);
  if (failures.length) process.exitCode = 1;
}
main();
