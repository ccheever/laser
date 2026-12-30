# Dye Shuttle in Laser

| | |
| --- | --- |
| `shuttle.lsr` | all of SPEC.md, in Laser |
| `boundary.c` | the three C functions with the types of SPEC.md. Each is one call |
| `build.sh` | the release build |
| `verify.sh` | builds `shuttle.dylib` and shows the three guarantees |
| `test.py` | compares a library with a plain model of SPEC.md. No proof, only for "right" |
| `changes.py` | makes small changes, unsafe and harmless ones, and looks what `verify.sh` says to them |
| `shuttle.dylib` | what `verify.sh` built here |

```sh
sh build.sh                                  # makes shuttle.dylib. The same bytes each time, in any folder
sh verify.sh                                 # 10 to 50 seconds, as busy as the Mac is. Ends with 0 only if everything is shown
python3 speed.py shuttle.dylib
python3 test.py shuttle.dylib 60             # seconds, and a seed if you like
python3 changes.py                           # some minutes
LASER_CACHE=$PWD/tmp/cache python3 -B r/laser.py check shuttle.lsr      # also runs the laws, some minutes
```

`verify.sh` builds with `build.sh`, so the library that is timed, handed in and verified is the same file. Both
expect Laser in `r/laser.py`; `LASER=…/laser.py` names another place. Everything temporary goes to `tmp/`.

Used here: Laser as supplied in `r/`, CBMC 6.11.0 (Laser finds it), Apple Clang 21.0.0 (clang-2100.5.3.3), ld-27200,
`nm` and `otool` of Xcode 27.3 (27C47), Python 3.9.6, macOS 27.3.1 on an Apple M5 Ultra.

## How it works

Tag i of `ds_set` is the i-th pair of bytes of the state, for shuttles and pots alike. So the state is 48 pairs, and a
setting is one store.

* `ds_set` looks at all triples, and then stores them.
* `ds_pull` looks at all descriptors and adds up their lengths (`checked`), and only then prints (`printed`, `print`,
  `strip`). So an error has changed nothing.
* `strip` keeps the complement of the tint. For u = 255 − t the step t + (c ^ t) + 1 is u + (c ^ u). That is one
  addition less in a chain where every byte waits for the one before.
* `ds_dip` first finds out where each selected shuttle goes and which tint it brings, and changes the state only after that.

## What is shown, and how

`verify.sh` starts with an empty cache and stops at the first step that fails.

1. **`laser.py stops shuttle.lsr`** asks CBMC about each of the 13 functions by itself, for anything it may be given: any
   length, and any 96 bytes as state, so every history and every error path is covered. It lists each index, piece, sum,
   conversion and `assert` that can fail for some input, and each loop or recursion that isn't seen to end. It ends with 0
   only if that list is empty, and if every function had its answer in time.
2. **`build.sh`** makes the library from the same file. All checks stay in the code. `--allow none` refuses C, instructions
   by hand and other files, and `ships no memory, no extern` in each public function refuses the heap and calls of C.
   `LASER_TURNS=1` ships every loop as it is written; otherwise Laser would add a version in blocks of turns.
3. **A script reads the finished library.** It exports the three functions and nothing else. It takes only `abort`,
   `fprintf`, `fputc` and `stderr` from the system, which a failing check would use. It has no section that can be written,
   so no globals, and no trap instruction. The three C functions are exactly the moves and the jump below.

**1. Memory.** The program reaches memory only through `s`, `p`, `q` and its own local variables, and each access is a
check of Laser. All are shown to hold. The ones that need a reason:

* `s.pairs[…]`: a pot is always `& 31`, a tag (< 48) and a shuttle (< 16) were looked at before, and in `ds_dip` it is the
  number of a bit in a word of 16 bits. Nothing is assumed about what is in the state.
* `pool[from..+n]`: `checked` promises (`gives`) offset + length ≤ pool size for each descriptor, in 64 bits, and
  `printed` and `print` ask for it (`needs`).
* `q[at..+n]`: `at` is the sum of the lengths before (`total`), and `summed` shows that this and the next length together
  are at most the sum of all, which `ds_pull` has compared with `cap`. `summed` stands only in a `needs`, so it is a part of
  the proof and not of the library.

`p` is a `u8[]` without `edit`, so Laser refuses any write to it.

**2. No stop.** Step 1 shows that no check in any of the functions can fail. There is no heap, no recursion and no call out.
The stack is at most 1 KB (`stops` adds it up).

**3. An end.** `stops` shows it for each loop. No function calls itself.

| Loop | At most |
| --- | --- |
| `moved` | 7 turns (`hops & 7`) |
| `strip` | one for each byte of the strip |
| `checked`, `printed` | one for each descriptor, 65,535 |
| `ds_set`, two loops | one for each triple, 715,827,882 |
| `ds_dip`, two loops | 16: each turn clears the lowest bit of `left` |
| `total`, `summed` | only in facts, not in the library |

`needs`, `gives` and `keep` are no assumptions. `stops` proves each of them where it stands, `needs` at each call. They are
the only checks that `build` leaves out.

## What has to be believed

The caller keeps the contract, the machine and the stack are in order, and the tools are right: Laser's compiler and its
translation for the prover, CBMC, Clang, ld, nm, otool. In the algorithm nothing is taken on anyone's word.

**These lines at the C boundary rest on SPEC.md, and no others.**

* `shuttle.lsr`, the first lines of `pub fn ds_set`, `ds_pull` and `ds_dip`. `edit s: Printer` says that 96 bytes can be read
  and written there: "its own 96 readable and writable bytes at s". `p: u8[]` says that n bytes can be read and don't change
  during the call: "p supplies n readable bytes", "no outside access during a call". `edit q: u8[]` says that cap bytes can be
  read and written: "q supplies cap readable and writable" bytes. All are "initialized, contiguous, aligned to one byte". In
  front of these functions Laser puts a look at what C handed over. It stops the process if `s` is null, if `p` or `q` is null
  with a length above 0, if two of the regions overlap, or if a length is over 2,147,483,647. The contract excludes all four:
  "only a zero-length p or q may be null", "pairwise disjoint", "0 through 2,147,483,647". Regions that touch, and a length
  of 0 with any pointer, pass. `test.py` tries these.
* `boundary.c`, the three functions. They cast `s` to Laser's name for the same 96 bytes and hand on the rest. Clang compares
  the types with the header that Laser writes, and `verify.sh` reads the result in the library: `mov w2, w2`, for `ds_pull`
  also `mov w4, w4`, and a jump to Laser's function. Anything else is refused.

**Why there is a `boundary.c`.** LASER.md says that lengths arrive as a `uint32_t`, but Laser's functions take a `size_t`
and look at all 64 bits. SPEC.md has `uint32_t`, and for that the caller may leave anything in the upper half of the
register. Without `boundary.c` such an allowed call stopped the process, "a piece with more than 2147483647 elements".
`test.py` puts junk there.

**Not claimed by `verify.sh`:** that the results are right. For that there are the tests below. Calls outside the contract
aren't covered either.

## Is it right?

* `test.py` compares each result, all of `s` and all of `q` with a model that follows SPEC.md word by word, over long mixed
  histories of six printers. Buffers end or begin at pages that nobody may touch, `p` can't be written, there are null and
  live pointers for empty buffers, errors of every kind and several at once, offsets near 2³², lengths up to 2,147,483,647,
  sums over 2³², and 65,535 descriptors. The last
  run made 1,103,237 calls (45 seconds, seed 619199070), and all were as in the model.
* The laws at the end of `shuttle.lsr` say the same of the strip, of the dip and of refused calls. `ask` found nothing
  against them in 3.8 to 6.1 million runs each. `check` proves them only for up to 4 elements, and the one about the dip not
  at all. The worked calls are a law too.

## Does the check notice anything?

`changes.py` makes one change at a time and runs `verify.sh` on it. All 25 unsafe ones are refused, and most answers name the
line: a missing `& 31`, a loop that follows links until it is back, tag 48, shuttle 16, a piece one byte longer,
offset + length or the sum in 32 bits, no comparison with `cap`, a wrong size of the descriptors, a dip that never ends, a
place behind the state, an addition with a check in `strip`, `n + 1` or `n` for `cap` in `boundary.c`, a list on the heap, a
global in C, an `extern` function. All 12 harmless ones pass: other names, a comment, another order, `% 32` for `& 31`, the
strip as SPEC.md writes it, an `assert` that holds, and the like.

Without the prover, without Laser, or with too little time for it, `verify.sh` ends with 2, 1 and 1, and leaves no library.

## Speed

`speed.py`, sixteen runs on a busy machine (goal 80%): bulk 139 to 144% of C, mixed 96 to 134%. In mixed the wrong guesses of
the processor make most of the difference. In the quietest moments, when it knows the whole batch by heart, a call took 91
cycles and one of C 89, so 98%.

## What the guide doesn't say, or says differently

* The `uint32_t` above. `r/guide/building.md` has `size_t`, LASER.md doesn't.
* `each` can't stand behind an `or` in a `gives`. So a function that finds an error has to fail, and not return a number.
* It isn't spelled out that a function may be called in a `needs` only for what it `gives`, like `summed`, and then costs nothing.
* What `p as Setting[]` does with a null and a length of 0, and in which order `as u32` takes the bytes. Both do what one
  hopes for, and `test.py` tries them.

## Where SPEC.md leaves something open

* A call outside the contract: what Laser can see of it stops the process with a message, before anything is changed.
* A state that didn't come from these calls: pots count modulo 32 and hops modulo 8, and nothing else happens.
* Bits 16 to 31 of the register with `mask` are zero. Apple's convention for Arm64 asks that of the caller.
