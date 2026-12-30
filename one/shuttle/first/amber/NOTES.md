# Dye Shuttle in Laser

| | |
| --- | --- |
| `shuttle.lsr` | the implementation, all of it, with four laws |
| `door.c` | the three C signatures of SPEC.md, one line each, in front of it |
| `build.sh` | the release build: `sh build.sh shuttle.dylib` |
| `verify.sh` | `sh verify.sh` builds with the same `build.sh`, checks, and only then puts `shuttle.dylib` here |
| `test.py` | `python3 test.py shuttle.dylib 60 1`: random calls for 60 s with seed 1, against a slow model written from SPEC.md |

`python3 speed.py shuttle.dylib` races it. `python3 -B r/laser.py check shuttle.lsr` runs the laws. Both scripts take
`r/laser.py`, else `../r/laser.py`, or what `LASER` names. Nothing goes over the network.

Used here: Laser as in `r/` with Python 3.9.6, CBMC 6.11.0 (from Kani 0.68.0 in `~/.kani`, where Laser finds it), Apple Clang 21.0.0 with its linker, `nm`
and `otool`, on an Apple M5 Ultra with macOS 27.3.1. Another version is fine if `verify.sh` ends with 0.

## How it works

`ds_set` and `ds_pull` first go over all of the input and only read. Only if nothing is wrong does a second pass write. So an
error changes nothing. A strip needs the tint before each byte, so its loop goes byte by byte. It keeps the tint with
all bits turned, `c = ~tint`: then `x ^ c` is the printed byte with all bits turned, and `~(tint + printed + 1)` is `c + (x ^ c)`,
two steps in a row and not three. `ds_dip` takes all positions and tints from a copy of the 96 bytes.

## What is shown, and by what

`verify.sh` starts from an empty cache and ends with 0 only if all of this is so:

1. `laser.py stops shuttle.lsr` ends with 0. It asks the prover about each function by itself, for every state of the 96 bytes (also
   those that no call leaves behind), every input and every length, with loops by induction and not up to a bound.
   It lists each index, piece, sum, conversion, `keep`, `gives` and `needs` that some input can break, each loop and each circle of
   calls that isn't seen to end, and each function without an answer in time. Any of these is a 1, a file that it refuses or a missing prover a 2.
2. `door.c` has nothing but the three forwarding lines and the macros that name them. Names, spaces and comments are free.
3. `build.sh` succeeds with the same `shuttle.lsr`. `--allow none` refuses `extern`, `raw`, devices and assembly in it, and
   `ships no memory, no extern` a function that leads to the heap or to C.
4. The finished library exports the three functions and nothing else, takes only `abort`, `fprintf`, `fputc` and `stderr` from the system,
   has no segment that can be written (so no mutable globals), and has no `brk`, `udf`, `hlt` or system call.

**Bounded access.** The language has no pointers. Memory is reached only through `s`, `p`, `q` and pieces of them, and locals. Each index and
each piece is a check, and 1. shows that none fails. Where an `else:` stands behind a piece, in `print_all` and
`ds_set`, it is taken instead of an access. `p` is lent without `edit`, so a write to it is refused by the compiler. Places in the
state come from bytes cut to 0–15, 0–31 or 0–7 by a mask, or from a tag that `first_fault` promises to be under 48 (`gives`), which `apply` needs.

**No stop.** The only stops in the library are failed checks. Those in `shuttle.lsr` can't fail, by 1. Those in front of a
`pub fn` can't by the contract, see below. `+%=` wraps on purpose, for tints. The sum of the lengths has 64 bits and the `keep` that it stays
under 2³² for each strip, so it fits. The result fits, as `print_all` promises at most `q.len`. There is no heap that could be empty,
and the frames take at most 1 KB, which `stops` adds up.

**An end.** There is no `while` and no recursion. Every loop is a `for` over a list or a range:

| loop | turns |
| --- | --- |
| `first_fault`, `apply` | at most n / 3 |
| `strips_fault`, `print_all` | at most k ≤ 65,535 |
| `print` | the length of the strip. All strips of a call together: at most cap |
| `moved` | at most 7 |
| `ds_dip` | 16 |

## Lines at the C boundary that rest on SPEC.md

No line of the algorithm is taken on its word. These are:

* **`door.c`, the bodies of `ds_set`, `ds_pull` and `ds_dip`.** They hand on the same pointers and numbers. A `uint32_t` becomes a `size_t`
  with the same value. They touch no memory and call one function each.
* **`shuttle.lsr`, the lines `pub fn ds_set`, `pub fn ds_pull` and `pub fn ds_dip`.** A pointer and a length become a place of that size there. Before the
  body begins, the library looks at them and stops at
  - a null `s`. SPEC.md: each printer has its 96 readable and writable bytes at s.
  - a length above 2,147,483,647. SPEC.md: each length is in 0 through 2,147,483,647.
  - a null `p` or `q` with a length above zero. SPEC.md: only a zero-length p or q may be null.
  - two of `s`, `p` and `q` that share a byte. SPEC.md: they are pairwise disjoint. Adjacent ones share none, and one of length zero never does,
    wherever it points.

  That what stands behind the pointers is there, readable, writable where it has to be, initialized and left alone by others during the call is
  the contract too, and no program can look.

**Trusted:** what Laser makes of the source (the C, and the question to the prover from the same C), its header `r/rt.h`, CBMC, Clang, the linker, `nm`,
`otool`, Python and the platform. The checks stay in the library. So if the prover were wrong about an index, the program would stop and not reach other memory.
**Not covered:** callers that break the contract, and whether the results are right. That is for the laws and `test.py`.

## Tried on it

* `test.py` compares results, `q` with its rest, `p` and the states of five printers after every call. `s`, `p` and `q` end or begin at pages that nobody may touch
  or lie side by side, `p` can't be written, empty ones are null or point into live buffers, and the upper halves of the length registers hold junk.
* 27 small unsafe changes (a mask or a check gone, one more turn, a longer index, a wrong `keep`, a sum of 32 bits, recursion, a `while`, `extern`, `raw`, a
  list, an `assert`, a door that hands on something else): `verify.sh` refused each. 7 harmless ones (names, comments, another
  function, `>= 48` for `> 47`): it accepted each. Without a prover, `nm` or `clang` it fails too.
* Calls of the largest size: 2,147,483,646 bytes of triples, and strips of 2,147,483,627 bytes.

The last two are `python3 tmp/mutants.py` and `python3 tmp/large.py shuttle.dylib` (needs 4 GB).

## What I decided

* A length has 32 bits, and by the ABI the upper half of its register may hold anything. So it is ignored.
* A zero-length `p` or `q` may point anywhere, also into `s` or the other buffer.
* No call leaves a pot above 31 or a hop count above 7. The masks only matter to the proof, which takes every state.
* A caller who breaks the contract in a way that can be seen gets a message and `abort`, no error number, as SPEC.md has none for it.

## What the guide doesn't say, or says otherwise

* `LASER.md` and `example/NOTES.md` say that the length of a `u8[]` arrives as a `uint32_t`. `r/guide/building.md` says `size_t`, and that is what the library does: built
  straight from `shuttle.lsr` it stops with *a piece with more than 2147483647 elements* if the upper half of the register isn't zero. I found no way to say
  `uint32_t` in Laser, hence `door.c`.
* With which flags the `.c` has to be compiled. `build.sh` has those that `laser.py` gives to Clang for a library.
* That `each` can't stand in parentheses or behind an `or`. `gives each t in rows: result != 0 or t.tag < 48` works.
* That `stops` ends with 0 also if a function asks for memory, and only says so. So `verify.sh` looks at the library too.
