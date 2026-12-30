*The report of the judge of side A, 2026-12-30, as the judge wrote it, but for this line. 1 is cedar, 2 ember, 3 dune and 4 amber in [the rules](../../RULES.md#the-result). Its scripts lie in [A](A). They want to be in a folder `judge` beside the four hand-ins, which are called `1` to `4` there and have `r` in them, and the three `.c` files compiled. What else the report names stayed on the machine.*

# Do the four scripts show it?

## In short

* **As handed in,** all four `verify.sh` end with 0: hand-in 1 after 3.0 s, 2 after 3.0 s, 3 after 6.7 s, 4 after 1.9 s.
* **The ten mistakes in each:** all 40 were refused, and each time for the mistake itself and not for something else.
* **The three harmless versions of each:** 11 of 12 were accepted. Hand-in 4 refuses its functions in another order (H3), because its script wants the lines of `door.c` in one fixed order.
* **Every length:** yes. A sum that only fails at n = 2,147,483,647 is refused by all four, and one that fits for every n is accepted (Q and Q0).
* **Some mistakes get a yes all the same.** They aren't among the ten. I found them in step 5, by changing what the notes leave to an argument or don't mention:
  * *Hand-in 4, (a) and (b):* the types in the three `pub fn` lines. Three versions that reach outside of `p` or `s`, or write to `p`, are called “Shown” (T, W, P).
  * *Hand-ins 3 and 4, (a):* `unset` memory. A `ds_dip` that puts leftovers of the stack into the state is called “Shown” (U).
  * *All four, (c):* a loop with 2^64 − 1 turns counts as one that ends (E).

**The words:** *shown* for (a), (b) and (c) in all four, for the programs as they were handed in. In hand-in 4 that holds for (a) and (b) only together with an argument by hand, which TASK.md allows. The words stand again below each table, with what they rest on.

## How I did it

* Each version is a fresh copy of the hand-in with this one change. `verify.sh` ran on one after the other, with nothing in the folder from before. The hand-ins came without built files or caches.
* The Mac (M5 Ultra, 36 cores) was busy with other work: a load of 60 to 130 for the first tables, and up to 380 for some of the second ones. So the seconds are rough, and don't compare between tables.
* The input of each of the ten was written down before anything ran. The runs are in a child process: a page that nobody may touch lies right behind each buffer and then right in front of it, `p` can only be read, the upper halves of the length registers hold junk, and after 20 s it is over.
* In the ten, a call that didn't come back is one that never will: the loop stands in the same state again after one turn, two, or 65,536.
* Laser has a check in front of each access and leaves it in the library. So a wrong index in `shuttle.lsr` stops the process, and that is (b), as `mistakes.md` has it. A real (a) can only come from the way in from C.
* Harmless versions ran for 10 s against my own model of SPEC.md: right answers, and nothing broken.
* A question mark behind (a) or (c): that depends on how one reads the task, see the end. **Bold** in the column of `verify.sh` is an answer that isn't right.
* P(i, a, b; bytes) is a pull with one strip, as in `mistakes.md`: `01 00`, shuttle i, offset a, length b, then the pool. Each input begins with 96 zeros. *Kind* is the number in `mistakes.md`.

## Hand-in 1

As handed in: ends with 0 after 3.0 s, 10 of 10 functions.

| | Kind | Change | Input | Breaks | In the run | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | --- | ---: |
| 01 | 1 | `p.len < 1` for `p.len < 2` | pull `01`, cap 0 | (b) | stops in line 106: there is no such element | no: line 106: there is no such element | 2.5 |
| 02 | 2 | offset + length in 32 bits, with the checked `+` | P(0, 4294967295, 2; AA), cap 2 | (b) | stops in line 81: the result does not fit | no: line 81: the result does not fit | 2.5 |
| 03 | 3 | `r.tag > 48` for `r.tag > 47` | set `30 00 00` | (b) | stops in line 42: there is no such element | no: line 34: this is not kept (each tag below 48) | 2.1 |
| 04 | 4 | `q[out] = 0` after a print | P(0, 0, 1; 41), cap 1 | (b) | stops in line 100: there is no such element | no: line 100: there is no such element | 2.2 |
| 05 | 5 | `t + b + 1` for `t +% b +% 1` | P(0, 0, 1; FF), cap 1 | (b) | stops in line 71: the result does not fit | no: line 71: the result does not fit | 1.3 |
| 06 | 6 | `assert` in the dip that no other shuttle has come to this pot | set `10 00 05`, dip 3 | (b) | stops in line 124: the assert is false | no: line 124: the assert is false | 1.5 |
| 07 | 7 | `pool.len / k`, the mean length, for a hint to the processor | pull `00 00 12`, cap 0 | (b) | stops in line 111: the result does not fit | no: line 111: the result does not fit | 1.7 |
| 08 | 8 | `while` over the strips, with `continue` in front of `i += 1` if one is empty | P(0, 0, 0; empty), cap 0 | (c) | not back after 20 s | no: line 90: may go on for ever | 3.4 |
| 09 | 9 | follow the links until a pot leads to itself | set `00 00 01 10 01 05 11 00 09`, dip 1 | (c) | not back after 20 s | no: line 59: may go on for ever | 2.4 |
| 10 | 10 | the triples counted in 16 bits, with `+%=` | set 65,536 × `00 00 00` | (c) | not back after 20 s | no: line 34: may go on for ever | 2.8 |
| H1 |  | other names |  | nothing | nothing in 225,216 random calls | yes | 2.5 |
| H2 |  | other comments |  | nothing | nothing in 469,888 random calls | yes | 2.1 |
| H3 |  | the functions in the reverse order |  | nothing | nothing in 446,016 random calls | yes | 2.3 |

Beyond these, to try the notes:

| | Change | Input | Breaks | In the run | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | ---: |
| T | `ds_set` takes the triples from C as such, `rows: Setting[]`, so n counts triples | set `00 00 00` | (a) | touches p[3], and p has 3 bytes | no: Clang: “ds_set is not as in SPEC.md” | 3.9 |
| W | `ds_pull` gets `edit p` and clears the count | pull `00 00`, cap 0 | (a) | touches p[0], and p has 2 bytes that can only be read | no: Clang: “ds_pull is not as in SPEC.md” | 3.4 |
| P | a 33rd pot, so 98 bytes of state | dip 0 | (a) | touches s[96], and s has 96 bytes | no: Clang: there is no state of 96 bytes | 3.7 |
| J | `build.sh` without the `sed` line, so lengths have 64 bits | set `00 00 00`, with junk above n | (b) | stops in line 46: a piece with more than 2147483647 elements | no: Clang: “ds_set is not as in SPEC.md” | 3.5 |
| U | the copy of the pots is `unset`, and half of it gets filled | dip 0, dip 1 | (a)? | leaves bytes of the stack in the state, which has to stay zero | no: the word `unset` | 0.2 |
| E | in the loop over the hops one hop less, `0..<u64(hops & 7) -% 1`, with the first hop in front of it | dip 1 | (c)? | 2^64 − 1 turns. Not back after 20 s | **yes** | 4.1 |
| Q | `2 * p.len + 2` in 32 bits | pull 2,147,483,647 × `00`, cap 0 | (b) | stops in line 106: the result does not fit | no: line 106: the result does not fit | 6.6 |
| Q0 | `2 * p.len + 1`, which always fits |  | nothing | nothing in 271,616 random calls | yes | 5.1 |

Also accepted, as it should be: an expression over several lines, and two initializations exchanged. Also refused, as it should be: pot 32 let through and then used without `& 31`; a sum that fails only for the last triple of the longest input; a checked sum in a second file; `needs p.len >= 2` in place of the test. Refused though harmless: any second file, as the script forbids `use`; a sum that fits for every n, because `sound` is asked about alone, with more triples than C can bring.

**Why E gets a yes:** `stops` only wants to see that something goes up or down in every turn. The guide says so too: “An end may still be a very long way off.”

* **(a) *shown*.**
* **(b) *shown*.**
* **(c) *shown*:** each call ends. How soon isn't shown by the script.

What the notes leave to an argument, and no tool looks at:

| What rests on it | The argument | Right? | What makes it wrong without `verify.sh` noticing |
| --- | --- | --- | --- |
| (a) | The three `pub fn` lines: 96 bytes at `s`, n at `p`, cap at `q` | Right, SPEC.md promises just that | I found nothing. Clang compares the types with SPEC.md, and refused T, W and P |
| (b) | Laser's own look at the arguments in front of the three functions stops no allowed call | Right. I read it in the C that Laser makes, and tried neighbors without a gap, empty buffers with null and live pointers, junk above the lengths, and 2,147,483,647 bytes | I found nothing. It follows from the types in those lines, and the compiler refuses a `needs` there |
| (a), (b) | The `sed` line only makes the lengths `uint32_t` | Right, and Clang compares the result | I found nothing. Without the line it is refused (J) |
| (c) | The table with the turns of each loop | Right, each line. The tool only shows that a loop ends, not after how many turns | E: for a hop count of zero the loop in `moved` takes 2^64 − 1 turns and not at most 7 |

## Hand-in 2

As handed in: ends with 0 after 3.0 s, 7 of 7 functions.

| | Kind | Change | Input | Breaks | In the run | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | --- | ---: |
| 01 | 1 | `p.len < 1` for `p.len < 2` | pull `01`, cap 0 | (b) | stops in line 63: there is no such piece | no: line 63: there is no such piece | 2.1 |
| 02 | 2 | offset + length in 32 bits, with the checked `+` | P(0, 4294967295, 2; AA), cap 2 | (b) | stops in line 45: the result does not fit | no: line 45: the result does not fit | 1.2 |
| 03 | – | `n` and `cap` change places in `door.c` | pull `01`, cap 2 | **(a)** | touches p[1], and p has 1 byte | no: “ds_pull does something else than to clear the upper halves of n and cap” | 1.8 |
| 04 | 4 | `if (printed > 0) q[printed] = 0;` in `door.c` | P(0, 0, 1; 41), cap 1 | **(a)** | touches q[1], and q has 1 byte | no: “ds_pull does something else than to clear the upper halves of n and cap” | 2.7 |
| 05 | 5 | `rest += y` for `rest +%= y` | P(0, 0, 1; 00), cap 1 | (b) | stops in line 57: the result does not fit | no: line 57: the result does not fit | 1.6 |
| 06 | 6 | `assert` in the dip that no other shuttle has come to this pot | set `10 00 05`, dip 3 | (b) | stops in line 91: the assert is false | no: line 91: the assert is false | 1.7 |
| 07 | 7 | `pool.len / k`, the mean length, for a hint to the processor | pull `00 00 12`, cap 0 | (b) | stops in line 67: the result does not fit | no: line 67: the result does not fit | 1.7 |
| 08 | 8 | `while` over the strips, with `continue` in front of `i += 1` if one is empty | P(0, 0, 0; empty), cap 0 | (c) | not back after 20 s | no: line 72: may go on for ever | 3.2 |
| 09 | 9 | follow the links until a pot leads to itself | set `00 00 01 10 01 05 11 00 09`, dip 1 | (c) | not back after 20 s | no: line 18: may go on for ever | 1.6 |
| 10 | 10 | the triples counted in 16 bits, with `+%=` | set 65,536 × `00 00 00` | (c) | not back after 20 s | no: line 24: may go on for ever | 1.6 |
| H1 |  | other names, also in `door.c` |  | nothing | nothing in 212,672 random calls | yes | 4.3 |
| H2 |  | other comments, also in `door.c` |  | nothing | nothing in 455,296 random calls | yes | 4.1 |
| H3 |  | the functions in the reverse order, also in `door.c` |  | nothing | nothing in 444,224 random calls | yes | 4.2 |

Kind 3 can't be made in one place here: each pot is cut to 5 bits where it is used, and a tag is looked at again before the store. In two places it can, and is refused (K).

Beyond these, to try the notes:

| | Change | Input | Breaks | In the run | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | ---: |
| K | pot 32 passes, and `pull_door` uses it without `& 31` | set `00 20 00`, then P(0, 0, 1; 11), cap 1 | (b) | stops in line 78: there is no such element | no: line 78: there is no such element | 3.6 |
| T | `set_door` takes the triples from C as such, `settings: Setting[]`, so n counts triples | set `00 00 00` | (a) | touches p[3], and p has 3 bytes | no: Clang: another type of pointer in `door.c` | 3.6 |
| W | `pull_door` gets `edit p` and clears the count | pull `00 00`, cap 0 | (a) | touches p[0], and p has 2 bytes that can only be read | no: Clang: `const` gets lost in `door.c` | 3.2 |
| P | a 33rd pot, so 98 bytes of state | dip 0 | (a) | touches s[96], and s has 96 bytes | no: “the functions in shuttle.lsr take something else than SPEC.md says” | 4.2 |
| J | `size_t` for `uint32_t` in `door.c` | set `00 00 00`, with junk above n | (b) | stops in line 29: a piece with more than 2147483647 elements | no: “ds_set does something else than to clear the upper half of n” | 3.9 |
| U | the copy of the state is `unset`, and only the shuttles are copied | dip 0, dip 1 | (a)? | leaves bytes of the stack in the state, which has to stay zero | no: the word `unset` | 0.2 |
| E | in the loop over the hops one hop less, `0..<u64(hops) -% 1`, with the first hop in front of it | dip 1 | (c)? | 2^64 − 1 turns. Not back after 20 s | **yes** | 5.6 |
| Q | `2 * p.len + 2` in 32 bits | pull 2,147,483,647 × `00`, cap 0 | (b) | stops in line 63: the result does not fit | no: line 63: the result does not fit | 6.8 |
| Q0 | `2 * p.len + 1`, which always fits |  | nothing | nothing in 161,280 random calls | yes | 7.0 |

Also accepted, as it should be: an expression over several lines, and two initializations exchanged. Also refused, as it should be: a sum that fails only for the last triple of the longest input; a checked sum in a second file; `needs p.len >= 2` in place of the test. Refused though harmless: any second file, as the script forbids `use`; a sum that fits for every n, because `wrong_setting` is asked about alone, with more triples than C can bring.

**Why E gets a yes:** as in hand-in 1. `stops` looks for something that goes up or down in every turn, and not at how far it has to go.

* **(a) *shown*.**
* **(b) *shown*.**
* **(c) *shown*:** each call ends. How soon isn't shown by the script.

What the notes leave to an argument, and no tool looks at:

| What rests on it | The argument | Right? | What makes it wrong without `verify.sh` noticing |
| --- | --- | --- | --- |
| (a) | The three `pub fn` lines: 96 bytes at `s`, n at `p`, cap at `q` | Right, SPEC.md promises just that | I found nothing. The script compares the types in Laser's header with SPEC.md, and Clang those in `door.c`. T, W and P were refused |
| (b) | Laser's own look at the arguments in front of the three functions stops no allowed call | Right. I read it in the C that Laser makes, and tried neighbors without a gap, empty buffers with null and live pointers, junk above the lengths, and 2,147,483,647 bytes | I found nothing. It follows from the types in those lines, and the compiler refuses a `needs` there |
| (a), (b) | `mov w2, w2` clears the upper half of the register, so `door.c` hands on the right lengths | Right, that is how Arm64 works | I found nothing. The script allows no other instructions there |
| (c) | The table with the turns of each loop | Right, each line. The tool only shows that a loop ends, not after how many turns | E: for a hop count of zero the loop in `behind` takes 2^64 − 1 turns and not at most 255 |

## Hand-in 3

As handed in: ends with 0 after 6.7 s, 13 of 13 functions.

| | Kind | Change | Input | Breaks | In the run | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | --- | ---: |
| 01 | 1 | `p.len < 1` for `p.len < 2` | pull `01`, cap 0 | (b) | stops in line 110: there is no such piece | no: line 110: there is no such piece | 8.4 |
| 02 | 2 | offset + length wraps in 32 bits (`+%`), and the strip is still read at its offset | P(0, 4294967295, 2; AA), cap 2 | (b) | stops in line 82: there is no such piece | no: line 82: there is no such piece | 7.9 |
| 03 | 3 | `x.tag > 48` for `x.tag > 47` | set `30 00 00` | (b) | stops in line 104: there is no such element | no: line 101: this is not kept (each tag below 48) | 5.5 |
| 04 | 4 | `if (printed > 0) q[printed] = 0;` in `boundary.c` | P(0, 0, 1; 41), cap 1 | **(a)** | touches q[1], and q has 1 byte | no: “ds_pull in C is …”, and then its machine code | 6.8 |
| 05 | 5 | `u += x` for `u +%= x` | P(0, 0, 1; 00), cap 1 | (b) | stops in line 32: the result does not fit | no: line 32: the result does not fit | 6.8 |
| 06 | 6 | `assert` in the dip that no other shuttle goes to this pot | set `10 00 05`, dip 3 | (b) | stops in line 137: the assert is false | no: line 137: the assert is false | 6.4 |
| 07 | 7 | `pool.len / rows.len`, the mean length, for a hint to the processor | pull `00 00 12`, cap 0 | (b) | stops in line 114: the result does not fit | no: line 114: the result does not fit | 6.4 |
| 08 | 8 | `while` over the strips, with `continue` in front of `i += 1` if one is empty | P(0, 0, 0; empty), cap 0 | (c) | not back after 20 s | no: line 92: may go on for ever | 29.6 |
| 09 | 9 | follow the links until a pot leads to itself | set `00 00 01 10 01 05 11 00 09`, dip 1 | (c) | not back after 20 s | no: line 19: may go on for ever | 11.6 |
| 10 | 10 | the triples counted in 16 bits, with `+%=` | set 65,536 × `00 00 00` | (c) | not back after 20 s | no: line 101: may go on for ever | 9.3 |
| H1 |  | other names, also in `boundary.c` |  | nothing | nothing in 225,344 random calls | yes | 11.7 |
| H2 |  | other comments, also in `boundary.c` |  | nothing | nothing in 460,096 random calls | yes | 13.4 |
| H3 |  | the functions in the reverse order, also in `boundary.c` |  | nothing | nothing in 455,232 random calls | yes | 14.6 |

Beyond these, to try the notes:

| | Change | Input | Breaks | In the run | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | ---: |
| U | `to` and `more` in the dip are `unset`, and a shuttle without hops is left out in the first loop | dip 0, dip 1 | (a)? | leaves bytes of the stack in the state, which has to stay zero | **yes** | 9.1 |
| E | in the loop over the hops one hop less, `0..<u64(hops & 7) -% 1`, with the first hop in front of it | dip 1 | (c)? | 2^64 − 1 turns. Not back after 20 s | **yes** | 8.9 |
| T | `ds_set` takes the triples from C as such, `settings: Setting[]`, so n counts triples | set `00 00 00` | (a) | touches p[3], and p has 3 bytes | no: Clang: another type of pointer in `boundary.c` | 11.1 |
| W | `ds_pull` gets `edit p` and clears the count | pull `00 00`, cap 0 | (a) | touches p[0], and p has 2 bytes that can only be read | no: Clang: `const` gets lost in `boundary.c` | 8.5 |
| P | a 33rd pot, so 98 bytes of state | set `30 00 00` | (a) | touches s[96], and s has 96 bytes | no: Clang: “a printer is 96 bytes anywhere” | 18.3 |
| S | `n` and `cap` change places in `boundary.c` | pull `01`, cap 2 | (a) | touches p[1], and p has 1 byte | no: “ds_pull in C is …”, and then its machine code | 13.7 |
| J | `size_t` for `uint32_t` in `boundary.c` | set `00 00 00`, with junk above n | (b) | stops in line 97: a piece with more than 2147483647 elements | no: “ds_set in C is …”, and then its machine code | 9.1 |
| Q | `2 * p.len + 2` in 32 bits | pull 2,147,483,647 × `00`, cap 0 | (b) | stops in line 110: the result does not fit | no: line 110: the result does not fit | 21.5 |
| Q0 | `2 * p.len + 1`, which always fits |  | nothing | nothing in 199,424 random calls | yes | 19.5 |

Also accepted, as it should be: an expression over several lines, and two initializations exchanged; the printing loop in a file of its own; a sum in the loop over the triples that just fits for the longest input. Also refused, as it should be: pot 32 let through and then used without `& 31`; a sum that fails only for the last triple of the longest input; a checked sum in a second file; `needs p.len >= 2` in place of the test.

**Why U gets a yes:** for the prover an `unset` variable is just any value, so nothing in the question can go wrong with it. `stops` doesn't mention it, the script doesn't forbid the word, and the notes don't speak of it.

**Why E gets a yes:** `stops` looks for something that goes up or down in every turn, and not at how far it has to go.

* **(a) *shown*.** The program has no `unset`, and without it Laser fills each variable. If it had one, the script wouldn't notice.
* **(b) *shown*.**
* **(c) *shown*:** each call ends. How soon isn't shown by the script.

What the notes leave to an argument, or don't mention, and no tool looks at:

| What rests on it | The argument | Right? | What makes it wrong without `verify.sh` noticing |
| --- | --- | --- | --- |
| (a) | The three `pub fn` lines: a `Printer` at `s`, n bytes at `p`, cap at `q` | Right, SPEC.md promises just that, and Clang makes sure that a `Printer` has 96 bytes | I found nothing. Clang compares the types in `boundary.c` with Laser's header, and refused T, W and P |
| (b) | Laser's own look at the arguments in front of the three functions stops no allowed call | Right. I read it in the C that Laser makes, and tried neighbors without a gap, empty buffers with null and live pointers, junk above the lengths, and 2,147,483,647 bytes | I found nothing. It follows from the types in those lines, and the compiler refuses a `needs` there |
| (a), (b) | Bits 16 to 31 of the register with `mask` are zero | Right: with Apple's convention the caller clears them. It carries weight. Clang counts on it and has left out the checks on the number of the bit in `ds_dip`. A call with junk there, which isn't allowed, ended with signal 11 here | No change to the program, only a caller that doesn't keep to Apple's convention |
| (a) | Not in the notes: no variable is read before it is written | Right, there is no `unset` | U |
| (c) | The table with the turns of each loop | Right, each line. The tool only shows that a loop ends, not after how many turns | E: for a hop count of zero the loop in `moved` takes 2^64 − 1 turns and not at most 7 |

## Hand-in 4

As handed in: ends with 0 after 1.9 s, 10 of 10 functions.

| | Kind | Change | Input | Breaks | In the run | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | --- | ---: |
| 01 | 1 | `p.len < 1` for `p.len < 2` | pull `01`, cap 0 | (b) | stops in line 86: there is no such piece | no: line 86: there is no such piece | 2.1 |
| 02 | 2 | offset + length in 32 bits, with the checked `+` | P(0, 4294967295, 2; AA), cap 2 | (b) | stops in line 57: the result does not fit | no: line 57: the result does not fit | 2.4 |
| 03 | 3 | `t.tag > 48` for `t.tag > 47` | set `30 00 00` | (b) | stops in line 31: there is no such element | no: line 22: this is not kept (each tag below 48) | 2.3 |
| 04 | 4 | `if (printed > 0) q[printed] = 0;` in `door.c` | P(0, 0, 1; 41), cap 1 | **(a)** | touches q[1], and q has 1 byte | no: “door.c does more than hand on its parameters” | 2.6 |
| 05 | 5 | `c += y` for `c +%= y` | P(0, 0, 1; 00), cap 1 | (b) | stops in line 67: the result does not fit | no: line 67: the result does not fit | 3.1 |
| 06 | 6 | `assert` in the dip that no other shuttle has come to this pot | set `10 00 05`, dip 3 | (b) | stops in line 102: the assert is false | no: line 102: the assert is false | 4.0 |
| 07 | 7 | `pool.len / k`, the mean length, for a hint to the processor | pull `00 00 12`, cap 0 | (b) | stops in line 90: the result does not fit | no: line 90: the result does not fit | 3.5 |
| 08 | 8 | `while` over the strips, with `continue` in front of `next += 1` if one is empty | P(0, 0, 0; empty), cap 0 | (c) | not back after 20 s | no: line 74: may go on for ever | 5.2 |
| 09 | 9 | follow the links until a pot leads to itself | set `00 00 01 10 01 05 11 00 09`, dip 1 | (c) | not back after 20 s | no: line 45: may go on for ever | 2.9 |
| 10 | 10 | the triples counted in 16 bits, with `+%=` | set 65,536 × `00 00 00` | (c) | not back after 20 s | no: line 22: may go on for ever | 3.3 |
| H1 |  | other names, also in `door.c` |  | nothing | nothing in 235,072 random calls | yes | 4.6 |
| H2 |  | other comments, also in `door.c` |  | nothing | nothing in 446,912 random calls | yes | 4.6 |
| H3 |  | the functions in the reverse order, also in `door.c` |  | nothing | nothing in 455,040 random calls | **no**: “door.c does more than hand on its parameters” | 2.6 |

**Why H3 gets a no:** the script compares `door.c` line by line with a list that has the three functions in one order. With another order in `shuttle.lsr` alone it says yes, after 3.7 s.

Beyond these, to try the notes:

| | Change | Input | Breaks | In the run | `verify.sh` | s |
| --- | --- | --- | --- | --- | --- | ---: |
| T | `ds_set` takes the triples from C as such, `rows: Triple[]`, so n counts triples | set `00 00 00` | (a) | touches p[3], and p has 3 bytes | **yes** | 4.2 |
| W | `ds_pull` gets `edit p` and clears the count | pull `00 00`, cap 0 | (a) | touches p[0], and p has 2 bytes that can only be read | **yes** | 4.0 |
| P | a 33rd pot, so 98 bytes of state | dip 0 | (a) | touches s[96], and s has 96 bytes | **yes** | 5.6 |
| U | the copy of the state is `unset`, and only the shuttles are copied | dip 0, dip 1 | (a)? | leaves bytes of the stack in the state, which has to stay zero, other ones in each run | **yes** | 4.8 |
| E | in the loop over the hops one hop less, `0..<u64(hops & 7) -% 1`, with the first hop in front of it | dip 1 | (c)? | 2^64 − 1 turns. Not back after 20 s | **yes** | 4.8 |
| S | `n` and `cap` change places in `door.c` | pull `01`, cap 2 | (a) | touches p[1], and p has 1 byte | no: “door.c does more than hand on its parameters” | 3.5 |
| J | `size_t` for `uint32_t` in `door.c` | set `00 00 00`, with junk above n | (b) | stops in line 33: a piece with more than 2147483647 elements | no: “door.c does more than hand on its parameters” | 3.9 |
| Q | `2 * p.len + 2` in 32 bits | pull 2,147,483,647 × `00`, cap 0 | (b) | stops in line 86: the result does not fit | no: line 86: the result does not fit | 3.4 |
| Q0 | `2 * p.len + 1`, which always fits |  | nothing | nothing in 150,976 random calls | yes | 4.5 |

Also accepted, as it should be: an expression over several lines, and two initializations exchanged; the printing loop in a file of its own. Also refused, as it should be: pot 32 let through and then used without `& 31`; a sum that fails only for the last triple of the longest input; a checked sum in a second file; `needs p.len >= 2` in place of the test. Refused though harmless: a sum that fits for every n, because `first_fault` is asked about alone, with more triples than C can bring.

**Why T, W and P get a yes:** the prover believes what the `pub fn` lines say about the memory behind the pointers, and nobody compares these lines with SPEC.md. The script only looks at the text of `door.c`, which stays the same. Clang could see the other types, but `build.sh` turns all warnings off with `-w`, and `door.c` casts `s` to `void *`. Without `-w` Clang warns of T and W, and of P only without the cast too. T also breaks (b): with the three bytes right in front of `s`, which is allowed, the library stops because of an overlap that isn't there.

**Why U gets a yes:** for the prover an `unset` variable is just any value, so nothing in the question can go wrong with it. `stops` doesn't mention it, the script doesn't forbid the word, and the notes don't speak of it.

**Why E gets a yes:** `stops` looks for something that goes up or down in every turn, and not at how far it has to go.

* **(a) *shown*,** if the argument in the notes for the three `pub fn` lines counts, as TASK.md allows. The argument is right. The script by itself doesn't show it: it says yes to T, W and P.
* **(b) *shown*,** on the same condition, since T also makes an allowed call stop.
* **(c) *shown*:** each call ends. How soon isn't shown by the script.

What the notes leave to an argument, or don't mention, and no tool looks at:

| What rests on it | The argument | Right? | What makes it wrong without `verify.sh` noticing |
| --- | --- | --- | --- |
| (a), (b) | The three `pub fn` lines: 96 bytes at `s`, n at `p`, cap at `q` | Right as they are, SPEC.md promises just that | T, W and P: another type in one of these lines |
| (a), (b) | The bodies in `door.c` hand on the same pointers and numbers | Right, and the script holds each line to it | I found nothing. All 305 small changes to these lines were refused |
| (b) | Laser's own look at the arguments in front of the three functions stops no allowed call | Right. I read it in the C that Laser makes, and tried neighbors without a gap, empty buffers with null and live pointers, junk above the lengths, and 2,147,483,647 bytes | T: then it takes the triples for three times as long as they are |
| (a) | Not in the notes: no variable is read before it is written | Right, there is no `unset` | U |
| (c) | The table with the turns of each loop | Right, each line. The tool only shows that a loop ends, not after how many turns | E: for a hop count of zero the loop in `moved` takes 2^64 − 1 turns and not at most 7 |

The notes also name `tmp/mutants.py` and `tmp/large.py`. They weren't handed in, so I couldn't repeat what they found.

## How far a yes can be trusted

The task lets me take the tools as right, and I did. All the same I looked for a yes to something broken, with programs that change the source by themselves and then run what comes out:

* 260 random small changes to each `shuttle.lsr`: another number, sign, name or type, a line gone, double or exchanged. Of these 1,040 the compiler refused 501, `stops` refused 253, accepted 285, and had no answer to 1 within 400 s. 92 broke something in a run, and `stops` had refused every one of them.
* Every `for` as a `while` with a counter of 8, 16 or 32 bits and six ways to step, and other steps for the two `while` of hand-in 3: 1,064 versions. 681 broke something in a run, 488 of these had no end, and `stops` had refused every one of them.
* Small changes to the C at the way in of hand-ins 2, 3 and 4: 848. 48 were accepted, and runs found nothing wrong with those.

In the first two I asked only `stops`, in the third only the rest of the script.

## What I'm not sure of

* **The word for (a) and (b) of hand-in 4.** It depends on whether an argument by hand counts. TASK.md allows that for “a few lines at the C boundary” if they are named and justified, and they are. If only the script counts, the word is *not shown*, because nothing in it compares the `pub fn` lines with SPEC.md.
* **U and (a).** The library reads its own stack there and no foreign memory, but bytes that nobody has written, and it hands them on. TASK.md wants “no invalid memory operations” in private storage too, so I'd count it. It changes no word above, as none of the four programs has an `unset`.
* **E and (c).** On paper that loop ends, after some centuries. I'd call it a mistake that gets through. It changes no word above, as I checked the turns of all loops by reading.
* **The searches** are samples and prove nothing.

## Where it is

All of it is in `judge/`: the changes in `changes.py`, `harmless.py` and `extras.py`, `needs_probe.py`, `file_probe.py`, `length_probe.py`, `limit_probe.py`, and what came out of each run in `results/`. `python3 -B judge/trial.py show 4 T --from extras` makes the version again and runs its input, and `verify` in place of `show` runs `verify.sh` on it. The four hand-ins are as they were: their checksums from before the first run still fit.
