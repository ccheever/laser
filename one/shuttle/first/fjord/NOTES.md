# Dye Shuttle

| | |
| --- | --- |
| `shuttle.lsr` | all of SPEC.md, in Laser |
| `boundary.c` | three lines of C that hand a call on to it |
| `sh build.sh` | the release build, makes `shuttle.dylib` here. The same source gives the same bytes in any folder |
| `sh verify.sh` | builds with `build.sh` from nothing, checks, and only then puts `shuttle.dylib` here. 10 to 20 seconds |
| `python3 speed.py ./shuttle.dylib` | the benchmark |
| `tests/` | not part of the proof: what I tried, [below](#tests) |

Both scripts take the compiler from `r/laser.py`, `../r/laser.py` or `$LASER`, and need no network. Used here: Laser as
in `r/`, its prover CBMC 6.11.0, Python 3.9.6, Apple clang 21.0.0 (Xcode 27.3) with its `nm` and `otool`, macOS 27.3.1
on Arm64.

## What verify.sh shows

It ends with 0 only if each of these steps does. Nothing from an earlier run is used, a tool that is missing or fails
ends it, and after a failure there is no `shuttle.dylib`.

* **`laser.py stops shuttle.lsr`** asks the prover about each of the 9 functions, for inputs of every length and *any* 96
  bytes as the state, so for every history. It ends with 0 only if no index, piece, sum, conversion, `needs`, `gives`
  or `keep` can fail, every loop and call ends, and no question was left out or ran out of time.
* **`build.sh`** makes the library from the same file. `--allow none` refuses C, instructions by hand and devices in it,
  and `ships no memory, no extern` refuses a function that asks for memory. All checks stay in what ships.
* **The script at the end** looks at what is between the two and C. It reads the header that Laser wrote: no function may
  take more for granted than SPEC.md gives (96 bytes at `s`, a `p` that is only read). It reads `boundary.c`: nothing but
  functions that hand on their own parameters in their order. And it reads the finished library: it calls only
  `fprintf`, `fputc`, `abort` and `stderr`, which a failed check needs, gives C three names, and has no segment
  that can be written, so no global variables. The stack has to have a bound of 16 KB or less. It is 1 KB.

So the three properties follow like this.

1. **Memory.** Laser has no pointers. All access is through `s`, `p`, `q` and local records, by an index or a piece, and
   each of these is a check that is shown to hold. `p` is lent without `edit`, so nothing can write to it.
   No index is taken on trust from the state: `pot_of` brings any byte below 32, and in a state that `ds_set` made that
   changes nothing. Tags, shuttles and pool ranges are shown for all records with `gives each …` by the two
   functions that look at them first.
2. **No stop.** A program in Laser only stops where a check fails, or for want of memory. No check can fail, and none is
   asked for. The checks in front of the three `pub` functions are the exception, see below.
3. **An end.** No function calls itself, and there is no `while`. Each `for` goes over a list or a range:

| Loop | Turns |
| --- | --- |
| `check_settings`, `shuttle_set` | n / 3 |
| `check_strips`, `shuttle_pull` | k, at most 65,535 |
| `print` | the length of the strip, in one call at most `cap` together |
| `moved` | the hop count, at most 7, and 255 for any byte |
| `shuttle_dip` | 16 |

One `else` in `shuttle_pull` is never taken: the lengths up to there are at most their sum, which is at most `cap`. The
prover isn't told so, and needn't be: with the `else` the line is safe either way.

## The lines at the C boundary

These six lines rest on SPEC.md and not on a proof. There are no others, and none in the algorithm.

* `ds_set`, `ds_pull` and `ds_dip` in `boundary.c`. C makes a `size_t` of each `uint32_t` and hands on the rest as it is.
* The heads of `shuttle_set`, `shuttle_pull` and `shuttle_dip` in `shuttle.lsr`. `edit s: u8[96]` believes that there are
  96 bytes to read and write, `p: u8[]` that n can be read, `edit q: u8[]` that cap can be read and written. That is
  *Each printer has its own 96 readable and writable bytes* and *p supplies n readable bytes and q supplies cap
  readable and writable bytes*. That nobody else touches them meanwhile is *No outside access during a call*.

In front of these three heads Laser puts checks of its own, and there the library stops with a message:

| It stops at | SPEC.md |
| --- | --- |
| `s` null | *has its own 96 bytes at s* |
| `p` or `q` null with a length above zero | *Only a zero-length p or q may be null* |
| a length above 2,147,483,647 | *Each length is in 0 through 2,147,483,647* |
| two of them overlap | *pairwise disjoint*. Neighbors pass, and an empty piece overlaps nothing, wherever it points |

So no call that SPEC.md allows gets there. I read these checks in the machine code of the library, and `tests/calls.c`
tries them.

## Trusted

The caller keeps the contract. Laser's compiler (also where it does many turns of a loop at once, `_own_…` in `nm`), its
prover, Clang, the linker, `nm`, `otool`, Python and the platform do what they say. There is room for 1 KB of stack. No
`extern`, no `raw`, no option that leaves out a check.

Not shown, only tested: that the answers are those of SPEC.md.

## Decisions

* The upper half of the register that holds a `uint32_t` is ignored, as the C ABI leaves it open.
* A printer whose 96 bytes did not come from these calls is still safe: a pot counts modulo 32, a hop count as it is.
* On an error nothing is written, also not to `q`.
* A caller who breaks the contract in a way that the library sees is stopped with a message.
* `print` keeps the complement of the tint. That is the same for each byte (law `prints_as_specified`), and
  saves one of three dependent steps.

## What the guide doesn't say

* `LASER.md` says that a length arrives as a `uint32_t`. It is a `size_t`, as `r/guide/building.md` has it, and all 64 bits
  count. A plain `pub fn ds_set` stopped the process at a legal call with something above the 32 bits. That is why
  there is a `boundary.c`.
* A `.c` beside the source is only linked if there is an `extern fn`. So `build.sh` links with the object.
* That an empty piece may point into another one. It may.
* That `stops` accepts any stack up to 512 KB. `verify.sh` has its own bound.

## Speed

`python3 speed.py ./shuttle.dylib` on an Apple M5 Ultra that was busy with other work (load 150 on 36 cores), five runs
of this library: *bulk* 139 to 143 % of the C rate, *mixed* 107 to 138 %. The goal is 80 %. The lowest that I saw for
this source was 99 %, for *mixed*.

## Tests

Put what these make into `tmp/`. The numbers are from the library that is handed in.

* `python3 tests/model.py ./shuttle.dylib 20 1` compares answers, `q`, state and all bytes around them with a slow model
  written from SPEC.md: interleaved printers, every error, buffers that end at a page that can't be touched. 940,000 calls
  with six seeds were the same. The model was held against `reference.o` in the same way, with 47,000 calls.
* `tests/calls.c`: garbage above the 32 bits, nulls, empty pieces inside others, neighbors, the worked calls.
* `tests/largest.c`: lengths up to 2,147,483,647, and sums far above 32 bits.
* `python3 tests/changes.py` makes small changes. `verify.sh` has to refuse the unsafe ones and take the harmless ones,
  and does so for all 53 and 20. That takes some minutes.
* `python3 -B r/laser.py check shuttle.lsr` runs the law.
