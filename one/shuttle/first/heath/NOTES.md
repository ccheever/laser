# Dye Shuttle in Laser

| | |
| --- | --- |
| `shuttle.lsr` | all of the program |
| `door.c` | the three functions that C sees, one line each. They cut lengths to 32 bits and go on to `shuttle.lsr` |
| `build.sh` | **the release build:** `sh build.sh` writes `shuttle.dylib`, the same bytes in every folder |
| `verify.sh` | builds with `build.sh`, checks, and leaves `shuttle.dylib` only if all three properties are shown. Takes 10 to 30 s |
| `test.py` | `python3 test.py ./shuttle.dylib [SECONDS] [SEED]` compares results, output and state with a slow model of SPEC.md |
| `checks/` | what I used to try the checks: `changes.py` (small unsafe and harmless changes against `verify.sh`), `mistakes.py` (wrong programs against `test.py`), `best.py` (speed at quantiles) |

Used here: Laser as in `r/`, CBMC 6.11.0 (of Kani 0.68.0, in `~/.kani`), Apple Clang 21.0.0 (clang-2100.5.3.3), ld-27200, llvm-nm 21.0.0,
llvm-otool (cctools-1040), Python 3.9.6, macOS 27.3.1, Apple M5 Ultra. All of it is offline. `LASER=path/laser.py` names another Laser
than `r/laser.py`. `verify.sh` begins with an empty cache of its own, so nothing counts from an earlier run.

## How it works

`ds_set` looks at all triples and then applies them. `ds_pull` looks at all strips, their sum included, before it changes anything, and then
prints. With m = ~tint a byte x is printed as ~(m ^ x), and the next m is m + (m ^ x) = x + 2 (m & ~x) modulo 256. So each byte moves
what is older one bit up, and after 8 bytes nothing is left of it. `ahead` works out m in front of 16 bytes at the same time from those and the 8
before them. The law `one_after_the_other` says that this is what the bytes give one by one, and
`python3 -B r/laser.py check shuttle.lsr one_after_the_other` proves it for all there are.

Near the end of input or output the last 16 bytes are taken and moved, so nothing outside is touched. With less than 16 bytes in all of `p`, or to print
in the whole call, `printed_few` goes byte by byte. A strip that is shorter than 16 bytes may leave something in `q` behind its end, but only where later
strips of the same call print over it, never behind the bytes that are printed in all.

## How each property follows

`stops` asks the prover about each function by itself, with whatever it may be handed: any length, any bytes in `p`, `q` and the state, also states that no
history leads to. So no assumption about histories is needed. It lists every check that some input can fail: an index, a piece, a sum or
conversion that doesn't fit, a promise (`needs`, `gives`, `keep`), a loop or a circle of calls that may not end. It ends with 0 only
if that list is empty and all functions have an answer. Something unknown or out of time is on the list.

**1. Bounded memory.** Laser has no pointers. Memory is reached only through `s`, `p`, `q` and arrays of fixed length on the stack, and each index and
piece is a check. All are shown.
* How large `s` is: `_Static_assert` in `door.c` refuses a printer that isn't 96 bytes at any address. It looks at the header that Laser writes
  for this `shuttle.lsr`.
* Permissions: `p` is no `edit` parameter, so Laser refuses a write to it. If somebody makes it one, the header loses the `const`, and `door.c` doesn't compile (`-Werror`).
* `u8x16(xs, 0)` is refused by step 3 of `verify.sh`, see below.
* Working storage: at most 1 KB of stack, as `stops` adds up, and no recursion. No heap: `ships no memory` lets `build` refuse
  it, and `nm` finds no allocator. No variables: the library has no segment that can be written.

**2. No stop.** The prover shows that no check in any function can fail. All checks stay in what ships all the same. So the library does have code
that prints a message and calls `abort`, and it is reached only from the look at what C hands over (next part). No `extern` and no `raw` is allowed (`grep`,
`--allow none`, `ships no extern`), no other library is linked, and nothing runs when the library is loaded.

**3. An end.** No function calls itself, directly or around a corner. These are all loops:

| Loop | Turns |
| --- | --- |
| `moved` | at most 7 |
| `unfit`, and the one in `shuttle_set` | n / 3 each |
| the two in `shuttle_dip` | one for each bit in `mask`, at most 16 |
| `measured`, and the one in `shuttle_pull` | one for each strip, at most 65,535 |
| `printed` | length / 16. The only `while`: the prover shows that `i` goes up by 16 and stays at or below `length` |
| `printed_few` | length, which is below 16 there |

All others are `for` over a range or a piece, which is fixed when the loop begins. The build ships loops as they are written (`LASER_TURNS=1`), without
the second copies for vectors that Laser can make.

## The lines at the C boundary that rest on SPEC.md

No line of the algorithm is exempt. These six are where C comes in:

* **The three functions in `door.c`.** Step 5 of `verify.sh` reads their machine code in the finished library: `mov w2, w2` (and `mov w4, w4`), and then a jump
  to the function in `shuttle.lsr`. So they touch no memory, can't stop, and end. What stays an argument is that the addresses are what SPEC.md says: "its own 96 readable and
  writable bytes at s", "p supplies n readable bytes and q supplies cap readable and writable bytes", all of it initialized and live.
* **The three `pub fn` lines in `shuttle.lsr`.** In front of each function the library looks at what it is handed, and stops at these. The contract excludes each:
  * `s` is null: "each printer has its own 96 readable and writable bytes at s".
  * `p` or `q` is null with a length above zero: "only a zero-length p or q may be null".
  * A length above 2,147,483,647: "each length is in 0 through 2,147,483,647", and `door.c` has cut off what isn't part of it.
  * Two of `s`, `p` and `q` overlap: they are "pairwise disjoint but may be adjacent". The look allows adjacent ones, and nothing overlaps with a piece of no bytes, wherever that points.

  That nobody else changes the memory during a call is "one thread makes all calls, without overlap or reentry" and "no outside access during a call".

## What is trusted, and what isn't shown

* Trusted: Laser's way from source to C and to the question for the prover, CBMC with its solver, Clang, the linker, `nm`, `otool` and the platform. For some small helpers, such
  as those for vectors, Laser gives the prover a plain text and ships instructions. I trust that they are the same, but for the one that isn't.
* `verify.sh` says nothing about right results. For those there are the proved law, and `test.py`: 3.9 million calls of the library as it is handed in, on several printers in turn, with all errors, memory that can't be touched on both
  sides, input that can't be written, adjacent pieces, garbage in the upper halves of the length registers, and 2 GB in and out.
* The two `else:` in the loop of `shuttle_pull` are never taken, as `measured` has seen the same strips and their sum. This matters only for the result and is an argument: if it were wrong, the call would
  return an error after a change, and still not leave its memory, stop or go on for ever.

## What the guide doesn't say, or says differently

* `LASER.md` says that a length arrives as a `uint32_t`. `guide/building.md` and the header that Laser writes say `size_t`, and so it is. C that passes
  the low half of a 64-bit number as a `uint32_t` leaves the upper half in the register, and then the library stops with "a piece with more than 2147483647 elements", though the call
  is allowed. This is why there is a `door.c`.
* `guide/machine.md` says that `u8x16(text[i..<n], 0)` never reads what isn't there. The machine code loads all 16 bytes if they are on one page of 4 KB,
  also those behind the piece, and drops them. `stops` sees a plain loop in its place and has nothing against it. SPEC.md allows no such access, so `taken` does it with the last 16 bytes that are there, and
  `verify.sh` refuses the short form, with a control that it would see one.
* A lane whose number is only known at run time is refused. That `v.look(u8x16(u8(n)))[0]` does it isn't said there.

## Speed

`python3 speed.py shuttle.dylib` gave 520 to 580 % of the C rate for bulk and 168 to 190 % for mixed, on a machine with much else to do. There the C loses most of its time for mixed to jumps that are guessed wrong.
When the machine is at rest, the processor learns the 2,047 calls by heart, and then mixed is about 95 % (`python3 checks/best.py 300 shuttle.dylib` shows the best runs and quantiles).
An earlier version with fewer jumps but more work had 72 % there.
