// [confirmed] ccheever, 2026-10-24: pin exact2; hash-sort paths, alternating dev/held-out.
// @ref LLP 0002.003#36-benchmark-discipline — held-out sources stay outside tuning/search
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const COMMIT = '82556569ec314649609cb093cfba68e086e3c852';
// [observed] The reference lexer refuses exactly these pinned files (bad escapes
// exact2 added after the ladder froze). Any refusal makes the whole result the
// refusal list, so a benchmark over a concatenation containing one times the
// refusal path; `*-accepted.cat` leaves them out.
const REFUSED = new Set(['semantics/corpus/routes/params.contract', 'semantics/corpus/text/template-escapes.contract']);
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

function main() {
  if (process.argv.length > 3) throw new Error('usage: node corpus.mjs [exact2-path]');
  const requested = process.argv[2] ?? process.env.EXACT2 ?? join(homedir(), 'projects/exact2');
  const exact2 = resolve(requested === '~' ? homedir() : requested.replace(/^~\//, `${homedir()}/`));
  const output = fileURLToPath(new URL('./raw/', import.meta.url));
  const git = (...args) => execFileSync('git', ['-C', exact2, ...args], { maxBuffer: 128 * 1024 * 1024 });
  const paths = git('ls-tree', '-r', '-z', '--name-only', COMMIT).toString('utf8')
    .split('\0').filter((path) => path.endsWith('.contract'))
    .map((path) => ({ path, hash: sha256(path) }))
    .sort((a, b) => a.hash < b.hash ? -1 : a.hash > b.hash ? 1 : Buffer.compare(Buffer.from(a.path), Buffer.from(b.path)));
  // [inferred] Read all pinned blobs before replacing generated output, so missing objects preserve it.
  const files = paths.map(({ path }, index) => ({
    path,
    split: index % 2 === 0 ? 'dev' : 'heldout',
    output: `${String(index).padStart(4, '0')}-${path.replaceAll('/', '__')}`,
    contents: git('show', `${COMMIT}:${path}`),
  }));
  const counts = { all: files.length, dev: 0, heldout: 0 };
  const bytes = { all: 0, dev: 0, heldout: 0 };
  const catBytes = { dev: 0, heldout: 0 };
  const cats = { dev: [], heldout: [] };
  const accepted = { dev: [], heldout: [] };
  const manifestFiles = [];
  rmSync(output, { recursive: true, force: true });
  for (const split of ['dev', 'heldout']) mkdirSync(join(output, split), { recursive: true });
  for (const file of files) {
    const { path, split, contents } = file;
    writeFileSync(join(output, split, file.output), contents);
    counts[split] += 1;
    bytes.all += contents.length;
    bytes[split] += contents.length;
    const parts = contents.at(-1) === 0x0a ? [contents] : [contents, Buffer.from('\n')];
    cats[split].push(...parts);
    if (!REFUSED.has(path)) accepted[split].push(...parts);
    for (const part of parts) catBytes[split] += part.length;
    manifestFiles.push({ path, sha256: sha256(contents), split, bytes: contents.length, output: `${split}/${file.output}` });
  }
  for (const split of ['dev', 'heldout']) {
    writeFileSync(join(output, `${split}.cat`), Buffer.concat(cats[split]));
    writeFileSync(join(output, `${split}-accepted.cat`), Buffer.concat(accepted[split]));
  }
  const manifest = { commit: COMMIT, counts, bytes, cat_bytes: catBytes, refused: [...REFUSED], files: manifestFiles };
  writeFileSync(join(output, 'manifest.json'), `${JSON.stringify(manifest, null, 2)}\n`);
  console.log(JSON.stringify({ commit: COMMIT, counts, bytes, cat_bytes: catBytes }));
}

main();
