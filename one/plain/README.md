# Plain code in Laser S against plain Rust

2026-12-22, by an agent that knew only `r/README.md`. Twelve programs, each written twice in the obvious way and frozen before the first time was taken (`s/`, `rust/`).
`sh run.sh FOLDER` builds, compares the answers and races. Both sides gave the same answers in 480,014 calls, 87,848 of them with bad input, and both stop for the two false asserts.

**Since then**, on 2026-12-23, the same twelve take 0.89 to 0.93 of Rust's time (geometric mean in each of six layouts), and only `table` is more than 5% slower, at 1.07.
The compiler changed, not the programs: [LLP 0068.007](../../llp/0068.007-plain-code-is-fast.rfc.md) has the numbers. What follows is from the first day.

Untuned Laser S takes about 4% longer than Rust and 10% longer than Rust with overflow checks (geometric means of the six further races). Five programs are more than 5% slower than Rust.

| program | S / Rust | S / Rust with checks | Rust copy / Rust | six more races: S / Rust | tokens S, Rust | checks that may fail | functions that fail no check |
| --- | --- | --- | --- | --- | --- | --- | --- |
| sum | 1.00 (1.00-1.00) | 1.00 (1.00-1.01) | 1.00 (1.00-1.00) | 1.00-1.00 | 42, 41 | 0 | 1 of 1 |
| **search** | **1.26** (1.26-1.27) | 1.25 (1.24-1.25) | 1.01 (1.00-1.02) | 1.26-1.27 | 136, 154 | 2 | 0 of 2 |
| hash | 1.00 (1.00-1.00) | 1.00 (1.00-1.00) | 1.00 (1.00-1.00) | 1.00-1.00 | 46, 47 | 0 | 1 of 1 |
| sort | 1.04 (1.03-1.04) | 1.03 (1.03-1.03) | 1.00 (0.99-1.00) | 1.03-1.04 | 139, 143 | 8 | 0 of 1 |
| varint | 0.73 (0.60-0.75) | 1.17 (1.08-1.41) | 0.98 (0.96-1.03) | 0.60-0.67 | 142, 196 | 3 | 1 of 2 |
| **table** | **1.16** (1.13-1.20) | 1.17 (1.15-1.20) | 1.01 (1.00-1.03) | 1.14-1.19 | 487, 527 | 10 | 2 of 7 |
| utf8 | 1.01 (0.90-1.10) | 0.98 (0.84-1.09) | 1.01 (0.89-1.15) | 0.98-1.11 | 268, 312 | 0 | 2 of 2 |
| **base64** | **1.11** (1.11-1.13) | 1.26 (1.25-1.27) | 1.00 (0.99-1.01) | 1.11-1.13 | 299, 391 | 9 | 1 of 2 |
| sieve | 1.02 (1.01-1.02) | 1.02 (1.02-1.03) | 1.00 (0.99-1.00) | 1.02-1.03 | 119, 130 | 2 | 0 of 1 |
| tree | 0.95 (0.88-1.15) | 0.83 (0.78-0.97) | 1.03 (0.91-1.07) | 0.91-1.15 | 260, 327 | 4 | 1 of 3 |
| **lz** | **1.33** (1.25-1.44) | 1.42 (1.29-1.59) | 1.12 (1.01-1.23) | 1.32-1.42 | 229, 306 | 2 | 1 of 2 |
| **split** | **1.22** (1.01-1.32) | 1.13 (1.06-1.19) | 1.01 (0.82-1.05) | 1.03-1.16 | 117, 167 | 1 | 3 of 4 |

- Medians of 21 paired rounds of 12 ms or more, 95% bootstrap intervals, processor time of the thread (`rounds/race.csv`, wall time is in there too). Load was 35 to 38. All twelve take 13 seconds.
- **The time of varint, utf8, tree, lz and split depends on where the code lies in memory.** The same C, only aligned otherwise, moves utf8 from 1.0-1.3 to 0.7-0.8. So the noise control is a second copy of the Rust library, and there are six more races. Read these five as ±15% at best.
- Three earlier races are kept: two with a load near 100, and one where the noise control was the same copy and so looked too good. A last one, by `run.sh`, had lz at 1.20 with the Rust copy at 0.85.
- Tokens are words and punctuation marks without comments, because `tiktoken` is not here. All twelve: 2,300 and 2,771 (17% fewer). The doors for C take 240 more in S and 1,254 in Rust.
- `--many-turns`, a flag that is gone now, changed nothing: no loop here fits it.

## Why five are slower

Found with `show` and `otool`, the counters of the processor (`counts.csv`), and by changing one thing in the generated C (`why/variants.py`).

- **search: one check that stayed.** `from + (to - from) / 2` is `adds w15, w12, w15, lsr #1` and `b.hs`. Without them in the machine code it is 20% faster and level with Rust. Rust with checks has none there, because it counts in 64 bits. With `u32` indexes Rust keeps the same two instructions.
- **base64: checks that stayed.** A turn has 51 instructions against 46, and 41 in Rust with checks, at nearly 10 per cycle, so each one costs. `i + 2` and `at += 4` are checked for overflow, and each index again. If C is told that no array has more than 2^31 elements, compares an index in its own width and sees `a - b` as `if (a < b)`, it takes 0.90 of Rust's time.
- **lz: the generated C.** `out[at + k - back]` checks the subtraction with `__builtin_sub_overflow` in every turn (`subs`, `b.lo`), and Clang makes no vectors. Rust copies 16 bytes at a time when `back` is 16 or more. With `if (a < b)` instead, Clang does that too and is 14 to 16% faster. With that, `memcpy` for `memmove` and the narrower index compare it is still at about 1.17, and I can't explain that.
- **table: the generated C, and a missing word.** Half of it is `for _ in 0..<n: slots.add(empty)`, 14 instructions a slot against 5, because a list can't be made with n zeros. The other half is `ix`, which compares in 64 bits, so each probe works out the address twice (`umaddl`, `umull`). With both changed: 0.98 of Rust. Clang also moves pieces of these loops into `OUTLINED_FUNCTION_…` calls, which costs 4%.
- **split: no reason in the code.** Same instructions, same count, no check for each byte. Aligned to 64 bytes it takes 0.94-0.98 of Rust's time.
- varint against Rust *with checks*: each byte is compared with the end three times (32 bits, 64 bits, overflow), and once in Rust. Plain Rust is slow because it does not unroll the loop.

## Building all twelve

| | processor time, median of 5 | written | library |
| --- | --- | --- | --- |
| Laser S | 0.298 s, of which Clang about 0.18 | 130 KB | 39 KB |
| Rust | 0.294 s | 436 KB | 416 KB, most of it the standard library |
| Rust with checks | 0.292 s | 437 KB | 417 KB |

Written is the sum of the largest size of each file in the temporary and the output folder. `stops` takes 1.1 s for all, and 13 of 28 functions fail no check. I wrote no `needs`, `gives` or `keep`.

## What a first reader stumbled over

Eleven of the twelve compiled at once, but only after about 30 small probes for what the guide leaves out. All were right when they first ran. `show --ran` and `ask` without any law are excellent.

**Looks like a bug**
1. `stops` says how much stack a function takes *at most*, and that is wrong if it calls itself. For `pub fn chain(edit xs: u32[], from: u32) -> u32:` with `if from >= xs.len: return 0`, `let a = chain(edit xs, from + 1)`, `xs[from] = a`, `return a *% 3 +% xs[from / 2]` it says 47 KB, and a million elements end in a segmentation fault. It does list *does not end*. It says 47 KB for `sort` too.
2. C gets the position of a case and not its number. `sum Fault: Missing = 4096, Full` with `pub fn f() -> Fault: return Fault.Missing` gives C a 0, and a `pub fn g(x: Fault)` stops when C hands it 4096. The guide doesn't say so. `u32(why)` gives 4096.
3. `build no_such.lsrr -o x.c` ends in a Python traceback (`IndexError`). An output folder that does not exist gives *the C compiler does not like what Laser R wrote*.
4. `show --many-turns`, now `show`, says of `hash`: *nothing in it can stop, so C makes vectors of it by itself*. It has none, and can't.

**Missing in the guide**
- How to `match` something that can fail. It is `Fine(x)` and `Failed(why)`; I guessed 25 names. The message, *u32 or Fault has no Short, or it is here twice*, should name the two.
- `u64(x)` and `u32(x)` turn one word into another. I tried `x as u64` first: *u32 has 4 bytes, and u64 has 8*. Also that a shift takes a `u32`.
- What C sees: an array is a pointer and a `u32` length, `end_list_Range` ends a bare list, and no `pub` function can give back `T or Fault` or a list.
- `else if`, the order of operators (`a & b == 0` is `(a & b) == 0`), what type `var n = 0` has, that `for x in xs` does not exist, and how to swap or fill.
- *No hidden gaps* holds only for records of words. They are packed (`u64, u8` has 9 bytes), and with a `bool` they have gaps and no size.
- All files share one set of names, so two files can't both have a `Fault`.

**Messages that misled**: *wanted u32, found u64* without a column, for `1 << (m % 64)`. *C can only be given a word*, about a result. *A table of u8[] needs a value that is known now*, when it wanted `u8[64]`. *expected the end of the line, found 'x'* for `elif`, and *expected ..<, found ':'* for `for x in xs`.
**More than two tries**: the `match`, the sieve (`as u64`, then the shift), and a table as a constant.

## Not done

No profile-guided or `target-cpu=native` builds and no other processor. The rest of lz is unexplained. Writes outside the two folders were not looked for. After the programs were written I read `rt.h` and part of `lists.h`, which every generated C file includes, to explain the slow ones. I had seen a few lines of `rt.h` before that by accident.
