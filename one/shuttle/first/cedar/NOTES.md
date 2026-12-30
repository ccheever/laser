# Dye Shuttle

| | |
| --- | --- |
| `sh build.sh` | the release build: makes `shuttle.dylib` from `shuttle.lsr` |
| `sh verify.sh` | shows the three properties from nothing, builds with `build.sh`, and leaves `shuttle.dylib` only if all went well. 7 s here |
| `python3 speed.py shuttle.dylib` | the race |
| `python3 compare.py ./shuttle.dylib 60 1 --large` | compares with a plain model of SPEC.md, for 60 seconds with seed 1 |

`LASER=elsewhere/laser.py` in front says where Laser is, if it isn't in `r/`. What Laser keeps during a run lies in this
folder and is deleted at the end. The same source gives the same file, byte for byte, in any folder.

Used here: Laser as in `r/` (`cat r/*.py r/rt.h | shasum` begins with 63db4b60), its prover CBMC 6.11.0 (from Kani 0.68.0), Python 3.9.6, Apple
Clang 21.0.0 with `nm` and `size` (Xcode 27.3), macOS 27.3.1 on an M5 Ultra.

## How it works

Tag t of a triple belongs to the bytes 2t and 2t + 1, for shuttles and pots alike. So `ds_set` looks at all triples and then writes two bytes for each.
`ds_pull` looks at all descriptors and adds up their lengths in 64 bits. Only then does it print, strip by strip. `ds_dip` works with a copy of the
pots as they were. Nothing is written before the last error is ruled out, and q only from 0 up to the result.
In `pull`, two pieces have an `else: return out`. After `fault` neither can run, as p doesn't change during a call. With them `pull` is safe by
itself, whatever it is given. That they never run is an argument about right results and isn't needed for the three properties.

## What verify.sh establishes

`laser.py stops` takes every function by itself, with any input of any length and any 96 bytes as the state, also one that no history leads to.
So no invariant of the state is assumed. The pots and hops in it are cut to 5 and 3 bits where they are used, which changes nothing in a state
that these functions leave behind. The prover is asked about every index, piece, cast, sum, conversion, fact (`needs`, `gives`, `keep`), loop and
call. The answer is 0 only if none of them can fail and no function was left out. One that is open, wrong or out of time gives 1.

1. **Memory.** Laser has no pointers. The program reaches only `s`, `p` and `q` and the copy of 64 bytes in `ds_dip`, by index and by piece, and each of
   these is a check that is shown to hold. `p` isn't lent with `edit`, so the compiler refuses to write there. An empty buffer has no element,
   so none is touched.
2. **No stop.** A program stops where a check fails, and none can. It asks for no memory: `ships no memory` is checked by the build, and
   `verify.sh` looks at what the finished library calls. The stack is at most 1 KB, says `stops`, and nothing calls itself.
3. **An end.** Each loop is a `for` over a list or a range that is fixed when it starts:

| Loop | Turns at most |
| --- | --- |
| `sound`, `set` | the triples, 715,827,882 |
| `fault`, `pull` | the descriptors, 65,535 |
| `print` | the bytes of a strip. All strips of a call together have at most `cap` |
| `moved` | 7 |
| `ds_dip` | 16 |

**Generated code.** The prover is asked about the C that Laser makes of the program, and `build.sh` ships the C that it makes of the same file, with every
check left in. Only the facts are left out, and these are proved. So if the prover were wrong, a wrong index would still stop the program and not
reach foreign memory. `LASER_TURNS=1` ships each loop as it is written. Otherwise Laser may add a second copy of a loop that does many
turns at once, with a proof of its own.

**What is refused**, because `stops` doesn't look into it or takes it as given: C functions, instructions by hand, second bodies (`fast`), other
files, `unset` memory, `wait` and threads. `--allow none` refuses the first three once more, in the compiler. The finished library may offer only
the three functions, call only what a stop needs and Clang's own `memcpy`, `memmove`, `memset` and `bzero`, and have no segment that can be written,
so there are no global variables.

I tried 37 small changes that have to be refused: a mask too wide or gone, a limit off by one, a check or an `else:` left out, sums in 32 bits, loops and calls without
an end, a list that grows, a write to `p`, a state of 97 bytes, C, lengths of another type. `verify.sh` refused all of them. It accepted 15 harmless
ones, like new names, another order, a `while` that counts down, or `% 32` for `& 31`.

## What rests on an argument: the C boundary

These lines and no others. None of them is in the algorithm.

* **The three lines `pub fn ds_set`, `pub fn ds_pull` and `pub fn ds_dip`** in `shuttle.lsr`. They say that there are 96 bytes at `s` to read and write, `n` at `p` to read
  and `cap` at `q` to read and write. SPEC.md promises just that. In front of each, Laser puts a look at the arguments that stops the process
  * if `s` is null: SPEC.md has 96 bytes there,
  * if `p` or `q` is null with a length above zero: "Only a zero-length p or q may be null",
  * if a length is above 2,147,483,647: that is the limit in SPEC.md,
  * if two of them overlap: they are "pairwise disjoint but may be adjacent". It doesn't compare the place of an empty buffer, which may be any live byte,
    and buffers that touch don't overlap. `compare.py` tries both.

  So no allowed call stops there.
* **The `sed` line in `build.sh`.** Laser takes a length as a `size_t` and reads all 64 bits of the register. The C ABI on Arm64 leaves the upper half
  open for a `uint32_t`, and Clang does leave junk there, for example in `ds_set(s, p, (uint32_t)n64)`. A library built by `laser.py` alone
  stopped at such a call, although it is allowed. The line gives the lengths in the parameter lists of the generated C the type `uint32_t` and touches
  nothing else. After it, C itself takes the lower half, and widening that keeps its value.
* **The `IS` lines in `build.sh`** repeat the interface of SPEC.md. They aren't taken on trust: Clang refuses the library if a type of an argument
  or a result is another one, if the state isn't 96 bytes, or if the `sed` line did not do its work.

Also assumed, as the task allows: the caller keeps the contract, enough stack for 1 KB, and Laser, CBMC, Clang, the linker, the system and the
machine do their work correctly.

## Right

`compare.py` is a test and no proof. Its model is SPEC.md word by word in Python. Buffers end or begin at pages that nobody may touch, `p` is write-protected
during a call, junk stands above each `uint32_t`, empty buffers are null or point into live ones, and five printers take turns. After each
call it compares the result, all states, `p` and all of `q`. 930,000 calls agree, and so do calls with 2,147,483,647 bytes, with sums of lengths above
2^32 and with 65,535 strips. The model also agrees with the supplied `reference.o` in 104,000 calls, so SPEC.md was read as it is meant.
The two laws at the end of `shuttle.lsr` are the worked calls, and that an error changes nothing: `python3 -B r/laser.py ask shuttle.lsr`.

## Fast

Five runs of `speed.py` on a busy machine: bulk 99.8 to 100.2 %, mixed 99.4 to 115.8 % of C. The goal is 80 %.

## Where SPEC.md or the guide leaves something open

* SPEC.md says nothing of a caller who breaks the contract. A null, an overlap or a length above the limit then stops the process with a
  message, before anything is changed.
* `LASER.md` says that a length arrives as a `uint32_t`, and `r/guide/building.md` that it is a `size_t`. The second is true, and no option of `build`
  changes it. The `rises` in `example/` has the same weakness.
* The guide doesn't say that a product in a `keep` can cost the prover much time. `sum <= u64(i) * 0xffffffff` took 18 seconds, and `sum <= u64(i) << 32` 0.4.
* It doesn't say whether `stops` lists a read of `unset` memory that was never written, so `verify.sh` refuses the word.
