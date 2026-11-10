import { readFileSync, writeFileSync } from 'node:fs';
import { createDeflate, constants, inflateRawSync } from 'node:zlib';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';

const root = resolve(process.argv[2]);
const rows = JSON.parse(readFileSync(root + '/corpus-input.json'));
const sha = b => createHash('sha256').update(b).digest('hex');
for (const connection of [...new Set(rows.map(r => r.connection))]) {
  const encoder = createDeflate();
  let chunks = [];
  encoder.on('data', b => chunks.push(b));
  for (const row of rows.filter(r => r.connection === connection)) {
    chunks = [];
    encoder.write(readFileSync(root + '/' + row.plain));
    await new Promise((ok, fail) => encoder.flush(constants.Z_SYNC_FLUSH, e => e ? fail(e) : ok()));
    const wire = Buffer.concat(chunks);
    if (wire.subarray(-4).toString('hex') !== '0000ffff') throw new Error('not sync flushed');
    row.wire = `corpus/${row.id}.wire`;
    row.wire_bytes = wire.length; row.wire_sha256 = sha(wire);
    writeFileSync(root + '/' + row.wire, wire);
    const rawFinal = Buffer.concat([row.index === 0 ? wire.subarray(2) : wire, Buffer.from([1,0,0,255,255])]);
    row.independent = false;
    try {
      const out = inflateRawSync(rawFinal);
      if (out.equals(readFileSync(root + '/' + row.plain))) {
        row.independent = true; row.diagnostic = `corpus/${row.id}.diagnostic`;
        row.diagnostic_sha256 = sha(rawFinal); writeFileSync(root + '/' + row.diagnostic, rawFinal);
      }
    } catch { /* invalid distance proves this packet needs prior output */ }
  }
  encoder.destroy();
}
const manifest = rows.map(r => JSON.stringify(r)).join('\n') + '\n';
const here = new URL('./recorded/', import.meta.url);
writeFileSync(new URL('corpus.jsonl', here), manifest);
writeFileSync(new URL('freeze.json', here), JSON.stringify({ frozen_utc: new Date().toISOString(),
  product_commit: execFileSync('git', ['-C', root + '/exact2', 'rev-parse', 'HEAD'], { encoding:'utf8' }).trim(),
  manifest_sha256: sha(manifest), encoder: 'Node createDeflate default; Z_SYNC_FLUSH once per JSON message; no finish',
  node: process.version, zlib: process.versions.zlib, connections: 6, messages: rows.length,
  split_rule: 'Declared connection recipes/seeds before compression or timing; same fixture generators across splits, heldout-base uses transcript world' }, null, 2) + '\n');
console.log('Frozen', rows.length, 'messages;', rows.filter(r => !r.independent).length, 'require carried history');
