import { brighten, first, memory, Row, total, Words } from './out/shop.mjs'

console.log(total([{ price: 2.5, qty: 2 }, { price: 1, qty: 3 }]))

const rows = Row.columns(1000)                  // the same list, as an array for each field. Both sides use these bytes
rows.price.fill(0.5), rows.qty.fill(2)
rows.price[7] = 9
console.log(total(rows), first(rows, { seen: (i, price) => price > 5 }))

const pixels = memory.array(Float32Array, 4).fill(1)
brighten(pixels, 1.5)                           // in place
console.log(pixels.join(' '))

const words = new Words()
for (const w of ['a', 'few', 'words']) words.add(w)
console.log(words.best())
words.end()                                     // or `using words = new Words()`
try { new Words().best() } catch (e) { console.log(`${e.name}: ${e.why}`) }
try { total([{ price: 1, qty: -1 }]) } catch (e) { console.log(e.message) }
