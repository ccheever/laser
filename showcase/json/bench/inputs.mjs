// [inferred] Fixed membership before measurements; held-out content never drives tuning.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const here = dirname(fileURLToPath(import.meta.url));
const raw = join(here, 'raw');
const supplied = join(raw, 'supplied');
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const archive = join(supplied, 'simdjson-data-4197c425.tgz');
const expected = 'e814e65fab791beff196210b4fed47f95afd1c7f1ccb8d14427ac008f403f0f0';
if (digest(readFileSync(archive)) !== expected) throw Error('dataset SHA-256 mismatch');
const generated = join(raw, 'generated');
mkdirSync(generated, { recursive: true });
// Extract the verified archive, rather than trusting the supplied extracted directory.
const upstream = join(generated, 'upstream');
mkdirSync(upstream, { recursive: true });
execFileSync('tar', ['-xzf', archive, '-C', upstream, '--strip-components=1']);
const parity = new Set(['twitter.json', 'citm_catalog.json', 'canada.json', 'gsoc-2018.json',
  'github_events.json', 'mesh.json', 'numbers.json', 'update-center.json', 'marine_ik.json', 'instruments.json']);
function files(dir) {
  return readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name, 'en'))
    .flatMap(entry => entry.isDirectory() ? files(join(dir, entry.name)) : [join(dir, entry.name)]);
}
const entries = [];
for (const path of files(join(upstream, 'jsonexamples')).filter(p => p.endsWith('.json') || p.endsWith('.ndjson'))) {
  const name = relative(join(upstream, 'jsonexamples'), path);
  entries.push({ set: parity.has(name) ? 'parity' : 'heldout', name: `jsonexamples/${name}`, path });
}
for (const path of files(join(upstream, 'jsonchecker')).filter(p => p.endsWith('.json') || p.endsWith('.ndjson'))) {
  entries.push({ set: 'conformance', name: `jsonchecker/${relative(join(upstream, 'jsonchecker'), path)}`, path });
}
for (const name of parity) {
  if (!entries.some(e => e.set === 'parity' && e.name === `jsonexamples/${name}`)) throw Error(`missing ${name}`);
}
for (const entry of entries) {
  const bytes = readFileSync(entry.path);
  entry.bytes = bytes.length;
  entry.sha256 = digest(bytes);
  entry.path = resolve(entry.path);
}
const manifest = { schema: 1, dataset_commit: '4197c425e857f0ec38e89822fdd0bd9ea21f4daf',
  dataset_archive_sha256: expected, selection: 'ten named parity files; every other corpus file held out', entries };
writeFileSync(join(generated, 'manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
for (const set of ['parity', 'heldout', 'conformance', 'all']) {
  const selected = entries.filter(e => set === 'all' || e.set === set);
  writeFileSync(join(generated, `${set}.txt`), selected.map(e => e.path).join('\n') + '\n');
}
console.log(JSON.stringify({ manifest: join(generated, 'manifest.json'),
  counts: Object.fromEntries(['parity', 'heldout', 'conformance'].map(s => [s, entries.filter(e => e.set === s).length])) }));
