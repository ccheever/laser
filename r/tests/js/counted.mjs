import { all_of_it as f } from "./out/counted.mjs"
// all_of_it of counted.lsrr against the same in JavaScript. See `counted_in_js` in test.py.
let bad = 0
for (let t = 0; t < 20000; t++) {
  const x = Math.random() * 4294967295 >>> 0, y = Uint8Array.from({ length: 16 }, () => Math.random() < .2 ? 1 : 0)
  // a = x, b = 7, changed places: a = 7, b = x. mixed gives b, which is x, and then b = c = x
  const a = y.indexOf(1), b = y.lastIndexOf(1)
  const want = (x + x + 1 + [2, 4, 6][x % 3] + [2, 4][x & 1] + (a < 0 ? 16 : a) * 100 + (b < 0 ? 16 : b)) >>> 0
  if (f(x, y) !== want) bad++
}
if (bad) console.error(`${bad} of 20000 calls differ`)
