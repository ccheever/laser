// @ref LLP 0010#12-direction-panel--2026-11-09 — measurement before the prototype gate.
import { mkdirSync, writeFileSync, readFileSync, existsSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { createInflateRaw, inflateRawSync } from 'node:zlib';

async function main() {
  const external = resolve(process.argv[2] ?? '../_src/a0b');
  const product = external + '/exact2';
  const { createWorld } = await import(product + '/apps/excord/fixture/world.ts');
  const { createTranscriptWorld } = await import(product + '/apps/excord/fixture/transcript-world.ts');
  const { readyPayload, sizedReady } = await import(product + '/apps/excord/fixture/server.ts');
  // Node's encoder is also the gateway tests' createDeflate/default + Z_SYNC_FLUSH recipe.
  // Bun delegates compression differently; use Node for the frozen wire representation below.
  const rows: any[] = [];
  const dir = external + '/corpus';
  if (existsSync(dir)) throw new Error('Refusing to overwrite frozen corpus');
  mkdirSync(dir, { recursive: true });
  const specs = [
    ['parity', 'base', 11, 0], ['parity', 'ready1m', 13, 1048576], ['parity', 'ready3m', 17, 3145728],
    ['heldout', 'base', 23, 0], ['heldout', 'ready1m', 29, 1048576], ['heldout', 'ready3m', 31, 3145728],
  ] as const;
  const origin = 'https://fixture.invalid';
  for (const [split, kind, seed, size] of specs) {
    const connection = `${split}-${kind}`;
    const world = split === 'heldout' && kind === 'base' ? createTranscriptWorld(origin) : createWorld(seed, origin);
    const ready = size ? sizedReady(world, connection, 'wss://fixture.invalid', 1, size,
      split === 'parity' ? { roles: 32, channels: 24, overwrites: 8, dms: 40 } : { roles: 48, channels: 32, overwrites: 12, dms: 65 })
      : { op: 0, t: 'READY', s: 1, d: readyPayload(world, connection, 'wss://fixture.invalid') };
    const items: { cell: string; origin: string; payload: any }[] = [
      { cell: 'control', origin: 'gateway.test.ts:9 HELLO', payload: { op: 10, d: { heartbeat_interval: 41250 } } },
      { cell: kind === 'base' ? 'ready-base' : kind, origin: size ? 'fixture/server.ts:222 sizedReady' : 'fixture/server.ts:202 readyPayload', payload: ready },
    ];
    const messages = world.messages[world.generalChannelId];
    for (let i = 0; i < 12; i++) items.push({ cell: 'dispatch', origin: 'fixture/world.ts:createWorld messages; transcript-world.ts for heldout-base',
      payload: { op: 0, t: 'MESSAGE_CREATE', s: i + 2, d: messages[messages.length - 1 - i] } });
    // Explicit dictionary witness from gateway.test.ts:381–398; split has different text/count.
    for (let i = 0; i < 2; i++) items.push({ cell: 'dictionary-test', origin: 'gateway.test.ts:385–386, split-specific count/text',
      payload: { op: 0, t: 'MESSAGE_CREATE', s: i + 14, d: { content: (split === 'parity' ? 'repeat dictionary words 🦊 日本語 ' : 'heldout dictionary text 🐻 Ελληνικά ').repeat(split === 'parity' ? 1000 : 1100) } } });
    items.push({ cell: 'control', origin: 'gateway.test.ts:387 ACK', payload: { op: 11 } });
    for (let index = 0; index < items.length; index++) {
      const item = items[index], id = `${connection}-${String(index).padStart(2, '0')}`;
      const plain = Buffer.from(JSON.stringify(item.payload));
      writeFileSync(`${dir}/${id}.plain`, plain);
      rows.push({ id, connection, split, cell: item.cell, index, seed,
        origin: `exact2 main 0b5ce1a6909ea7453915f05d98b82fdc9c982a65 apps/excord/${item.origin}`,
        plain: `corpus/${id}.plain`, plain_bytes: plain.length,
        plain_sha256: createHash('sha256').update(plain).digest('hex') });
    }
  }
  writeFileSync(external + '/corpus-input.json', JSON.stringify(rows));
  // This is generation, never a timing. Node gives exactly the product test encoder.
  const child = Bun.spawnSync(['node', resolve(import.meta.dir, 'freeze.mjs'), external], { stdout: 'inherit', stderr: 'inherit' });
  if (child.exitCode) throw new Error('freeze failed');
}
await main();
