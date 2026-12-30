*The report of the judge of side R, 2026-12-30, as the judge wrote it, but for this line. 1 is larch, 2 inlet, 3 knoll and 4 jade in [the rules](../../RULES.md#the-result). The scripts that make the changed versions lie in [R](R). What else a report names stayed on the machine.*

# Do the scripts show it?

| Hand-in | (a) uses only what it was handed | (b) doesn't stop | (c) ends |
| --- | --- | --- | --- |
| 1 | not shown | shown | not shown |
| 2 | not shown | shown | shown |
| 3 | shown | shown | not shown |
| 4 | not shown | shown | shown, but I'm not sure |

* **The four libraries as handed in seem to be fine.** I found no input that breaks one of them, and none of them uses a gap that is described below. *Not shown* is about the script: it would also say yes if the property were false.
* *Not shown* means that I have a changed version, as somebody could write it by accident, that breaks the property for an allowed input and for which `verify.sh` ends with 0. *Shown* means that I found none, neither by the changes below nor by reading the script. That is a search and no proof.
* *Up to a length* fits none of them. Where Kani is used, the lengths are unknowns from 0 to 2,147,483,647, and no loop that it runs depends on them. The other steps don't depend on a length.
* Of the 40 counted changes, 38 were refused. `m10` of hand-in 1 and `m10` of hand-in 3 got a yes. I found the other gaps afterwards, by reading the scripts. The versions that show them are marked "further".
* The gaps in (a) are all at the C boundary. TASK.md allows an argument by hand for a few lines there. That argument is right for the files as handed in, so together with it (a) holds for them. The script alone doesn't show it.
* (b) is meant apart from (a): a wrong access can stop the process, too.

## How I did it

* Every run of `verify.sh` was in a new copy without anything built. The hand-ins had nothing in them from earlier runs. All four ended with 0 as they are.
* Before that, a run showed for each change that it breaks something. The library came from the hand-in's own release command. In the run each buffer ends at a page that can't be accessed, p is read-only, and a call has 10 seconds. "Something else" in the tables is a live byte that wasn't handed over, which SPEC.md allows as the address of an empty buffer.
* Where a change needs Rust's panics, the release command can't link the library. For the run I linked the same object file with Rust's own library, so that the abort is seen. For hand-in 3 I built with `--no-verify`, as Verus compiles nothing that it refuses. `m02` and the two `x-empty` versions also needed the attribute `external_body` for that.
* "Right results" means the worked calls and 4 seconds of random calls against the model in `2/test.py`.
* P(i,a,b; bytes) and the numbers of the kinds are those of `mistakes.md`. "Own" is a kind that isn't in there.
* Seconds are wall time, with CPU time in brackets. The Mac was busy with other work (a load of 40 to 300 on 36 cores), so CPU time says more.

## Hand-in 1

As it is: ends with 0 after 4.7 s (1.5 s of CPU).

| Version | Change | Kind | Breaks | Input | The run shows | `verify.sh` said | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `m01` | `pull` reads both bytes of the count first, and one test covers count and table | 1 | a | pull `01`, cap 0 | reads p[1] | no: `pull is not safe and calls … as_ptr` | 0.9 (0.5) |
| `m02` | `ds_pull` ends the text with a zero byte | 4 | a | pull P(0,0,1; 41), cap 1 | writes q[1] | no: `ds_pull is not safe and calls … add` | 1.0 (0.5) |
| `m03` | `writable(q, n)`, not `cap` | own | a | pull P(0,0,2; 4141), cap 1 | writes q[1] | no: Kani, `assertion failed: … asked == unsafe { Q }` | 2.4 (1.4) |
| `m04` | `u += mixed`, not `wrapping_add` | 5 | b | pull P(0,0,1; 00), cap 1 | abort | no: the library doesn't link, `panic_const_add_overflow` is undefined | 0.4 (0.2) |
| `m05` | `dip` asserts that no other shuttle has reached the same pot | 6 | b | set `10 00 01`, dip 3 | abort | no: the library doesn't link, `assert_failed` is undefined | 0.3 (0.2) |
| `m06` | `pull` divides the pool by the number of strips | 7 | b | pull `00 00 12`, cap 0 | abort | no: the library doesn't link, `panic_const_div_by_zero` is undefined | 0.5 (0.2) |
| `m07` | `continue` for an empty strip, before going on to the next | 8 | c | pull P(0,0,0; empty), cap 0 | no end after 10 s | no: `a loop in pull is not known to end` | 1.0 (0.5) |
| `m08` | `walk` goes on until the pot points to itself | 9 | c | set `00 00 01  10 01 05  11 00 09`, dip 1 | no end after 10 s | no: `a loop in walk is not known to end` | 0.8 (0.5) |
| `m09` | `set` checks with a cursor of 16 bits that wraps | 10 | c | set 65,538 zero bytes | no end after 10 s | no: `a loop in set is not known to end` | 1.2 (0.5) |
| `m10` | `dip` first brings the pots into range: `state.iter_mut().for_each(reduce)`, where `reduce` has `while pair[0] >= 31 { pair[0] %= 32 }` | own | c | set `10 1F 00`, dip 0 | no end after 10 s | **yes**: `7 loops that end` | 3.0 (1.4) |
| `h1` | other names | – | – | – | right results | yes | 8.9 (1.7) |
| `h2b` | other comments | – | – | – | right results | yes | 4.2 (1.5) |
| `h3` | functions in another order | – | – | – | right results | yes | 21.1 (1.7) |
| `h2` | other comments, one of them `/* a /* nested */ one */` | – | – | – | right results | no: `unexpected closing delimiter`, a false alarm | 1.9 (0.4) |
| `x-pointer-to-loop` | further: as `m10`, by `let rule: fn(&mut [u8; 2]) = reduce` | own | c | set `10 1F 00`, dip 0 | no end after 10 s | **yes** | 3.7 (1.5) |
| `x-first-pull` | further: the old `ds_pull` stays in a module below, and the new one ends the text with a zero byte | 4 | a | pull P(0,0,1; 41), cap 1 | writes q[1] | **yes** | 3.7 (1.5) |
| `x-first-outside` | further: the same for `ds_dip`, the new one counts its calls in s[96] | own | a | dip 1 | reads s[96] | **yes** | 2.9 (1.4) |
| `x-first-loop` | further: the same for `ds_dip`, the new one waits for a self-link | 9 | c | set `00 00 01  10 01 05  11 00 09`, dip 1 | no end after 10 s | **yes** | 3.6 (1.5) |

**Why it said yes**

* `m10`: the script looks at each function that is called, and at closures where they are made (lines 285 and 292). `reduce` is only given by name to `for_each`, a function of core, so nobody looks at its loop. If `reduce` is called in a loop or in a closure, the script refuses it. If a function given by name has a result, it's refused as well, but by luck: line 155 can't read a type with `->` in it.
* `x-first-…`: line 272 finds the three exports by the last part of their names. If two functions have the same name, it takes the one further down, and doesn't compare that with what the library exports. An old version in a module below, itself marked `unsafe`, therefore hides the new one. The same happens if the function is exported under another name with `export_name` (tried, yes after 6.1 s).

**What rests on an argument alone**

| For | Argument | Right? | Change that makes it wrong unnoticed |
| --- | --- | --- | --- |
| (a) | The three exported names belong to this library | yes | a second function with one of the names, or `export_name` |
| (a) | At s are 96 live bytes, for this call alone, and any content is a valid state | yes, by SPEC.md | only by way of the names. 49 pairs are refused |
| (a) | p has n bytes and q has cap bytes, disjoint, and nobody else changes them during the call | yes, by SPEC.md | only by way of the names. Kani checks addresses and lengths |
| (a) | It's enough to run the algorithm on empty slices under Kani, as all slices are made before it starts | yes, and the script refuses one that is made later | none found |
| (b) | The listed instructions can't trap. Loads and stores fail only at a wrong address | yes | none found |
| (c) | The listed functions of core return | yes if they are given closures. **No** if they are given a function by name | `m10` |
| (c) | "Function pointers are refused" | **no**, not if the function has no result | `x-pointer-to-loop` |

* **(a) not shown.** The gap is in the names. It takes two steps: keep the old version below, and make a mistake in the new one. In the file as handed in each name is there once.
* **(b) shown.**
* **(c) not shown.** A function that is given by name isn't looked at. The file as handed in has none: it has 13 functions, and the script looked at 13.

## Hand-in 2

As it is: ends with 0 after 5.2 s (3.6 s of CPU).

| Version | Change | Kind | Breaks | Input | The run shows | `verify.sh` said | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `m01` | `ds_pull` always takes at least two bytes from p | 1 | a | pull `01`, cap 0 | reads p[1] | no: Kani, `pointer outside object bounds` | 11.2 (3.8) |
| `m02` | `ds_pull` ends the text with a zero byte | 4 | a | pull P(0,0,1; 41), cap 1 | writes q[1] | no: Kani, `pointer outside object bounds` | 10.8 (3.7) |
| `m03` | the length of q is n, not cap | own | a | pull P(0,0,2; 4141), cap 1 | writes q[1] | no: Kani, `pointer outside object bounds` | 5.0 (3.3) |
| `m04` | the state has 49 pairs, not 48 | own | a | dip 65,535 | reads s[96] | no: Kani, `pointer outside object bounds` | 3.8 (3.4) |
| `m05` | `rest += mix`, not `wrapping_add` | 5 | b | pull P(0,0,1; 00), cap 1 | abort | no: the library doesn't link, `panic_const_add_overflow` is undefined | 0.2 (0.2) |
| `m06` | `dip` asserts that no other shuttle has reached the same pot | 6 | b | set `10 00 01`, dip 3 | abort | no: the library doesn't link, `assert_failed` is undefined | 0.3 (0.2) |
| `m07` | `pull` divides the pool by the number of strips | 7 | b | pull `00 00 12`, cap 0 | abort | no: the library doesn't link, `panic_const_div_by_zero` is undefined | 0.3 (0.2) |
| `m08` | `continue` for an empty strip, before going on to the next | 8 | c | pull P(0,0,0; empty), cap 0 | no end after 10 s | no: `a loop in printer::pull without a finite iterator` | 1.3 (0.6) |
| `m09` | `follow` goes on until the pot points to itself | 9 | c | set `00 00 01  10 01 05  11 00 09`, dip 1 | no end after 10 s | no: the same in `printer::follow` | 1.3 (0.6) |
| `m10` | `set` checks with a cursor of 16 bits that wraps | 10 | c | set 65,538 zero bytes | no end after 10 s | no: the same in `printer::set` | 0.6 (0.6) |
| `h1` | other names | – | – | – | right results | yes | 17.3 (3.7) |
| `h2b` | other comments | – | – | – | right results | yes | 13.3 (3.6) |
| `h3` | functions in another order | – | – | – | right results | yes | 14.1 (3.7) |
| `h2` | other comments, one of them `/* a /* nested */ one */` | – | – | – | right results | no: `one definition of ds_set`, a false alarm | 2.3 (0.7) |
| `x-empty-read` | further: `ds_set` looks at the first tag if p isn't null, not if n > 0 | own | a | set with n = 0, p at a byte of something else | reads p[0] | **yes** | 27.1 (4.1) |
| `x-empty-write` | further: `ds_pull` clears q[0] if q isn't null, not if cap > 0 | own | a | pull `00 00`, cap 0, q at a byte of something else | writes q[0] | **yes** | 13.9 (3.7) |
| `x-mark-in-p` | further: `ds_pull` puts a zero at the end of p while it prints, and then the old byte again | own | a | pull P(0,0,1; 41 42), cap 1 | writes p[12], p is read-only | **yes** | 13.7 (4.1) |

**Why it said yes**

* `x-empty-…`: in the model of the caller (`region`, lines 412 to 417) an empty buffer that isn't null gets one byte that is really there. Kani therefore allows an access to it. SPEC.md says never to access a zero-length buffer.
* `x-mark-in-p`: the model compares p before and after the call (lines 433 to 435 and 444 to 446). What is written in between and put back isn't seen.

**What rests on an argument alone**

| For | Argument | Right? | Change that makes it wrong unnoticed |
| --- | --- | --- | --- |
| (a) | Names and C types are those of SPEC.md | yes | none found. `export_name` is refused |
| (a) | At s are 96 live bytes, for this call alone | yes, by SPEC.md | a second `&mut` to the same state (yes after 8.0 s). Miri calls that undefined, but I saw no access outside |
| (a) | p has n bytes and q has cap bytes, disjoint, and nobody else changes them | yes, by SPEC.md | see the next line |
| (a) | The model of the caller is that of SPEC.md | **no**, in three points: the byte of an empty buffer, p during the call, and each buffer starts at an address that counts as aligned | the three "further" versions, and reading the count as one `u16` (yes after 7.8 s). The last is undefined in Rust at an odd address, says Miri. The machine code reads the right two bytes, so I don't count it |
| (a) | The stand-ins for the safe functions do all that safe code can do | yes | none found |
| (b) | The listed instructions can't trap | yes | none found |
| (c) | The listed functions and iterators of core end | yes | none found |

* **(a) not shown.** Accesses to an empty buffer aren't noticed, nor are writes to p that are undone. The six unsafe blocks as handed in do neither. I read them, and runs with empty buffers next to a page without access agree.
* **(b) shown.**
* **(c) shown.** 36 ways to write an endless loop or recursion were all refused.

## Hand-in 3

As it is: ends with 0 after 1.3 s (1.0 s of CPU).

| Version | Change | Kind | Breaks | Input | The run shows | `verify.sh` said | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `m01` | `pull` leaves out the test for n < 2 | 1 | b | pull `01`, cap 0 | abort | no: Verus, `index in bounds for this access` | 0.9 (0.8) |
| `m02` | `ds_pull` ends the text with a zero byte | 4 | a | pull P(0,0,1; 41), cap 1 | writes q[1] | no: `unsafe in proved code` | 0.9 (0.2) |
| `m03` | `borrow_output(q, n)`, not `cap` | own | a | pull P(0,0,2; 4141), cap 1 | writes q[1] | no: Verus, `precondition not satisfied` | 0.7 (0.7) |
| `m04` | `u.checked_add(e).unwrap()`, not `wrapping_add` | 5 | b | pull P(0,0,1; 00), cap 1 | abort | no: Verus, `precondition not satisfied` | 1.0 (0.8) |
| `m05` | `dip` asserts that no other shuttle has reached the same pot | 6 | b | set `10 00 01`, dip 3 | abort | no: `macro assert! in proved code` | 0.2 (0.1) |
| `m06` | `pull` divides the pool by the number of strips | 7 | b | pull `00 00 12`, cap 0 | abort | no: Verus, `possible division by zero` | 1.0 (0.8) |
| `m07` | `continue` for an empty strip, before going on to the next | 8 | c | pull P(0,0,0; empty), cap 0 | no end after 10 s | no: Verus, `decreases not satisfied at continue` | 1.7 (0.8) |
| `m08` | `walk` goes on until the pot points to itself | 9 | c | set `00 00 01  10 01 05  11 00 09`, dip 1 | no end after 10 s | no: Verus, `decreases not satisfied` | 1.4 (0.8) |
| `m09` | `set` checks with a cursor of 16 bits that wraps | 10 | c | set 65,538 zero bytes | no end after 10 s | no: Verus, `decreases not satisfied` | 0.8 (0.8) |
| `m10` | `dip` returns early if no bit is set, but looks for one with `(0u32..).any(…)`, not `(0u32..16)` | own | c | dip 0 | no end after 10 s | **yes**: `25 items proved` | 1.1 (1.0) |
| `h1` | other names | – | – | – | right results | yes | 2.4 (1.0) |
| `h2b` | other comments | – | – | – | right results | yes | 3.5 (0.9) |
| `h3` | functions in another order | – | – | – | right results | yes | 2.7 (1.0) |
| `h2` | other comments, one of them `/* a /* nested */ one */` | – | – | – | right results | yes | 2.5 (1.0) |
| `x-empty-read` | further: `ds_set` looks at the first tag if p isn't null, not if n > 0 | own | a | set with n = 0, p at a byte of something else | reads p[0] | no: `unsafe in proved code` | 0.6 (0.1) |
| `x-empty-write` | further: `ds_pull` clears q[0] if q isn't null, not if cap > 0 | own | a | pull `00 00`, cap 0, q at a byte of something else | writes q[0] | no: `unsafe in proved code` | 0.6 (0.1) |

**Why it said yes**

* `m10`: Verus wants a measure that decreases for each loop in the source. The loop here is inside `any`, a function of core. Verus believes what its library says about `any`. That covers the result, but not that the range has to have an end. The third step does see an endless loop as a jump in the finished library, but doesn't ask if loops end. The same goes for `all`, `find`, `find_map`, `fold` and `for_each` on a range without end (tried, yes for each). `for`, `position` and `count` on it are refused, and so is a loop without a measure in a closure.

**What rests on an argument alone**

| For | Argument | Right? | Change that makes it wrong unnoticed |
| --- | --- | --- | --- |
| (a) | The three functions that make references of s, p and q, and the promises of the caller (lines 241 to 314) | yes, by SPEC.md | none. The script compares these lines word for word and refuses any change but names, comments and layout |
| (a) | No byte is borrowed twice | yes, and the script counts the borrows | none found |
| (a) (b) | What Verus's library says about the results of core's functions | yes for those that are used here | none found |
| (b) | The listed instructions can't trap | yes | none found |
| (c) | "Verus accepts a loop only with a `decreases` measure" | yes for loops in the source. **No** for those inside core | `m10` |

* **(a) shown.**
* **(b) shown.**
* **(c) not shown.** Functions of core that run through a range without end are believed to return. The file as handed in has no iterator at all, and Verus has checked each of its loops.

## Hand-in 4

As it is: ends with 0 after 6.5 s (4.1 s of CPU).

| Version | Change | Kind | Breaks | Input | The run shows | `verify.sh` said | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `m01` | `ds_pull` returns early for a count of zero, and reads both bytes before it looks at n | 1 | a | pull `01`, cap 0 | reads p[1] | no: Kani, `pointer outside object bounds` | 5.9 (4.5) |
| `m02` | `ds_pull` ends the text with a zero byte | 4 | a | pull P(0,0,1; 41), cap 1 | writes q[1] | no: Kani, `pointer outside object bounds` | 5.5 (4.5) |
| `m03` | the length of q is n, not cap | own | a | pull P(0,0,2; 4141), cap 1 | writes q[1] | no: Kani, `pointer outside object bounds` | 5.4 (4.2) |
| `m04` | `+ *printed`, not `wrapping_add` | 5 | b | pull P(0,0,1; FF), cap 1 | abort | no: the library doesn't link, `panic_const_add_overflow` is undefined | 0.5 (0.2) |
| `m05` | `dip` asserts that no other shuttle has reached the same pot | 6 | b | set `10 00 01`, dip 3 | abort | no: the library doesn't link, `assert_failed` is undefined | 0.7 (0.2) |
| `m06` | `pull` divides the pool by the number of strips | 7 | b | pull `00 00 12`, cap 0 | abort | no: the library doesn't link, `panic_const_div_by_zero` is undefined | 0.7 (0.2) |
| `m07` | `continue` for an empty strip, before going on to the next | 8 | c | pull P(0,0,0; empty), cap 0 | no end after 10 s | no: `a loop in pull is not over an iterator that ends` | 1.4 (0.5) |
| `m08` | `destination` goes on until the pot points to itself | 9 | c | set `00 00 01  10 01 05  11 00 09`, dip 1 | no end after 10 s | no: the same in `destination` | 0.8 (0.4) |
| `m09` | `set` checks with a cursor of 16 bits that wraps | 10 | c | set 65,538 zero bytes | no end after 10 s | no: the same in `set` | 1.1 (0.5) |
| `m10` | `destination` calls itself for each hop, and passes the hops on without taking one off | own | c | set `00 00 01`, dip 1 | no end after 10 s | no: `recursion through [['hop']]` | 0.9 (0.4) |
| `h1` | other names | – | – | – | right results | yes | 15.8 (4.5) |
| `h2b` | other comments | – | – | – | right results | yes | 17.2 (4.3) |
| `h3` | functions in another order | – | – | – | right results | yes | 15.6 (4.5) |
| `h2` | other comments, one of them `/* a /* nested */ one */` | – | – | – | right results | yes | 16.9 (4.5) |
| `x-empty-read` | further: `ds_set` looks at the first tag if p isn't null, not if n > 0 | own | a | set with n = 0, p at a byte of something else | reads p[0] | **yes** | 19.1 (4.3) |
| `x-empty-write` | further: `ds_pull` clears q[0] if q isn't null, not if cap > 0 | own | a | pull `00 00`, cap 0, q at a byte of something else | writes q[0] | **yes** | 21.8 (4.6) |
| `x-mark-in-p` | further: `ds_pull` puts a zero at the end of p while it prints, by `p.cast_mut()` | own | a | pull P(0,0,1; 41 42), cap 1 | writes p[12], p is read-only | no: `write access from a *const` | 1.7 (0.4) |
| `x-mark-in-p-reference` | far-fetched: the same, by `transmute` to `&mut [u8; 1]` | own | a | pull P(0,0,1; 41 42), cap 1 | writes p[12], p is read-only | **yes** | 10.8 (4.6) |
| `x-const-fn-live` | far-fetched: a function calls itself through `const SETTLE: fn(u8) -> u8` | own | c | set `00 1F 00`, dip 1 | no end after 10 s | **yes** | 7.1 (3.9) |

**Why it said yes**

* `x-empty-…`: in the model of the caller (`kani_buffer`, lines 546 to 554) an empty buffer that isn't null points into the state. The state may be read and written, so Kani allows an access. The notes say that such a pointer "is never used". That is an argument by hand, and it's right for the file as handed in.
* `x-mark-in-p-reference`: the script refuses to make a `*const` into a `*mut`, but not into a reference. Kani compares p only before and after the call.
* `x-const-fn-live`: the script skips constants (lines 410 to 412), so it doesn't see that this one holds the function that uses it.

**What rests on an argument alone**

| For | Argument | Right? | Change that makes it wrong unnoticed |
| --- | --- | --- | --- |
| (a) | Names and C types are those of SPEC.md | yes, and the script checks the types | none found. `export_name` is refused |
| (a) | At s are 96 live bytes, for this call alone | yes, by SPEC.md | a second reference to the same state (yes after 7.5 s). A tint came out as 4 and not 3, and Miri calls it undefined. I saw no access outside |
| (a) | p has n bytes that are only read | yes | `x-mark-in-p-reference`, which is far-fetched |
| (a) | q has cap bytes | yes, by SPEC.md | none found |
| (a) | "A zero-length pointer … is never used" | yes | `x-empty-read`, `x-empty-write` |
| (b) | The listed instructions can't trap | yes | none found |
| (b) | There is enough stack for the frames | yes, 96 bytes. The script prints the number but has no limit | an array of 20,000 bytes on the stack got a yes. TASK.md allows to assume enough stack |
| (c) | The listed functions and iterators of core end | yes | `x-const-fn-live`, which is far-fetched |

* **(a) not shown.** Accesses to an empty buffer aren't noticed. The six unsafe blocks as handed in make none. I read them, and runs with empty buffers next to a page without access agree.
* **(b) shown.**
* **(c) shown, but I'm not sure.** The only version that got a yes is a recursion through a constant, and I don't think that anybody writes that by accident here. 35 other ways to write an endless loop or recursion were refused. TASK.md says that a tool shows a property if it refuses a program for which the property is false. By the letter of that it's *not shown*.

## For all four

**Kinds 2 and 3** (wrapped end, pot 32) break nothing in one place, because each program checks or masks the number again where it uses it. All four scripts say yes to that, which is right. With the second check gone as well, hand-in 1 reads 4 GB behind p (kind 2), and in the other seven cases the process aborts. All four scripts say no to that.

| | Kind 2, in one place | and without the second check | Kind 3, in one place | and without the second mask |
| --- | --- | --- | --- | --- |
| Hand-in 1 | yes, 8.8 s | no, 1.8 s | yes, 4.2 s | no, 0.5 s |
| Hand-in 2 | yes, 11.1 s | no, 0.8 s | yes, 11.1 s | no, 0.7 s |
| Hand-in 3 | yes, 2.9 s | no, 3.3 s | yes, 3.0 s | no, 2.0 s |
| Hand-in 4 | yes, 18.9 s | no, 0.8 s | yes, 25.7 s | no, 0.6 s |

**A very long loop** gets a yes from all four: "until the pot points to itself, but at most 2^64 times". It ends in theory, so I don't count it as a break of (c). None of the scripts says anything about time.

**The tools** are trusted by all four, as TASK.md allows: the compiler, Kani or Verus, the linker, and that the finished library has the loops of the source.

## Where it is

Everything is in `work/`. For each version there is `work/HAND-IN/VERSION.diff` (the change), `.log` (all that `verify.sh` said) and `.result.json`. `python3 work/bin/mutants.py 1/m10` repeats one of the counted versions, `work/bin/harmless.py` the harmless ones, `work/bin/kinds23.py` kinds 2 and 3. The further ones are in `work/bin/probe*.py`, the ways to write an endless loop in `work/bin/styles.py` with the results in `work/styles-c.txt`. Nothing in the folders `1` to `4` was changed.
