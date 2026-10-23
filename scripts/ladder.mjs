#!/usr/bin/env node
// @ref LLP 0008#64-the-ledger-and-honest-cost-accounting — one JSON line per measurement, appended, never edited
// The improvement loop's measuring and summarizing script. Not a blocking check.
//
//   node scripts/ladder.mjs measure --rung 00 --arm laser --task construct \
//        [--runs 5] [--target native --emitter c] [--label key_encoder] -- <command...>
//       Runs the command N times under /usr/bin/time -l, appends wall_ms, cpu_ms,
//       peak_rss_bytes per run (and exit status) to ladder/<rung>/measures.jsonl.
//   node scripts/ladder.mjs record --rung 00 --arm laser --task construct \
//        --metric tokens_in --value 1234 --unit tokens [--trial 1] [--note ...]
//       Appends one measurement taken elsewhere (tokens, wall-clock to green, grades).
//   node scripts/ladder.mjs size --rung 00
//       Measures the size vector of this toolchain commit and appends it.
//   node scripts/ladder.mjs summary [--rung 00]
//       Prints medians per (rung, arm, task, label, metric) and Laser/incumbent ratios.
import { spawnSync, execSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { loadavg, hostname } from "node:os";

const args = process.argv.slice(2);
const cmd = args.shift();
const opts = {};
let rest = [];
for (let i = 0; i < args.length; i++) {
  if (args[i] === "--") { rest = args.slice(i + 1); break; }
  if (args[i].startsWith("--")) { opts[args[i].slice(2)] = args[i + 1]; i++; }
}

function toolchainCommit() {
  try { return execSync("git rev-parse --short=12 HEAD", { encoding: "utf8" }).trim(); } catch { return "unknown"; }
}
function ledgerPath(rung) {
  const dir = join("ladder", rung);
  if (!existsSync(dir)) mkdirSync(dir, { recursive: true });
  return join(dir, "measures.jsonl");
}
function append(rung, rows) {
  const path = ledgerPath(rung);
  for (const row of rows) appendFileSync(path, JSON.stringify(row) + "\n");
  return rows.length;
}
function base(extra) {
  return {
    rung: opts.rung, arm: opts.arm ?? null, language: opts.language ?? langFor(opts.arm),
    task: opts.task ?? "construct", label: opts.label ?? null, target: opts.target ?? null,
    emitter: opts.emitter ?? null, trial: opts.trial ? Number(opts.trial) : null,
    toolchain: toolchainCommit(), machine: hostname(), load_1m: Number(loadavg()[0].toFixed(1)),
    timestamp: new Date().toISOString(), ...extra,
  };
}
function langFor(arm) { return ({ laser: "laser", rust: "rust", zig: "zig", ts: "typescript" })[arm] ?? arm ?? null; }

function measure() {
  if (!opts.rung || rest.length === 0) die("measure needs --rung and a command after --");
  const runs = Number(opts.runs ?? 5);
  const rows = [];
  for (let run = 1; run <= runs; run++) {
    const t0 = process.hrtime.bigint();
    const r = spawnSync("/usr/bin/time", ["-l", ...rest], { encoding: "utf8", maxBuffer: 1 << 28 });
    const wall = Number(process.hrtime.bigint() - t0) / 1e6;
    const err = r.stderr ?? "";
    const num = (re) => { const m = err.match(re); return m ? Number(m[1]) : null; };
    const user = num(/([\d.]+)\s+user/), sys = num(/([\d.]+)\s+sys/);
    const rss = num(/(\d+)\s+maximum resident set size/);
    const common = { command: rest.join(" "), run, exit_status: r.status };
    rows.push(base({ ...common, metric: "wall_ms", value: Math.round(wall), unit: "ms" }));
    if (user !== null && sys !== null) rows.push(base({ ...common, metric: "cpu_ms", value: Math.round((user + sys) * 1000), unit: "ms" }));
    if (rss !== null) rows.push(base({ ...common, metric: "peak_rss_bytes", value: rss, unit: "bytes" }));
    if (r.status !== 0 && run === 1) process.stderr.write(`run 1 exited ${r.status}:\n${err.slice(0, 2000)}\n`);
  }
  const n = append(opts.rung, rows);
  const walls = rows.filter((r) => r.metric === "wall_ms").map((r) => r.value).sort((a, b) => a - b);
  console.log(`${n} measurements appended; wall_ms median ${walls[Math.floor(walls.length / 2)]} over ${runs} runs (load ${loadavg()[0].toFixed(1)})`);
}

function record() {
  if (!opts.rung || !opts.metric || opts.value === undefined) die("record needs --rung, --metric, --value");
  const value = opts.value === "unmeasured" ? null : Number(opts.value);
  const row = base({ metric: opts.metric, value, unit: opts.unit ?? null, note: opts.note ?? null,
    unmeasured: opts.value === "unmeasured" || undefined, inferred: opts.inferred === "true" || undefined });
  append(opts.rung, [row]);
  console.log(`recorded ${opts.metric}=${opts.value}`);
}

function walk(dir, pred, out = []) {
  for (const e of readdirSync(dir)) {
    const p = join(dir, e);
    if (statSync(p).isDirectory()) { if (e !== "target" && e !== "node_modules") walk(p, pred, out); }
    else if (pred(p)) out.push(p);
  }
  return out;
}
function size() {
  if (!opts.rung) die("size needs --rung");
  const rs = walk("crates", (p) => p.endsWith(".rs"));
  const compilerLines = rs.reduce((n, p) => n + readFileSync(p, "utf8").split("\n").length, 0);
  const codes = new Set();
  for (const p of rs) for (const m of readFileSync(p, "utf8").matchAll(/\bE_[A-Z][A-Z0-9_]+\b/g)) codes.add(m[0]);
  const prelude = readFileSync("std/prelude.lsr", "utf8");
  const preludeItems = (prelude.match(/^\s*(pub\s+)?(fn|enum|record|value|object|frozen|trait|type|impl|const)\b/gm) ?? []).length;
  const specs = ["llp/0001.002-fire-language.spec.md", "llp/0001.003-fire-toolchain.spec.md",
    "llp/0001.004-fire-targets-interop-and-migration.spec.md", "llp/0001.018-laser-v0-implementation.spec.md"];
  const specWords = specs.reduce((n, p) => n + readFileSync(p, "utf8").split(/\s+/).filter(Boolean).length, 0);
  // Grammar size proxy: variants of the `pub enum` declarations in the AST.
  let astVariants = 0, inEnum = false;
  for (const line of readFileSync("crates/laser-syntax/src/ast.rs", "utf8").split("\n")) {
    if (/^pub enum /.test(line)) { inEnum = true; continue; }
    if (inEnum && /^}/.test(line)) { inEnum = false; continue; }
    if (inEnum && /^\s{4}[A-Z]\w*\s*[,({]/.test(line)) astVariants++;
  }
  const rows = [
    ["compiler_lines", compilerLines, "lines"], ["diagnostic_codes", codes.size, "codes"],
    ["prelude_items", preludeItems, "items"], ["spec_words", specWords, "words"], ["ast_variants", astVariants, "variants"],
  ].map(([metric, value, unit]) => base({ arm: "laser", task: "size", metric, value, unit }));
  append(opts.rung, rows);
  for (const r of rows) console.log(`${r.metric}\t${r.value}`);
}

function median(xs) { const s = [...xs].sort((a, b) => a - b); return s.length ? s[Math.floor(s.length / 2)] : null; }
function summary() {
  if (!existsSync("ladder")) die("no ladder/ directory");
  const rungs = readdirSync("ladder").filter((d) => opts.rung ? d === opts.rung : true).sort();
  const rows = [];
  for (const r of rungs) {
    const p = join("ladder", r, "measures.jsonl");
    if (existsSync(p)) for (const line of readFileSync(p, "utf8").split("\n")) if (line.trim()) rows.push(JSON.parse(line));
  }
  const groups = new Map();
  for (const row of rows) {
    if (row.value === null) continue;
    const key = [row.rung, row.task, row.label ?? "", row.metric, row.target ?? "", row.emitter ?? "", row.arm].join("|");
    (groups.get(key) ?? groups.set(key, []).get(key)).push(row.value);
  }
  const byMetric = new Map();
  for (const [key, vals] of groups) {
    const [rung, task, label, metric, target, emitter, arm] = key.split("|");
    const mk = [rung, task, label, metric, target, emitter].join("|");
    (byMetric.get(mk) ?? byMetric.set(mk, new Map()).get(mk)).set(arm, { median: median(vals), n: vals.length, spread: Math.max(...vals) - Math.min(...vals) });
  }
  console.log("rung\ttask\tlabel\tmetric\ttarget\tarm\tmedian\tn\tspread\tratio_vs_best_incumbent");
  for (const [mk, arms] of [...byMetric].sort()) {
    const [rung, task, label, metric, target, emitter] = mk.split("|");
    const incumbents = [...arms].filter(([a]) => a !== "laser").map(([, v]) => v.median);
    const best = incumbents.length ? Math.min(...incumbents) : null;
    for (const [arm, v] of [...arms].sort()) {
      const ratio = arm === "laser" && best ? (v.median / best).toFixed(2) : "";
      console.log([rung, task, label, metric, target + (emitter ? "/" + emitter : ""), arm, v.median, v.n, v.spread, ratio].join("\t"));
    }
  }
}
function die(msg) { console.error(msg); process.exit(2); }

const run = { measure, record, size, summary }[cmd];
if (!run) die("usage: ladder.mjs measure|record|size|summary ...");
run();
