# Notes

## What the specification leaves open, and what I decided

- Numbers in answers have no zeros in front: `buy 007 a 1 1` gives `ok 7`.
- `leave` with a name that was never used is no error, but `left NAME 0`.
- `now` is an accepted order like any other: its id is used from then on, also if nothing was traded, and its owner is known.
- If the whole answer has more than 4294967295 bytes, `run` gives 4294967295.
- If the answer doesn't fit, `out` may hold its beginning. If it fits, the bytes behind it stay as they were.
- "No command may take time that grows with all orders" is meant on average: a full table moves to one of four times its size. The table of ids begins with the size that the length of the text suggests, so it seldom moves.
- An `out_len` from 2^31 on, and buffers that overlap, stop the program at S's door. If there is no memory left, it stops as well.

## What took more than one attempt

- **A wrong number without a word:** `p.small = few(x) else: 8` and below it `p.large = much(x) else: 7` in one block, the form that the guide shows, share one variable of the first one's type, here a `u8` beside a `u64`. 1001 arrives as 233, in `build` and in `ask`. If one of them is a record, it's "the C compiler does not like what Laser S wrote". `let a = few(x) else: 8` and then `p.small = a` is right.
- `'buy'` has its first letter highest, and bytes that are seen `as u64` have it lowest. The guide only says "a number made of single bytes". A zero byte in front doesn't show in such a number either, so `\0buy` was taken for `buy` until a random test found it.
- `return u32(n) else: return Wrong.Number` is refused. It takes `let small = u32(n) else: …` and then `return small`.
- An `else:` with more than one line below it can't give a value, only leave. So what takes two lines to compute there needs a function of its own.
- A piece of a constant length, `edit line = xs[0..+128]`, isn't taken for an `edit line: u8[128]` before it says `as u8[128]`.
- Two functions with the same name and different records can't be in one file, although `x.put()` reads as if the record decided.
- The amount of a shift has to be a `u32`: `u64(1) << (x & 63)` is refused for a `u64`. Only the message says so.
- `Map` with a key of two `u64` took some 240 instructions for its hash alone, so there is a small table of my own.
- A call for a rare case in a small function made it save six registers each time, until the call was the last thing it did there. `show` told me.
- What made it fast took many attempts, and the guide doesn't lead there: `soon` for 32 lines ahead takes 38 % of the time away, tables that begin large enough 8 %, and records that don't lie across two cache lines 4 %.

## Messages that were hard to understand

- "expected the end of the line, found 'PART'" for a `const` inside a function, and the same for an `inline fn`. That both only stand at the top is neither there nor in the guide.
- "expected the end of the line, found 'or'" for a record with a field `u32 or Wrong`.
- "expected the end of the line, found 'else'. … write `let _ = … else: …`" for the `return` above. The advice drops the value that I wanted.
- "line is u8[128], not u8[]" for the piece above says it the wrong way round, and doesn't name `as`.
- "an element is only lent, so nothing can keep it" for `for s in ["0", "7"]:`.
- "for `..` write `..<`" for `use ../v3/market`. The point is that `use` takes no path.
- "C has no size that a file could rely on" for `size(C)` of a sum. I had only wanted to know how long it is.

## What I looked for and didn't find

- Numbers of 128 bits. CASH is made of two words by hand.
- A `pub fn` with `uint32_t` lengths, as the specification has them. The door takes `size_t` and looks at all 64 bits, so it stops if a caller leaves something in the upper half of a register, which C allows for a `uint32_t` on Arm64. Compilers rarely do.
- A way to see jumps that were guessed wrong, and loads that waited for memory. `show --ran` counts instructions and `where` shows time by line, and both were good, but these two were what mattered.
- A way for functions to share the beginning and the end of a line in `leave`, `say_best` and `say_owner`: no function gives back a loan.
- Vectors of more than 512 bits, and `[value; n]` for an array that isn't zeros.
- What `room` costs, and whether what it asks for is touched.
- A way to read a file. My tests come in from C and Python.

## Tried, and not worth it

- Levels that know their neighbours: `depth` is quicker, but a new price has to find them, and with another price for each order all took 60 % longer.
- 16 or 64 lines ahead are as good as 32. Hints for a third step, to levels and to the neighbours in a row, win nothing.
- Rows without the copy in `append` and `unlink` are easier to read and 2 % slower.

## Tests

- `tests/run.sh [SECONDS]` builds the library, and a second one with tiny tables, and compares both with two models in Python: random texts, and short texts that are cut at each byte, at the edge of memory that can't be read.
- `tests/time.sh TIMES [LIBRARY…]` measures ten texts with a million commands, here 35 to 100 ns for each command.
- `sums.py` and `limit.c` in there test sums beyond 10^16 and texts of 2^31 - 1 bytes. They take minutes and up to 10 GB, so `run.sh` leaves them out.
