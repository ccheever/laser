# With JavaScript

[The guide](../README.md) comes first.

```text
use rows                                        // rows.ts will do: export interface Row { price: number; active: boolean }
sum Fault: Empty
pub fn best(rows: Row[]) -> f64 or Fault: …     // best([{ price: 1.5, active: true }])
pub fn brighten(edit pixels: f32[], by: f32): … // brighten(new Float32Array(9), 1.5)
record Words:                                   // const w = new Words(); w.add('few'); w.end()
	longest: text
pub fn add(edit w: Words, word: text): …
extern fn seen(i: u32) -> bool                  // first(rows, { seen: (i) => i > 5 }), if there is no .c beside this file
pub fn first(rows: Row[]) -> i32: …
```

```js
import { best, brighten, first, memory, Row, Words } from './out/shop.mjs'     // the same line in Ibex, Node, Bun and for a bundler
```

Write `pub fn` and build. A function doesn't have to know that JavaScript calls it. [examples/js](../examples/js/README.md) is a small program, and [LLP 0068.012](../../llp/0068.012-one-program-with-javascript.rfc.md) has every rule.

- **What fits goes in, and all else is a `TypeError`** that says where: `best: rows[3].price: expected a number, found 'a'`. Whole numbers are exact, `-0` isn't one, an `f32` is rounded. `u64` and `i64` are a `bigint`, `text` is a string, a sum is its name (`'Left'`) or, with parts, `{ is: 'Circle', r: 2 }`.
- **`or Fault` throws** an `Error` with `name: 'Fault'` and `why: 'Empty'`. A stop throws one that says `stopped: …` and the line.
- **`edit xs: T[]` changes a typed array in place.** What was written before a stop stays. An array that may change can't overlap another argument.
- **A record that a `pub fn` changes is a class**, and JavaScript holds it: `new Words()`, methods, `end()` or `using`. A stop in a method that changes it ends it. Without `end()` it ends some time after JavaScript has let go.
- **Columns are the fast way for many records:** `const rows = Row.columns(1000)`, then `rows.price[i] = …` and `best(rows)`. Both sides use the same bytes, and the function stays as it is. In Node, `memory.array(Float32Array, n)` does the same for a single list, until `memory.free` gives it back: from then on nothing may use it, nor a part of it. If you hand over the array itself, that is noticed. A part isn't. Any other typed array is copied there, because WebAssembly sees only its own memory.
- **A function that calls JavaScript gets copies** of all lists, so nothing can change under it.
- What can't go through isn't there: the build says which function and why, and so does the `.d.mts`.
