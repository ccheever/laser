# Dye Shuttle

| | |
| --- | --- |
| `shuttle.lsr` | the implementation, all of it in Laser |
| `door.c` | the C boundary: two functions of one line that make `uint32_t` lengths wide |
| `build.sh` | the release build. `sh build.sh` makes `shuttle.dylib` |
| `verify.sh`, `shipped.py` | the check. `sh verify.sh` builds the library too, and leaves it here only if all is shown |
| `laws.lsr` | what the fast way to print rests on, proved for every tint and all bytes |
| `tests/` | a model to compare with, and changes to try `verify.sh` on. They show nothing by themselves |

```sh
sh build.sh                                       # 2 s. The same source gives the same bytes, in any folder
sh verify.sh                                      # 20 s of work, 90 s on a busy machine. Asks everything anew
python3 speed.py shuttle.dylib
LASER_CACHE=tmp/cache python3 -B r/laser.py check laws.lsr    # says "proved" three times
```

`LASER=/path/to/laser.py` in front of the first two takes another copy of Laser than `r/`. Both keep what Laser
remembers in a new folder in here, which is removed afterwards, but `build.sh` takes your `LASER_CACHE` if there is one.

Used here: Laser in `r/` with Python 3.9.6, the prover CBMC 6.11.0 (it comes with Kani 0.68.0 in `~/.kani`), Apple
Clang 21.0.0 (clang-2100.5.3.3), `nm` and `otool` of Xcode 27.3, on macOS 27.3.1, Apple M5 Ultra.

## What is shown, and by what

`verify.sh` copies the sources into a new folder and does all of this with the copies. It ends with 0 only if every step does.

* **`laser.py stops shuttle.lsr`** asks the prover about each of the 14 functions by itself, with anything that it may be
  handed: every length up to 2,147,483,647, and *every* 96 bytes as a state, whether calls can lead there or not. It ends with
  0 only if none of its checks can fail, each loop is seen to end, and nobody was left out or out of time. `verify.sh`
  also wants to read "N of N functions fail no check", and nothing about something open or believed.
* **`build --allow none`** refuses `extern` and `raw` functions, so nothing is in there that the prover can't see. It
  leaves every check in what ships. `ships no memory, no extern` makes it refuse a function that asks for memory.
* **`shipped.py`** looks at what became of it. *The C:* no assembly, no helper but those that are known, and none that
  takes an address. *The library:* it exports the three functions, has no part that can be written, and calls nothing but
  what a stop needs. (`memcpy`, `memmove`, `memset` and `bzero` would be allowed, as Clang makes them of loops and copies
  that were asked about. There are none now.) No instruction traps, calls the system or calls through a register. And the
  C boundary does only what it says below.

**1. Memory.** `s`, `p` and `q` are only reached as `s[…]`, `p[…]`, `q[…]` and pieces of them, and by lanes of 16 bytes cut
from such pieces. Each of these is a check: 22 places in lists and 13 pieces, all shown. `p` is lent without `edit`, so
nothing can write to it. Working storage is four arrays of 16 bytes and a constant, always written before they are read.
Numbers from a state or from `p` are cut to size (`& 31`, `& 15`, `min(…, 47)`) or have an `else:`, so no proof counts on a
state to be in order. A read of 16 bytes near the end of `p` takes the last 16 bytes of `p` and moves them down, and a
write near the end of what is printed begins earlier, with bytes that were printed before. If there are less than 16 at all,
`print_few` does it in room of its own, and copies as many as there are.

**2. No stop.** None of the checks can fail: 52 of arithmetic, those of memory, and 9 of what a function needs from its caller.
Sums and products are checked ones, but for `+%` and `-%` on tints and on numbers of lanes, which are meant to wrap.

**3. An end.** No function calls itself. All loops, with the most turns they can take:

| | |
| --- | --- |
| `fault`, `apply` | n / 3, one for each triple |
| `printed`, `print` | k ≤ 65,535, one for each descriptor |
| in `print` | length / 16 ≤ 134,217,727, one for each 16 bytes of a strip |
| `moved` | 252, as a hop count is a byte. In a state that calls can lead to, 4 |
| `print_few`, `ds_dip` | 16, always |

The stack takes at most 1 KB, says `stops`.

## The C boundary

These lines are not shown by a prover. Everything else is.

* `door.c`, the lines with `ds_set` and `ds_pull`. SPEC.md has `uint32_t n`, and by the C ABI of Arm64 the upper half of
  that register may be anything. Laser's own doors take `size_t`, look at all 64 bits, and stop at more than 2,147,483,647. So a
  caller that keeps the contract could be stopped: Clang makes such calls, and it was so when I tried. C turns the one into
  the other here. `shipped.py` reads the finished code: it has to be `mov w2, w2` (and `mov w4, w4`) and a jump to
  Laser's door, and nothing else.
* `pub fn laser_set`, `pub fn laser_pull` and `pub fn ds_dip` in `shuttle.lsr`. That the pointers are what they say is the
  caller's word: SPEC.md promises 96 bytes at `s`, `n` at `p` and `cap` at `q`, initialized, apart, unchanged by others
  during the call, and at most 2,147,483,647 of them. In front of these three Laser puts code that stops the program at a null
  (but not at one with length 0), at places that overlap and at a larger length. SPEC.md excludes each of them. A length
  of 0 may come with any address, also one in the middle of `s`: then the address is not looked at.

Trusted beyond that: Laser and its prover, Clang, the linker, `nm`, `otool`, Python and the platform, and that there is 1 KB of
stack. Not shown by `verify.sh`: that the answers are right (see below), and anything about a caller that breaks the contract.

## Where the guide is silent, or says something else

* LASER.md says that a length arrives as a `uint32_t`. It is a `size_t`, as `guide/building.md` says, and that matters: see above.
* `guide/machine.md` says that `u8x16(xs[a..<b], 0)` "never reads what isn't there". What ships for it on Arm64 loads 16
  bytes from `a` on, over the end of `xs`, or the 16 in front of `b` near the end of a page. The prover is shown another body
  that doesn't, so `stops` finds nothing wrong. It breaks the first property, so it isn't used, and `shipped.py`
  refuses it, and all that is like it.
* A `.c` beside the program is only linked if there is an `extern fn`. So `build.sh` links `door.c` itself.
* `build` may turn a loop into one that does 64 turns at a time. `LASER_TURNS=1` ships each loop as it was asked about.

## Printing 16 bytes at a time

A byte x turns the tint t into t + (t ^ x) + 1 = 2 (t & ~x) + x + 1. So each byte moves up by a bit what was there before, and
after eight of them nothing of the old tint is left. The tint in front of any byte follows from the eight bytes before it, and
16 lanes find theirs side by side. A strip begins as if 255 and tint - 1 had been printed before it, which leaves just
that tint. `laws.lsr` says that this is the same as byte after byte, and `check` proves it for every tint and all bytes.

Measured with speed.py on a busy machine, four times: bulk 5.4 to 5.9 times the rate of C, mixed 1.38 to 1.51 times.

## How I know that the answers are right

```sh
python3 tests/compare.py ./shuttle.dylib 90 1     # for 90 seconds, with the seed 1
python3 tests/corners.py ./shuttle.dylib
python3 tests/changes.py                          # some minutes
clang -O2 tests/junk.c shuttle.dylib -Wl,-rpath,$PWD -o tmp/junk && tmp/junk
```

* `compare.py` has a model in Python, written from SPEC.md, and compares result, state, `p`, all of `q` and what lies
  around it, in long sequences with three printers in turn, with wrong calls among them. Half of the calls have their buffers
  right at a page that can't be touched. The library that is handed in did 4,426,132 calls as the model does.
* `corners.py` compares 64,522 chosen calls: each tag with each limit, pairs of wrong triples and of wrong descriptors, 65,535
  descriptors, each length up to 69 at several distances from the end, and each hop count from each pot. And it looks at sums of
  2^32 and at pieces of 2,147,483,647 bytes.
* `junk.c` makes the worked calls of SPEC.md with junk in the upper halves of the lengths, and calls with nulls and with
  empty pieces that point into the state. It prints `0 2 ff fd 09 0 01 01 05 0 -5 -5`.
* `changes.py` runs `verify.sh` on 18 small unsafe changes, which it refuses, and on 7 harmless ones, which it lets pass.
  Among the first are a mask that is missing, a read that is one too long, a loop that stands still, the short read of
  the guide, memory asked for, an `extern`, and a C door that adds one, swaps lengths or has a memory of its own.

These are tests, and only of what is right. The three properties rest on `verify.sh` alone.

## Where SPEC.md leaves something open

* A pot above 31 in a state, which no calls lead to, counts as `pot & 31`.
* Nothing behind the last printed byte of `q` is written, not even for a moment.
* Breaking the contract with a null, an overlap or a length above 2,147,483,647 ends in a message and `abort`.
