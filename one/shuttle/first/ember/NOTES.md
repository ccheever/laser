# Dye Shuttle in Laser

| | |
| --- | --- |
| `shuttle.lsr` | the implementation, all of it |
| `door.c` | the C signatures of `ds_set` and `ds_pull`, and a jump to `shuttle.lsr` |
| `sh build.sh` | the release build. It writes `shuttle.dylib` here, with the same bytes each time and in each folder, and what it is made of into `parts/` |
| `sh verify.sh` | the same build, and the check of the three guarantees, from nothing, in some 10 seconds |
| `python3 speed.py shuttle.dylib` | the benchmark |
| `python3 tests/model.py shuttle.dylib --big` | compares answers, output and state with a model in Python |
| `python3 tests/changes.py` | makes 66 small changes and looks what `verify.sh` says to each, in two minutes: 49 unsafe ones are refused, 17 harmless ones shown |
| `python3 tests/wrong.py` | makes 18 small changes to the answers and looks if `tests/model.py` notices |

`build.sh` keeps Laser's cache in `tmp/cache`, or where `LASER_CACHE` says. `LASER` can name another `laser.py`.

## What verify.sh establishes, and how

It ends with 0 only if every step below succeeds, and only then there is a `shuttle.dylib`. It begins without a cache, so
nothing is known from before, and it compares with no saved copy, so it works the same after a change. Each step asks for
what has to be there, so a tool that is missing, fails or says nothing is a no.

1. **Source.** `shuttle.lsr` declares nothing `extern` or `raw`, uses no other file, and has no `unset`, `wait`, `open` or
   `shared`. Those are what the prover would believe or not look at. `build --allow none` refuses foreign code too.
2. **Prover.** `laser.py stops shuttle.lsr --seconds 60` asks CBMC about each function by itself, for *any* state, input
   and length that it could be handed, reachable or not. It ends with 0 only if no index, piece, view, sum, change of size,
   `needs`, `gives` or `keep` can fail, every loop and circle of calls ends, and every question was answered in time.
3. **Build.** The same file, with every check left in, and each loop as it is written (`LASER_TURNS=1`), so nothing ships
   that the prover hasn't seen. The build fails if a `pub` function leads to memory from the system or to foreign code
   (`ships no memory, no extern`).
4. **Finished library.** By its machine code `ds_set` is `mov w2, w2` and a jump, and `ds_pull` `mov w2, w2`, `mov w4, w4`
   and a jump. In the header that Laser writes, the three functions take exactly 96 bytes to change, `const` bytes with
   their number, bytes to change with theirs, and a `uint16_t`. The library offers three functions, has no section for
   variables or for code that runs at the start, needs only libSystem, and takes from it only what a failed check would
   call (`abort`, `fprintf`, `fputc`, `stderr`). `memcpy`, `memmove`, `memset` and `bzero` are allowed too, as Clang may
   copy with them. Today it uses none of them.

**Memory.** Laser has no pointers. Memory is reached by an index, a piece or a view of `s`, `p`, `q` or a local value, and
each of those is a check. Step 2 shows that none can fail. `p` is lent without `edit`, so a write to it is refused. The only
storage beside that is the stack, at most 1 KB, with a copy of the state in `ds_dip`. There is no memory from the system,
and none that is read before it is written. A pot is a number up to 31 in every state that the calls leave behind, but
nothing counts on it: `& 31` and `& 15` stand at each such index.

**No stop.** A failed check calls `abort`. Step 2 shows that none can fail, so also no sum overflows: the lengths are added
in 64 bits, at most 65,535 numbers of 32 bits. The only divisions are by 3 and 9, and no memory could run out.

**An end.** No function calls itself, and there is no `while`. All loops go once over a range or a piece:

| | turns |
| --- | --- |
| `behind` | the hop count: one byte, so at most 255 for any state, and 7 in one that `ds_set` made |
| `wrong_setting`, `set_door` | n / 3, at most 715,827,882 |
| `wrong_strip`, `pull_door` | k, at most 65,535 |
| `print` | the bytes of one strip, and of all strips together at most cap |
| `ds_dip` | 16 |

If the prover were wrong after all, a wrong index would stop the process and not touch foreign memory, as all checks ship.

## The C boundary: what rests on an argument by hand

These three lines of `shuttle.lsr`, and nothing else in it:

```
pub fn set_door(edit s: u8[96], p: u8[]) -> i32:
pub fn pull_door(edit s: u8[96], p: u8[], edit q: u8[]) -> i32:
pub fn ds_dip(edit s: u8[96], mask: u16) -> i32:
```

* They say that there are 96 bytes at `s` to read and write, `n` at `p` to read, and `cap` at `q` to read and write.
  SPEC.md says the same: "its own 96 readable and writable bytes at s", "p supplies n readable bytes and q supplies cap
  readable and writable bytes", all of it initialized, contiguous and live. All parts are single bytes, so "aligned to one
  byte" is enough, and any value of a byte is a good one.
* The prover takes it that nobody else changes them during a call: "One thread makes all calls", "No outside access".
* In front of each of the three, Laser puts code of its own that can stop the process. It compares addresses and lengths,
  reads no memory and has no loop. It stops at a null `s`, or a null `p` or `q` that isn't empty ("Only a zero-length p or q
  may be null"), at a length above 2,147,483,647 (that is the largest there is), and if `s`, `p` and `q` have a byte in
  common ("pairwise disjoint"). Adjacent ones pass, and an empty one isn't compared, so it may point to any live byte.

The two lines of code in `door.c` need no such argument, because step 4 reads what became of them: they touch no memory,
can't fail, and end. That `mov w2, w2` clears the upper half of `x2` is how Arm64 works.

## What is trusted

Laser (`r/`, as it came) with its translation to C, CBMC 6.11.0 (from Kani 0.68.0, which Laser finds by itself), Apple Clang
21.0.0 and ld 27200 (Xcode 27.3), `nm`, `otool`, `size`, `sh`, `sed`, `grep`, `awk`, `sort`, Python 3.9.6, and macOS 27.3.1 on
Arm64 with enough stack. A caller that breaks its contract is excluded. `verify.sh` says nothing about right answers or speed.

A limit: the prover may give up on a harmless change that needs a new `keep`, `gives` or `needs`. Then the answer is no.

## Right answers and speed

`tests/model.py` has made 1.8 million calls to this library, in long sequences on printers that take turns. All eight errors, sums that are
small again in 32 bits, 65,535 strips, null and empty pointers, neighbors without a gap, and inputs of 2 GiB are among
them. `s`, `p` and `q` often lie right beside a page that nobody may touch, and after each call every byte around them is compared.
The worked calls of SPEC.md are there too. Of the 18 in `tests/wrong.py` it notices 17, and the other one gives the same answers.

In five runs of `speed.py` on an Apple M5 Ultra that was busy with other work, bulk had 140 to 142 % of the rate of C, and
mixed 98 to 136 %. The gain is in `print`: with the complement of the tint each byte waits for two instructions and not for three.

## Decisions, and what the guide doesn't say

* **Lengths.** LASER.md says that a length arrives as a `uint32_t`. Laser's header has `size_t`, and the library looks at all
  64 bits. In the C ABI of Arm64 the upper half of a register with a `uint32_t` is undefined, and Clang does leave junk there, as
  in `ds_set(s, p, (uint32_t)x)` with an `x` of 64 bits. Without `door.c` such a legal call stopped the process. The guide has no
  way to say `uint32_t`. `tests/model.py` puts junk there in most calls.
* `ds_dip` looks only at the lowest 16 bits of its register.
* The guide doesn't say if an empty piece that lies in another one counts as an overlap. It doesn't: the machine code skips
  it, and the tests call it so.
* `stops` ends with 0 also if a function asks for memory, which could run out, or reads `unset` memory. So `verify.sh` has rules
  of its own for both.
* SPEC.md leaves nothing else open that I found. If several things are wrong, its order decides: the errors of the first
  wrong strip come before -8, which needs all lengths.
