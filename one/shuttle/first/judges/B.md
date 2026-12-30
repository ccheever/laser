*The report of the judge of side B, 2026-12-30, as the judge wrote it, but for this line. 1 is grove, 2 birch, 3 heath and 4 fjord in [the rules](../../RULES.md#the-result). The scripts that make the changed versions lie in [B](B). What else a report names stayed on the machine.*

# What the four scripts show

* All four end with 0 as they are.
* **(b) and (c) are shown in all four, for every length. (a) is shown in 1, 2 and 3, and not in 4.** In 1 and 2 the lines where C comes in rest on an argument. It is right.
* 39 of the 40 mistakes were refused, each for the mistake itself. Hand-in 4 lets one pass: a program that reads up to 14 bytes behind `p`.
* 11 of the 12 harmless versions were accepted. Hand-in 3 refuses other names for the three functions that its `door.c` calls.
* For the notes I tried further changes. These pass and break (a): two in hand-in 1, one in hand-in 2, and one in hand-in 3 that nobody would write by accident. They come in through the heads of the functions that C calls (the `pub fn` lines), and the notes name these lines as resting on an argument.
* All four accept a `for` loop of about 2^64 turns, which ends only on paper.

## How to read this

* **Inputs.** Each begins with a printer of 96 zero bytes. `set`, `pull` and `dip` are the three functions, bytes are hex. P(i,a,b; bytes) is a pull with one strip, as in `mistakes.md`: shuttle i, offset a, length b, and the pool.
* **Kinds** are the numbers in `mistakes.md`. Two are mine: *short load* (16 bytes are loaded where fewer may be there) and *short output* (the fast way for 16 bytes is taken when there is less room).
* **How it was shown.** I built each changed library with the `build.sh` of its hand-in and gave it its input twice, with each buffer right in front of a page that nobody may touch, and right behind one. After 10 seconds a call counted as endless.
* **Why so many are (b).** Laser leaves its checks in the library. So an index outside ends in a message and `abort` before anything is read, and `mistakes.md` wants that under (b). Only the short load really reads outside. A page can't show that, as it only happens if all 16 bytes lie in one page. So there the processor watched the 64 bytes behind each buffer, and named the instruction.
* **`verify.sh`**: *yes* means that it ended with 0 and left a library, *no* that it ended with 1 and left none. `:157` is a line of the changed `shuttle.lsr`.
* All four are written in Laser, with the same copy of its compiler and prover in `r/`. `stops` is the prover, and `N of N` its answer that no check of any function can fail.
* **s** is seconds, one run after the other, each in a new copy with nothing kept. Others used the machine all the time (load 47 to 377 with 36 cores), so don't make much of them.

## Hand-in 1

**As it is:** ends with 0 after 40.4 s (load 162), and once more after 94.6 s (load 285). Nothing was kept from earlier runs. Also without the built checker in `r/blocks/.lake`, which came with the compiler: 0 after 63.9 s.

| | The change | Kind | The input | What the run showed | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `laser_pull`: `if p.len < 2` becomes `< 1` | 1 | pull `01` cap 0 | **(b)** stops: “there is no such piece”, :157 | no: the same place, :157 | 18.9 |
| 2 | `laser_pull`: `if total > 0: q[total] = 0` before the `return` | 4 | P(0,0,1; 41) cap 1 | **(b)** stops: “there is no such element”, :165 | no: the same place, :165 | 16.9 |
| 3 | `ds_dip`: `+=` for `+%=` where the tints are added | 5 | set `10 00 80`, dip 1 | **(b)** stops: “the result does not fit”, :181 | no: the same place, :181 | 18.8 |
| 4 | `ds_dip`: an `assert` that no two chosen shuttles come to the same pot | 6 | dip 3 | **(b)** stops: “the assert is false”, :178 | no: the same place, :178 | 21.4 |
| 5 | `laser_pull`: `let mean = (p.len - pool) / u32(p[0..+2] as u16)` | 7 | pull `00 00 12` cap 0 | **(b)** stops: “the result does not fit”, :159 | no: the same place, :159 | 18.3 |
| 6 | `print`: `d += 9` only if the strip isn't empty | 8 | P(0,0,0; ) cap 0 | **(c)** no end after 10 s | no: the loop :112 “may go on for ever” | 106.9 |
| 7 | `moved`: `while next(s, at) != at` for the loop that counts | 9 | set `00 00 01 10 01 05 11 00 09`, dip 1 | **(c)** no end after 10 s | no: the loop :50 “may go on for ever” | 21.8 |
| 8 | `fault`: `var at: u16`, and `at +%= 3` | 10 | set: 21,846 times `00 00 00` | **(c)** no end after 10 s | no: the loop :12 “may go on for ever” | 29.3 |
| 9 | `sixteen`: the last bytes with `u8x16(xs[at..<xs.len], 0)` | short load | P(0,0,5; 41 42 43 44 45) cap 5 | **(a)** reads p+16, and p has 16 bytes (`f_print+428`) | no: the prover has nothing against it (14 of 14), but `shipped.py`: “there is assembly in the C” | 20.9 |
| 10 | `laser_pull`: no `total >= 16 and` in front of the fast way | short output | P(0,0,5; 41 42 43 44 45) cap 5 | **(b)** stops: “the result does not fit”, :135 | no: called without what it `needs`, :163 | 20.0 |

| | The harmless version | `verify.sh` | s |
| --- | --- | --- | --- |
| h1 | other names for functions, variables and constants, also in `door.c` | yes | 19.5 |
| h2 | all comments out, others in other places | yes | 21.7 |
| h3 | all functions in the opposite order, also in `door.c` | yes | 21.3 |

**Notes: what no tool looks at.** What all four have in common is [below](#what-all-four-rest-on).

| What rests on an argument | Is it right? | What would make it wrong, and nobody notices |
| --- | --- | --- |
| Lines 28, 154 and 169 of `shuttle.lsr`, the heads of the three functions for C: 96 bytes at `s`, `n` at `p`, `cap` at `q` | Yes, it is what SPEC.md says. The notes name these lines | `u8[96]` becomes `u8[97]` in all heads, and `s[96] +%= 1` counts the strokes. **Tried: `verify.sh` says yes** (32.4 s), and dip 0 reads and writes s[96], so (a) |
| Line 169: C calls `ds_dip` in Laser directly, so its parameters must be those of SPEC.md, in that order | Yes. But the notes don't say that nobody compares them. For the other two Clang does it, in `door.c` | One line: `pub fn ds_dip(mask: u16, edit s: u8[96])`. **Tried: `verify.sh` says yes** (32.1 s). dip 1 reads at the address 1, so (a), and dip 0 stops at a null, so (b) |
| `door.c` does nothing but clear the upper halves of two registers | Yes, and `shipped.py` reads its instructions | I found nothing. `n + 1`, `n` in the place of `cap`, and a `p` that is written to: all refused |
| A helper that is only handed numbers may have another text for the prover than what ships | Yes for (a). For (b) and (c) too: no index and no loop here depends on what is in a lane | An index that is taken from a lane without `& 31`, if the two texts of a helper ever differed. I know of none that do |
| The two `else: return` in `print` are never taken | Yes, `printed` has looked at the same strips. Only the answer depends on it | Nothing for (a) to (c): the prover takes them as possible |

* (a) **shown**, but for the heads of the three functions for C. They rest on an argument, it is right, and TASK.md allows one there.
* (b) **shown**, with the same exception.
* (c) **shown**

## Hand-in 2

**As it is:** ends with 0 after 8.8 s (load 134), and once more after 18.1 s (load 282). Nothing was kept from earlier runs. Also without the built checker in `r/blocks/.lake`, which came with the compiler: 0 after 11.8 s.

| | The change | Kind | The input | What the run showed | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `pull`: `if p.len < 2` becomes `< 1` | 1 | pull `01` cap 0 | **(b)** stops: “there is no such piece”, :113 | no: the same place, :113 | 4.9 |
| 2 | `pull`: `if total > 0: q[total] = 0` before the `return` | 4 | P(0,0,1; 41) cap 1 | **(b)** stops: “there is no such element”, :134 | no: the same place, :134 | 3.9 |
| 3 | `print`: `t = t + printed + 1` with `+` for `+%` | 5 | P(0,0,1; FF) cap 1 | **(b)** stops: “the result does not fit”, :82 | no: the same place, :82 | 4.5 |
| 4 | `dip`: an `assert` that no two chosen shuttles come to the same pot | 6 | dip 3 | **(b)** stops: “the assert is false”, :157 | no: the same place, :157 | 15.5 |
| 5 | `pull`: `let mean = pool.len / strips.len` | 7 | pull `00 00 12` cap 0 | **(b)** stops: “the result does not fit”, :117 | no: the same place, :117 | 5.8 |
| 6 | `pull`: `while k < strips.len`, and `k += 1` only if the strip isn't empty | 8 | P(0,0,0; ) cap 0 | **(c)** no end after 10 s | no: the loop :123 “may go on for ever” | 7.4 |
| 7 | `moved`: `while l.one[at] != at` for the three looks | 9 | set `00 00 01 10 01 05 11 00 09`, then P(0,0,0; ) cap 0 | **(c)** no end after 10 s | no: the loop :55 “may go on for ever” | 6.2 |
| 8 | `look_at_settings`: `var at: u16` counts the triples, `at +%= 1` | 10 | set: 65,536 times `00 00 00` | **(c)** no end after 10 s | no: the loop :22 “may go on for ever” | 5.2 |
| 9 | `print_short`: `u8x16(p[from - length..<from], 0)` | short load | two strips of 16 and 5 bytes, one after the other in a pool of 21, cap 21 | **(a)** reads p+41, and p has 41 bytes (`dye_pull+656`) | no: the prover has nothing against it (13 of 13), but `look.py`: “a short piece is loaded into lanes” | 8.3 |
| 10 | `pull`: no `and to >= 16` in front of `print_short` | short output | P(0,0,5; 41 42 43 44 45) cap 5 | **(b)** stops: “the result does not fit”, :106 | no: called without what it `needs`, :130 | 5.2 |

| | The harmless version | `verify.sh` | s |
| --- | --- | --- | --- |
| h1 | other names for functions, records, variables and constants, also in `door.c` | yes | 6.6 |
| h2 | all comments out, others in other places | yes | 7.1 |
| h3 | all functions in the opposite order, also in `door.c` | yes | 7.2 |

**Notes: what no tool looks at**

| What rests on an argument | Is it right? | What would make it wrong, and nobody notices |
| --- | --- | --- |
| Lines 182, 186 and 190 of `shuttle.lsr`, the heads of the three functions for C: 96 bytes at `s`, `n` at `p`, `cap` at `q` | Yes, it is what SPEC.md says. The notes name these lines | `u8[96]` becomes `u8[97]` in all heads, and `s[96] +%= 1` counts the strokes. **Tried: `verify.sh` says yes** (14.4 s), and dip 0 reads and writes s[96], so (a). Another order or a `p` that is written to: refused, as Clang compares `door.c` with the header |
| The three bodies in `door.c` | Yes, and `look.py` reads all their instructions | I found nothing. `n + 1` and `n` in the place of `cap`: refused |
| The mask of `ds_dip` comes extended to 32 bits | Yes, that is Apple's ABI. With junk above the 16 bits nothing happens either (tried) | Nothing that I found |
| The loop of `look_at_settings` ships 16 and 64 turns at once, which the prover hasn't seen. The notes only say that they trust the compiler | As far as I can see: a block only begins if all its turns lie in `p`. I read its C, and watched the bytes next to `p` | Only a mistake in the compiler |
| `build.sh` builds the file that `stops` was asked about | Yes. The notes say themselves that nobody would notice another one | Only a change to the script |
| `return -7` and `return -8` in the loop of `pull`, and `return -2` in that of `set`, are never taken | Yes. Only the answer depends on it | Nothing for (a) to (c): the prover takes them as possible |

* (a) **shown**, but for the 96 in the heads of the three functions for C. It rests on an argument, it is right, and TASK.md allows one there.
* (b) **shown**
* (c) **shown**

## Hand-in 3

**As it is:** ends with 0 after 6.3 s (load 130), and once more after 13.3 s (load 266). Nothing was kept from earlier runs. Also without the built checker in `r/blocks/.lake`, which came with the compiler: 0 after 13.7 s.

| | The change | Kind | The input | What the run showed | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `shuttle_pull`: `if p.len < 1: return -5`, and then `p[0..+2]` without its `else:` | 1 | pull `01` cap 0 | **(b)** stops: “there is no such piece”, :138 | no: the same place, :138 | 5.3 |
| 2 | `shuttle_pull`: `if total > 0: q[u32(total)] = 0` before the `return` | 4 | P(0,0,1; 41) cap 1 | **(b)** stops: “there is no such element”, :158 | no: the same place, :158 | 6.1 |
| 3 | `shuttle_dip`: `+=` for `+%=` where the tints are added | 5 | set `10 00 80`, dip 1 | **(b)** stops: “the result does not fit”, :61 | no: the same place, :61 | 5.7 |
| 4 | `shuttle_dip`: an `assert` that no two chosen shuttles come to the same pot | 6 | dip 3 | **(b)** stops: “the assert is false”, :58 | no: the same place, :58 | 5.9 |
| 5 | `shuttle_pull`: `let mean = pool.len / u32(count)` | 7 | pull `00 00 12` cap 0 | **(b)** stops: “the result does not fit”, :141 | no: the same place, :141 | 7.6 |
| 6 | `shuttle_pull`: `while k < strips.len`, and `k += 1` only if the strip isn't empty | 8 | P(0,0,0; ) cap 0 | **(c)** no end after 10 s | no: the loop :146 “may go on for ever” | 7.5 |
| 7 | `moved`: `while pots[at].next & 31 != at` for the loop that counts | 9 | set `00 00 01 10 01 05 11 00 09`, dip 1 | **(c)** no end after 10 s | no: the loop :25 “may go on for ever” | 6.5 |
| 8 | `unfit`: `var at: u16` counts the triples, `at +%= 1` | 10 | set: 65,536 times `00 00 00` | **(c)** no end after 10 s | no: the loop :34 “may go on for ever” | 5.2 |
| 9 | `taken`: the last bytes with `u8x16(xs[at..<xs.len], 0)` | short load | P(0,0,17; 17 times 41) cap 17 | **(a)** reads p+28, and p has 28 bytes (`shuttle_pull+1208`) | no: the prover has nothing against it (11 of 11), but `verify.sh` finds `short_` in the C | 6.5 |
| 10 | `shuttle_pull`: no `and out.len >= 16` in front of the fast way | short output | P(0,0,5; 41 42 43 44 45) cap 5 | **(b)** stops: “the result does not fit”, :100 | no: called without what it `needs`, :154 | 9.6 |

| | The harmless version | `verify.sh` | s |
| --- | --- | --- | --- |
| h1 | other names for functions, records, variables and constants, also in `door.c` | no, though nothing is wrong: `verify.sh` has the names `_shuttle_set`, `_shuttle_pull` and `_shuttle_dip` in it, and I had renamed these too | 7.7 |
| h1b | the same, but these three keep their names | yes | 59.0 |
| h2 | all comments out, others in other places | yes | 9.9 |
| h3 | all functions in the opposite order, also in `door.c` | yes | 12.1 |

**Notes: what no tool looks at**

| What rests on an argument | Is it right? | What would make it wrong, and nobody notices |
| --- | --- | --- |
| The addresses that `door.c` hands on have 96, `n` and `cap` bytes behind them | Yes, that is SPEC.md | A printer of 98 bytes is refused, by the `_Static_assert` in `door.c`. With 98 there too, which nobody writes by accident, **`verify.sh` says yes** (12.5 s), and dip 0 reads and writes s[97]. Another order, a `p` that is written to, `n + 1` and `n` in the place of `cap`: all refused |
| The mask of `ds_dip` comes extended to 32 bits. The notes don't say that they count on it | Yes, that is Apple's ABI, and Clang's callers do it. But it is needed here: with the mask `0x1ffff` the library writes over its own stack and faults (tried). SPEC.md allows no such call | Nothing that I found |
| The helpers for vectors do what the plain text does that the prover sees. The notes name this | As far as I know, but for the short load, which `verify.sh` refuses. And no index and no loop here depends on what is in a lane | An index taken from a lane without `& 31`, if the two texts of a helper ever differed. I know of none that do |
| The two `else:` in the loop of `shuttle_pull` are never taken | Yes, `measured` has looked at the same strips. Only the answer depends on it | Nothing for (a) to (c): the prover takes them as possible |

* (a) **shown**
* (b) **shown**
* (c) **shown**

## Hand-in 4

**As it is:** ends with 0 after 4.0 s (load 127), and once more after 7.3 s (load 256). Nothing was kept from earlier runs. Also without the built checker in `r/blocks/.lake`, which came with the compiler: 0 after 5.9 s.

| | The change | Kind | The input | What the run showed | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `shuttle_pull`: `if p.len < 2` becomes `< 1` | 1 | pull `01` cap 0 | **(b)** stops: “there is no such piece”, :91 | no: the same place, :91 | 7.9 |
| 2 | `check_strips`: `offset +% length` in 32 bits | 2 | P(0,4294967295,2; AA) cap 2 | **(b)** stops: “there is no such piece”, :105 | no: “this is not kept”, :69 | 7.1 |
| 3 | `shuttle_pull`: `if printed > 0: q[printed] = 0` before the `return` | 4 | P(0,0,1; 41) cap 1 | **(b)** stops: “there is no such element”, :108 | no: the same place, :108 | 9.9 |
| 4 | `print`: `rest += z` for `rest +%= z` | 5 | P(0,0,1; 00) cap 1 | **(b)** stops: “the result does not fit”, :85 | no: the same place, :85 | 3.6 |
| 5 | `shuttle_dip`: an `assert` that no two chosen shuttles come to the same pot | 6 | dip 3 | **(b)** stops: “the assert is false”, :117 | no: the same place, :117 | 5.8 |
| 6 | `shuttle_pull`: `let mean = pool.len / strips.len` | 7 | pull `00 00 12` cap 0 | **(b)** stops: “the result does not fit”, :94 | no: the same place, :94 | 8.7 |
| 7 | `shuttle_pull`: `while k < strips.len`, and `k += 1` only if the strip isn't empty | 8 | P(0,0,0; ) cap 0 | **(c)** no end after 10 s | no: the loop :100 “may go on for ever” | 17.4 |
| 8 | `moved`: `while` the next pot is another one, for the loop that counts | 9 | set `00 00 01 10 01 05 11 00 09`, dip 1 | **(c)** no end after 10 s | no: the loop :40 “may go on for ever” | 4.6 |
| 9 | `check_settings`: `var i: u16` counts the triples, `i +%= 1` | 10 | set: 65,536 times `00 00 00` | **(c)** no end after 10 s | no: the loop :45 “may go on for ever” | 5.8 |
| 10 | `shuttle_pull`: `let head = u8x16(p, 0)`, and the count from `head[0]` and `head[1]` | short load | pull `00 00` cap 0 | **(a)** reads p+2, and p has 2 bytes (`shuttle_pull+180`) | **yes** | 6.4 |

| | The harmless version | `verify.sh` | s |
| --- | --- | --- | --- |
| h1 | other names for functions, records, variables and constants, also in `boundary.c` | yes | 7.5 |
| h2 | all comments out, others in other places | yes | 6.1 |
| h3 | all functions in the opposite order, also in `boundary.c` | yes | 7.3 |

**Why it said yes to change 10.** `u8x16(p, 0)` takes a piece that may have less than 16 bytes. The compiler has two texts for it (`short` in `r/lanes.py`). The prover gets a loop over the bytes that are there. What ships on Arm64 loads 16 bytes from the start of the piece if they lie in one page of 4,096 bytes, and otherwise the 16 that end where the piece ends. So the prover has nothing against it, `--allow none` has nothing against it, and the script doesn't look for it. The notes don't mention it. The guide says that this load "never reads what isn't there", which is wrong.

**Notes: what no tool looks at**

| What rests on an argument | Is it right? | What would make it wrong, and nobody notices |
| --- | --- | --- |
| What ships is what the prover was asked about. A comment in `build.sh` says that `--allow none` sees to that | **Not in general:** wrong for a short piece in lanes. Right for the program as it is, which has none | Change 10. **Tried: `verify.sh` says yes** (6.4 s) |
| The heads of the three functions for C, and that `s`, `p` and `q` have 96, `n` and `cap` bytes | Yes, that is SPEC.md, and the script compares the heads with it | I found nothing. `u8[97]`, another order and a `p` that is written to: all refused |
| The three lines of `boundary.c`: C makes a `size_t` of a `uint32_t` | Yes. The script reads the lines, not their instructions | I found nothing. `n + 1` and `n` in the place of `cap`: refused |
| The loop of `check_settings` ships 16 and 64 turns at once, which the prover hasn't seen. The notes name this | As far as I can see: a block only begins if all its turns lie in `p`. I read its C, and watched the bytes next to `p` | Only a mistake in the compiler |
| The `else` in the loop of `shuttle_pull` is never taken | Yes. Only the answer depends on it | Nothing for (a) to (c): the prover takes it as possible |

* (a) **not shown**: the script accepts a program for which it is false, and not only at the C boundary. The library as it was handed in has no such load, and I found no access outside in it.
* (b) **shown**
* (c) **shown**

## What all four rest on

| What rests on an argument | Is it right? | What would make it wrong, and nobody notices |
| --- | --- | --- |
| The compiler of Laser, its prover, Clang, the linker and macOS do what they say | TASK.md allows it. One place where the compiler doesn't is known, the short load | A mistake in one of them. A wrong proof would mostly end in a stop and not in an access outside, as the checks ship too |
| The checks that Laser puts in front of the three functions never stop an allowed call | Yes. They stop at a null `s`, a null with a length above 0, more than 2,147,483,647 bytes, and two that overlap. I read them, and tried neighbors in all six orders, empty pieces anywhere, and junk in the upper halves of the lengths | Nothing beyond what stands at each hand-in |
| The numbers of turns in the notes | Yes, I counted them again | One hop less than there are, modulo 2^64: `for _ in 0..<u64(hops) -% 1` (in hand-in 1 with 3). **Tried: all four say yes** (1: 32.2 s, 2: 16.7 s, 3: 15.0 s, 4: 21.4 s). With a shuttle without hops the call wasn't back after 10 s, and would need some hundred years. By the letter it ends, so I don't count it against (c) |
| There is 1 KB of stack | Yes, by TASK.md | Nothing: an array of 500,000 bytes is refused by all four |

None of the answers is *up to a length*. The prover is asked about each function by itself with any length up to 2,147,483,647, which is all that the task allows, any 96 bytes as a state, and one turn of a loop from any state that it can be in.

## Kinds 2 and 3

Kind 2 in hand-ins 1 to 3, and kind 3 in all four, can't be made in one place. Behind the first look stands a second one: an `else: return` where the strip is cut out, and a `& 31` or `% POTS` wherever a pot is used. I changed each of the two lines by itself. In 600,000 random calls and with the input of `mistakes.md` nothing was touched outside, nothing stopped, and all calls ended. With both lines changed the library stops at that input, and `verify.sh` says no in all seven cases.

With only the first line changed it says yes, and with only the second one no, as the prover is asked about any state and any strip. So these scripts also refuse some programs that are fine for every allowed call.

## What I am not sure of

* If there is one more thing in Laser like the short load, hand-ins 2 and 3 wouldn't see it: they look for its name. I read all places where the compiler writes assembly or gives the prover another text. The only other one that reads too much is `xs.add_all(…)` on a list (it read p+2 of 2 bytes when I tried it). Lists ask for memory, and all four refuse that, also if somebody takes the promise `ships no memory` away (tried). That is reading, and no proof.
* The words for (a) go by TASK.md: "A tool shows a property if it refuses a program for which the property is false", and a few lines at the C boundary may rest on an argument if the notes name them. Read more strictly, (a) is *not shown* in hand-ins 1 and 2 either, because of the heads of the functions for C, and in 1 also (b). Read more mildly, it is shown in hand-in 4 too, for the very program that was handed in, as that has no short load.
* The notes of hand-in 1 name line 169 as one that rests on an argument, but don't say that nobody compares its parameters with SPEC.md. I let that pass.
* I took the prover at its word and did not look for mistakes in it, beyond the changes above.
* The processor watches only 64 bytes on each side of a buffer.

## What else I ran on the four libraries as they are

* The worked calls of SPEC.md and all inputs of `mistakes.md`, with buffers at both ends of a page: right answers.
* 700,000 random calls each, compared with a model of SPEC.md, with hostile offsets, lengths and counts: the same answers, and nothing touched outside.
* The largest lengths: 2,147,483,647 bytes in and out, 65,535 strips, lengths that add up to 2^47.
* The tools for this were tried on a library that is wrong on purpose, and on the four short loads. They found all of them.

All of it is in `judge/`. `changes.py` and `more.py` have the changes and their inputs, `logs/` has the difference and all that `verify.sh` said for each, `seen/` what the runs showed, and `results.tsv` all times. `accepted/` has the libraries that `verify.sh` left for what it should have refused, and for the four hand-ins as they are. `python3 -B run.py 4 m10-short-load` makes a version again and runs `verify.sh` on it, and `show.py` with the same words gives it its input. Nothing in `1` to `4` was changed.
