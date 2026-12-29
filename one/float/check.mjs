// The same operations as WebAssembly, against the reference as WebAssembly and, where JavaScript has the operation, against JavaScript.
import { readFileSync } from 'node:fs'
const [opsAt, refAt, listAt, pairs] = process.argv.slice(2)
const kinds = readFileSync(listAt, 'utf8').match(/b"(\w+)"/)[1]
const load = async (at) => (await WebAssembly.instantiate(readFileSync(at), { env: new Proxy({}, { get: (_, n) => () => { throw Error(`called ${String(n)}`) } }) })).instance.exports
const ops = await load(opsAt), ref = await load(refAt), N = 1024
const least = (x) => x
const js = [(x, y) => x + y, (x, y) => x - y, (x, y) => x * y, (x, y) => x / y, (x, y) => x % y, Math.min, Math.max, Math.floor, Math.ceil, Math.trunc, null, Math.sqrt, Math.abs, null, (x) => -x,
  (x, y) => x < y, (x, y) => x <= y, (x, y) => x === y, (x, y) => x !== y, (x, y) => Object.is(x, y), Number.isNaN, Number.isFinite]
ops.memory.grow(4)
const at = ops.memory.buffer.byteLength - 4 * 65536, mem = ops.memory.buffer
const [a, b, c, out] = [0, 1, 2, 3].map((k) => new BigUint64Array(mem, at + k * 8 * N, N)), stops = new Uint8Array(mem, at + 32 * N, N)
const [fa, fb, fo] = [a, b, out].map((x) => new Float64Array(mem, x.byteOffset, N))
const f = new Float64Array(1), u = new BigUint64Array(f.buffer), h = new Float32Array(1), w = new Uint32Array(h.buffer)
let s = 88172645463325252n
const M = (1n << 64n) - 1n
const next = () => { s ^= (s << 13n) & M; s ^= s >> 7n; s ^= (s << 17n) & M; return (s * 0x9e3779b97f4a7c15n) & M }
const odd = [0, 1, 0.5, 1.5, 2.5, 0.1, 255, 256, 2 ** 32 - 1, 2 ** 32, 2 ** 31, 2 ** 53 - 1, 2 ** 53, 2 ** 63, 2 ** 64, Number.MAX_VALUE, 5e-324, Infinity, NaN, 3.4028234663852886e38]
const wide = () => { const r = Number(next() >> 56n); if (r < 100) f[0] = odd[Number(next() >> 40n) % odd.length]; else if (r < 160) f[0] = Number(next() >> 50n) / 8; else u[0] = next(); if (r & 1) f[0] = -f[0]; return u[0] }
const half = () => { u[0] = wide(); h[0] = f[0]; return BigInt(w[0]) }
const word = () => (next() >> (next() >> 58n)) & M
const canon = 0x7ff8000000000000n
let wrong = 0, held = 0
for (let k = 0; k < kinds.length; k++) {
  let bad = 0
  for (let turn = 0; turn < pairs / N; turn++) {
    const make = { D: wide, S: half, W: word }[kinds[k]]
    for (let i = 0; i < N; i++) { a[i] = make(); b[i] = next() >> 61n ? make() : a[i]; c[i] = make() }
    ops['op' + k](a.byteOffset, N, b.byteOffset, N, c.byteOffset, N, out.byteOffset, N, stops.byteOffset, N)
    for (let i = 0; i < N; i++) {
      const p = ref.place(k, a[i], b[i], c[i]), v = new DataView(ref.memory.buffer), want = v.getBigUint64(p, true), stop = v.getUint8(p + 8)
      let fine = stop === stops[i] && (stop || want === out[i])
      if (js[k]) { held++; const x = js[k](fa[i], fb[i]); if (typeof x === 'boolean') fine &&= out[i] === BigInt(x); else { f[0] = x; fine &&= out[i] === (x !== x ? canon : u[0]) } }
      if (!fine && !bad++) console.log(`op${k} differs: ${a[i].toString(16)} ${b[i].toString(16)}: ${out[i].toString(16)} ${stops[i]}, but should be ${want.toString(16)} ${stop}`)
    }
  }
  if (bad) wrong++
}
console.log(`${kinds.length} operations as WebAssembly, ${pairs} each: ${wrong} differ. ${held} answers held against JavaScript's own`)
process.exit(wrong ? 1 : 0)
