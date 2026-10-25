// [inferred] Frozen ladder oracle comparison; dev by default or explicit test/cat inputs.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compare spans and end-to-end projection separately
import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

function expectedSpans(src, rows) {
  const offsets = [0];
  for (let i = 0; i < src.length; i += 1) if (src[i] === 10) offsets.push(i + 1);
  const refusals = { 'syntax-tab-indent': 1, 'syntax-bad-dedent': 2, 'syntax-bad-number': 3, 'syntax-bad-escape': 4, 'syntax-unterminated-string': 5, 'syntax-unterminated-template': 6, 'syntax-unexpected-char': 7 };
  const punct = ['==', '!=', '<=', '>=', '&&', '||', '=>', '(', ')', '{', '}', '[', ']', ',', ':', '?', '.', '=', '+', '-', '*', '/', '%', '<', '>', '!'];
  if (rows[0]?.error) {
    const last = rows.at(-1);
    const consumed = rows.length === 20 ? (offsets[last.line] ?? src.length) : src.length;
    return `ntok 0 nref ${rows.length} consumed ${consumed}\n${rows.map((r) => `ref ${refusals[r.error]} ${r.line} ${r.col}\n`).join('')}`;
  }
  const tokens = rows.map((r) => {
    const start = Math.min(src.length, (offsets[r.line - 1] ?? src.length) + r.col - 1);
    let kind;
    if (typeof r.token === 'string') kind = { newline: 6, indent: 7, dedent: 8, eof: 9 }[r.token];
    else if ('ident' in r.token) kind = 1;
    else if ('number' in r.token) kind = 2;
    else if ('str' in r.token) kind = src[start] === 35 ? 5 : 3;
    else if ('template' in r.token) kind = 4;
    else kind = 16 + punct.indexOf(r.token.punct);
    if (!kind) throw new Error(`unknown ladder token ${JSON.stringify(r)}`);
    return `${kind} ${start} ${start + r.end_col - r.col} ${r.line} ${r.col}\n`;
  });
  return `ntok ${tokens.length} nref 0 consumed ${src.length}\n${tokens.join('')}`;
}

function main() {
  const args = process.argv.slice(2);
  if (args.length < 2) throw new Error('usage: compare-ladder.mjs <arm-bin> <ladder-bin> [raw-dir] [--input FILE …]');
  const [arm, ladder] = args.slice(0, 2).map((p) => resolve(p));
  let corpus = fileURLToPath(new URL('./raw/', import.meta.url));
  let positionalCorpus = false;
  const inputs = [];
  for (let i = 2; i < args.length; i += 1) {
    if (args[i] === '--input') {
      if (!args[i + 1]) throw new Error('missing value for --input');
      inputs.push(resolve(args[++i]));
    } else if (!args[i].startsWith('--') && !positionalCorpus) {
      corpus = resolve(args[i]);
      positionalCorpus = true;
    } else throw new Error(`unexpected argument ${args[i]}`);
  }
  const dir = join(corpus, 'dev');
  const files = inputs.length ? inputs : readdirSync(dir, { withFileTypes: true }).filter((e) => e.isFile()).map((e) => join(dir, e.name)).sort();
  if (!files.length) throw new Error(`no dev corpus files in ${dir}`);
  let bad = 0;
  let accepted = 0;
  let refused = 0;
  for (const file of files) {
    const differences = [];
    const run = (bin, args) => execFileSync(bin, args, { maxBuffer: 256 * 1024 * 1024, stdio: ['ignore', 'pipe', 'pipe'] });
    try {
      const oracle = run(ladder, [file]);
      const rows = oracle.toString('utf8').trimEnd().split('\n').map(parseRow);
      if (rows[0]?.error) refused += 1; else accepted += 1;
      try {
        const spans = run(arm, ['--spans', file]).toString('utf8');
        if (spans !== expectedSpans(readFileSync(file), rows)) differences.push('span kinds/offsets/positions/refusals/consumed differ');
      } catch (e) { differences.push(`spans: ${e.message}`); }
      try {
        if (!run(arm, ['--project', file]).equals(oracle)) differences.push('project differs byte for byte from ladder JSONL');
      } catch (e) { differences.push(`project: ${e.message}`); }
    } catch (e) { differences.push(`ladder: ${e.message}`); }
    if (differences.length) { bad += 1; console.error(`${file}: ${differences.join('; ')}`); }
  }
  console.log(`${inputs.length ? 'inputs' : 'dev'}: ${files.length} files (${accepted} accepted, ${refused} refused), ${bad} disagreements (spans + byte-for-byte projection)`);
  if (bad) process.exitCode = 1;
}

// [observed] The incumbent prints an exponentless overflowing number as a bare
// `inf` (CONTRACT.md), which is not JSON; quote it so such rows still parse.
function parseRow(row) { return JSON.parse(row.replace(/\{"number":(-?)inf\}/g, '{"number":"$1inf"}')); }

try { main(); } catch (error) { console.error(error.message); process.exitCode = 1; }
