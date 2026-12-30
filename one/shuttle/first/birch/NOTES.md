# Dye Shuttle in Laser

| | |
| --- | --- |
| `shuttle.lsr` | all of the work, in Laser |
| `door.c` | three lines of C that take each length as the `uint32_t` of SPEC.md. [Why](#the-guide) |
| `build.sh` | the release build: `sh build.sh` writes `shuttle.dylib`, `sh build.sh OUT` another file |
| `verify.sh`, `look.py` | the check: `sh verify.sh`. It builds with `build.sh` too, and leaves `shuttle.dylib` here only if all of it is shown |
| `test.py` | looks for mistakes, against a plain model of SPEC.md: `python3 test.py shuttle.dylib 60` |

`python3 speed.py shuttle.dylib` times it. The compiler is taken from `r/laser.py`, or from `LASER=PATH`. All of that works offline.
`verify.sh` begins with an empty `LASER_CACHE` in a folder of its own here, and takes about 20 seconds.

Used here: Laser as it lies in `r/`, which has no number, CBMC 6.11.0 (from Kani 0.68.0, Laser finds it), Python 3.9.6, Apple Clang 21.0.0
(clang-2100.5.3.3), ld 27200, `nm`, `objdump` and `otool` of Xcode 27.3, macOS 27.3.1, Apple M5 Ultra.

## What is shown, and how

`stops shuttle.lsr` asks a prover about each function by itself, for every state of the 96 bytes, also those that no call leaves behind, for
every input of every length, and for every turn of every loop. It lists each check that some input can fail: an index, a piece, a sum that
doesn't fit, a view of bytes as records, a fact with `needs`, `gives` or `keep`, and each loop or circle of calls that may not end. It ends
with 0 only if that list is empty and no question was left without an answer. There is no small bound and no sample in it, and a time that
runs out is a failure. `verify.sh` runs it on the file that `build.sh` then makes the library from, with all checks left in.

1. **Accesses.** Laser has no pointers. All memory is reached through `s`, `p`, `q`, constants and arrays of fixed size on the stack, by an index
   or a piece, and each of these is a check that is shown to hold. `p` is lent without `edit`, so a write to it is refused. So is a zero length no
   special case: every element of an empty piece is outside of it.
   One thing in Laser reads more than it says, [see below](#the-guide). `look.py` refuses it.
2. **No stop.** A program in Laser stops where a check fails, and none can, but for those in front of the three functions, which are
   [about the caller](#the-lines-at-the-c-boundary). It also stops if there is no memory left: `ships no memory` makes `build` refuse a function that asks
   for some, and `look.py` refuses a library that takes `malloc` or anything else but `abort`, `fprintf`, `fputc` and `stderr`, for saying why
   it stops, and `memcpy`, `memmove`, `memset` and `bzero`, which Clang may use for copies.
3. **An end.** There is no recursion and no `while`. Every loop is a `for` over a piece or a range:

   | loop | turns |
   | --- | --- |
   | `look_at_settings`, `set` | n / 3 |
   | `look_at_strips`, `pull` | k, at most 65,535 |
   | `print` | the length of the strip, and all strips together at most cap |
   | `tints`, `dip` | 7 and 16 |

   `stops` would list a loop or a recursion for which it finds no end.

`look.py` also refuses the library if the prover says anything that isn't on its short list (so also if something is only believed), if the stack
may take more than 64 KB (it is 1 KB), if the library offers more than the three functions, needs another library than libSystem, or has
memory of its own that can change. `--allow none` in `build.sh` refuses `extern`, `raw`, devices and everything else that nobody looks into.

Nothing in `shuttle.lsr` is taken on its word. The masks `& 31` are there so that nobody has to believe that a printer is in order. For those that
the calls can leave behind they change nothing. The `return -2`, `return -7` and `return -8` in the loops that write are never reached, as
all records were looked at before. They are ordinary ways out, which the prover takes for possible, so its answer doesn't depend on that.

## The lines at the C boundary

These stand on an argument, and on nothing else in SPEC.md than what it says of the caller:

* **`door.c`, the bodies of `ds_set`, `ds_pull` and `ds_dip`.** They hand over what they got. SPEC.md says that `n` and `cap` are `uint32_t`, and in the C ABI
  the upper half of such a register is undefined. The C makes a `size_t` of the lower half. Clang compares the calls with the header that Laser writes,
  and `look.py` reads all the machine code of `door.o`: `mov w2, w2`, `mov w4, w4` and a jump to a function of Laser, or it is refused. So these lines touch no memory,
  can't stop and end at once.
* **`pub fn dye_set`, `pub fn dye_pull`, `pub fn dye_dip` in `shuttle.lsr`.** Here a pointer and a length become a piece. Laser puts checks in front of that, which stop the process:
  a null `s`, a null `p` or `q` with a length above 0, a length above 2,147,483,647, and two of the three that overlap. SPEC.md excludes each of them: `s` has 96 bytes, only a
  buffer of length zero may be null, no length is larger, and `s`, `p` and `q` are disjoint. Side by side is no overlap, and a piece of length zero overlaps
  nothing, wherever it points (`test.py` tries both). That there are as many readable or writable bytes as the length says is also the word of the caller.

## What is trusted

The caller, as above. One thread, and nobody else in these buffers during a call. `build.sh`, `verify.sh` and `look.py` themselves: a `build.sh` that builds another file than
`shuttle.lsr` would not be noticed. The compiler of Laser, how it asks the prover, CBMC, Clang, the linker and the tools that
`look.py` reads with. Enough stack for 1 KB and what Clang adds. That results are *right* is not among the three properties and not shown. It is tested:

* `test.py` compares results, `q` with what surrounds it, and all 96 bytes with a model that follows SPEC.md sentence by sentence, on interleaved calls to six printers.
  Buffers end at a page that nobody may touch or at each other, `p` can't be written, empty ones are null or point into others, and lengths come with anything in the upper half of the register.
* The supplied object for the benchmark agrees with the same model, and with this library at the largest lengths: 2,147,483,647 bytes in and out, 65,535 strips, lengths that add up to more than 2^32.
* `python3 -B r/laser.py ask shuttle.lsr` runs two laws: a short strip in lanes gives what the plain loop gives, and what is refused changes nothing.

`verify.sh` was tried on changed copies. It refused 40 unsafe ones: limits and masks off by one, checks and `needs` left out, loops and recursion without an end, an `assert` that can fail,
lists that ask for memory, 4 MB of stack, `extern`, `secret()`, a short load into lanes, and in `door.c` another length, a write, a loop, a `static` and code that runs at the start. It took 22 harmless ones: other names,
an order, a comment, a constant, other ways to write a sum, a limit or a loop, one more function, law or array, no fast way for short strips. It also took three that look unsafe and are not, because another check
or a stricter fact stands behind them, such as `pull` without `if p.len < start`: the view of the strips in the next line has an `else:` for that.

## How it is fast

* A strip of less than 16 bytes is printed in one go. The tint after a byte is `t + (x ^ t) + 1 = t - ~(x ^ t)`, and bit i of that needs only the bits of `t` below i. So all 16 lanes can start with
  a wrong tint, and each round sets one more bit right in all of them. That costs the same for any length, so the processor doesn't have to guess where a strip ends.
* What such a strip writes behind its end lies in later strips of the same call, which are printed after it. Where there are no 16 bytes left before the end of all strips, it is put together with the 15 bytes in front.
  So nothing behind the printed bytes is ever written.
* A move looks up one, two and four links, and takes what the hops say. A dip does that for all 16 shuttles side by side.
* Long strips go byte by byte, as fast as the C.

`speed.py` on this machine while it was busy with other work, three times: 99.6 to 100.1 % of the C for `bulk`, and 159 to 178 % for `mixed`.
The first version had only plain loops. It got 78 to 109 % for `mixed`, so noise alone could make it miss the goal.

## Where SPEC.md leaves something open

* **The upper half of the registers of `n` and `cap`** is ignored, as the C ABI says. The mask of `ds_dip` comes extended to 32 bits, as Apple's ABI says.
* **A state that no call leaves behind** (a pot above 31, more than seven hops) is safe and ends, but what comes out is not specified: pots count modulo 32 and hops modulo 8.
* **A `p` or `q` of length zero** may point anywhere, also into `s` or into the other one, and is not looked at.
* **`q` behind the printed bytes** is never written, not even with what was there. In front of that, a place may be written more than once.

<a id="the-guide"></a>
## What the guide doesn't say, or says otherwise

* `LASER.md` says that a piece arrives as a pointer and a `uint32_t`. The library takes a `size_t`, as `r/guide/building.md` says. So a C function that calls with `(uint32_t)x`
  of a 64-bit `x`, which Clang passes on as it is, stopped the process with "a piece with more than 2147483647 elements". That is why there is a `door.c`.
* `r/guide/machine.md` says that `u8x16(xs[i..<n], 0)`, a short piece in lanes, never reads what isn't there. The machine code reads all 16 bytes if they lie in one page, and `stops` finds nothing wrong with that.
  SPEC.md allows no such access, so it isn't used here. `look.py` finds it by the name `short_V…` in the C that Laser writes.
* A record can't hold vectors. The message says what to do.
