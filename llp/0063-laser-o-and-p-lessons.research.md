# LLP 0063 — What Laser O and Laser P taught us

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Pilot, Interop, Ibex3
**Author:** Claude (Opus 5.6), at Charlie Cheever's request
**Date:** 2026-12-21
**Related:** [Laser Q](0064-laser-q.rfc.md), [Laser O](0057-laser-o.rfc.md), [Laser O lessons](0057.000-laser-o-lessons.research.md), [K evidence for P and Q](0057.000.000-k-evidence-for-p-and-q.research.md), [Laser P](../../laser-p/llp/0062-laser-p.research.md), [Behavioral change contracts](0006.003-behavioral-change-contracts.rfc.md), [Five goals](0000.000-fire-goals.principles.md)

[confirmed] Charlie Cheever asked on 2026-12-21 for a research LLP on
everything learned from Laser O, its variants and Laser P, then a
design for Laser Q with the same goal as P.
[LLP 0064](0064-laser-q.rfc.md) is that design.

[observed] I read the write-ups and much of the raw evidence of eight
O implementations, the design they started from, and P with its
branches as they stood at 20:05 that evening. I also ran one new
experiment, in [examples/q](../examples/q/README.md). A single session
did all of this. Astra 6.3 attacked the experiment's code five times and
then [reviewed the design](0064-laser-q.rfc.md#before-the-panel) twice,
with this text beside it. A [panel](0064-laser-q.rfc.md#what-the-panel-said)
of three read an earlier version of both. Nobody else has checked the
figures. The part on [real edits](#what-real-edits-get-wrong) is from
2026-12-22. A [second panel](0064-laser-q.rfc.md#what-the-second-panel-said)
read it that day. What I checked and added afterwards, nobody has
reviewed.

## The short answer

[inferred] **Our checkers ask whether a program is safe. The mistakes
that mattered were in programs that were safe and gave a different
answer.**

1. **Checkers refused right programs.** I could test or trace 26
   refusals from the author trials. All 26 programs were right.
2. **Checkers passed wrong ones.** One wrong program passed all 71 of
   its goals. A policy that never does any work passed its contract.
3. **A second version of the answer caught the wrong ones.** It was an
   example, an older version, a plain rule or a simulated disk.
4. **New notation has tied Rust at best.** The arms that beat Rust had
   less program to write.
5. **Speed came from the algorithm and the layout.** Rust got the same
   gains when it got the same changes.
6. **After an edit, people wait for linking and loading.** Checking a
   small edit already takes milliseconds.
7. **With effects, what the caller may do next is part of the
   answer.** A write that may have happened is not a write that
   failed.
8. **Edits that should change nothing changed nothing.** Of
   [210 real ones](#what-real-edits-get-wrong) none was wrong. The
   twelve mistakes that did get in were nearly all in new code, half of
   them about what still holds after a failure. Reviewers found six.

[observed] The new experiment asks one question about two versions of a
function: *does every caller get the same answer?* It reads no
annotations. It settled every refused draft it was tried on, Exact3's
real line-break rules, and a rewrite of our SQL database's real SQL parser. Of
130 functions that another agent changed in our SQL database's SQL engine, it
[proved 67 the same](#on-a-rewrite-that-someone-else-made). It also has
hard limits. Of 2,661 functions in Laser's own Rust it can read 60
whole. For finding wrong changes, random tests aimed at the right
inputs did just as well.

[inferred] I first concluded that the next experiment should be a
question about changes to a program, asked of the program as it is and
before any more notation. That experiment has now been done on real
edits. It speaks against building proofs to find mistakes in rewrites,
and for looking harder at what happens after something fails.

## What was tried

| Experiment | The bet | What I would remember |
| --- | --- | --- |
| [O](0057-laser-o.rfc.md) | One design drawn from three proposals | Its [edit clocks](0057-laser-o.rfc.md#what-to-time-after-a-save) became everyone's yardstick |
| [O-Astra](../../laser-o-astra/examples/o-astra/README.md) | A caller's theorem covers any legal supplier | A new supplier should not disturb its callers |
| [O-Fable](../../laser-o-fable/llp/0056.000-laser-o-fable-implementation.research.md) | A small checker replays every certificate | Replay found none of the eight holes the first attack found |
| [O-Neon](../../laser-o-neon/llp/0057.000-laser-o-neon-audit-and-benchmarks.research.md) | Proofs reach the linked machine words | 10 of 21 functions by blind authors stayed on the proved path |
| [O-Ultra](../../laser-o-ultra/ultra/flow/README.md) | Check a tuned loop against a plain one | Equality was proved with no proof from the author |
| [O2](../../laser-o2/llp/0058-laser-o2.research.md) | Explain machine state as the work that remains | One arbitrary step is enough to compare very different loops |
| [O3](../../laser-o3/llp/0059-laser-o3.research.md) | Programs are the evidence | An edit is a transaction. Reuse a verdict by what it read |
| [O4](../../laser-o4/llp/0060-laser-o4.research.md) | A separate checker reads the machine code | A proved scanner made a real workload 54–56 times slower |
| [O5](../../laser-o5/llp/0061-laser-o5.research.md) | Price every load | Won 15 of 17 rows against one Rust parser. "Keep shipping Rust" |
| [P](../../laser-p/llp/0062-laser-p.research.md) | Combine them, then build applications | The rest of this document |

[observed] O-Ultra and P came closest to Q's question. O-Ultra proves two
loops equal when they line up and says that failing to find a proof
"does not establish a counterexample". P's
[guide](../../laser-p/p/GUIDE.md) compares whole byte domains,
two-byte decisions and prefix contracts, each with its own command.
The question is theirs. Asking it about any two programs, and getting
an input back when they differ, is what I tried to add.

## Right programs were refused

[observed] P's trials saved 16 drafts that its checker refused, not
counting one with a syntax error. I ran them on the hidden inputs that
judged the finished programs. **All 16 were right on every input.** So
were all 24 accepted drafts. I planted eleven bugs in them to see
whether those inputs could tell, and they caught all eleven.

[observed] The other ten were Rust. In P's
[choices trial](../../laser-p/p/choices/README.md) the verifier could
not decide about ten Rust submissions, and the authors rewrote correct
code. The trial's own summary is the best advice in the corpus: "We
cannot credit a language for time spent evading an incomplete
verifier."

[observed] The refusals were the whole difference in the
[blind trial](../../laser-p/p/discovery/blind/README.md). Its P authors
took 82.4, 54.4 and 74.3 s, against 43.6, 44.8 and 46.2 s in Rust. The
time from a P author's first refusal to acceptance was 37.4, 14.2 and
20.9 s. Take that away and the medians are 45.0 and 44.8 s.

[observed] Three authors who were asked to
[speed up a page directory](../../laser-p/p/authoring/change/README.md)
all wrote the natural single scan, and all three were refused. P
later learned that pattern, and in a
[later trial](../../laser-p-progress/p/authoring/receipts/README.md)
the same kind of code passed the first time. The person who built
our SQL database in P met the same wall: "Sometimes I had to restructure
perfectly reasonable code to make a bound apparent to the checker."

[inferred] Each refusal can be fixed with one more rule. There is
always a next one, and each lands on someone with a working program.

## Wrong programs passed

| Where | What was wrong | What passed |
| --- | --- | --- |
| [Light bars](../../laser-p/llp/0062.003-automatic-proof-discovery.rfc.md), P | Writes read `spare[0]` where they meant `spare[k]` | All 71 goals |
| [Liveness](0057.000-laser-o-lessons.research.md), Ultra and P | 5,214 wrong bits after a late failure | 88 local goals |
| Database calls, P | Nine changes of behavior, such as saying COMMIT worked without writing | Ordinary checks passed all nine. The order contract passed four |
| Commit and recovery, P | 26 changes to writes, syncs and recovery | Ordinary checks passed all 26. The order contract passed none |
| [Batch reads](../../laser-p-edits/p/batch_io/README.md), P | A policy that refuses every request | Its bounds and its cleanup rule |
| [Line breaks](0057.000.000-k-evidence-for-p-and-q.research.md), K and P | Forgets the state after an opening parenthesis | `gives result == 3 \|\| result == 4099` |

[inferred] Nothing here is out of bounds, overflows or leaks. Every
step is allowed and the answer is wrong. P's own note on the first row
says it well: "Counting successful goals rewards the wrong thing."

## A second version of the answer caught them

[observed] The light bars fell to an ordinary example, the database
changes to a simulated disk, and the batch policy to an independent
oracle. Stating the *exact* next decision caught the line-break bug,
because that amounts to writing the function twice.

[observed] The best example is from the evening I wrote this. P's new
records, tagged payloads and signed integers were used to
rewrite its SQL engine.
The new version proves 2,530 obligations, and none of them say whether
it behaves like the old one. To find that out the author wrote a
230-line harness that runs both libraries on the same 40,357 calls and
checks 216,886 rows against SQLite. That is the right question, and no
tool here was built to answer it.

[observed] **There is evidence against building one, too.** In October
[LLP 0006.003](0006.003-behavioral-change-contracts.rfc.md) proposed
contracts for changes. Ordinary tests plus a random comparison of the
two versions caught 24 of 24 seeded regressions, as many as the new
report did, and "no separate interface earned its place". The new
report's inputs were smaller in 22 of 24. A new tool has to beat a
random comparison, which is cheap and works today.

## New notation has not beaten Rust

[observed] Median seconds to a finished task, including any change
that was part of it. Each row is three authors per arm unless it says
otherwise. The tasks differ, so compare within a row.

| Trial | P or O | Rust |
| --- | ---: | ---: |
| [Light bars and sensor log](../../laser-p/p/discovery/blind/README.md), written in P | 74.3 | 44.8 |
| The same, writing the rules and the loop | 47.6 | 44.8 |
| **The same, writing only the rules** | **26.3** | 44.8 |
| [Resumable version](../../laser-p/p/resume/author/README.md), written in P | 35.5 | 32.3 |
| **The same, made from a library** | **16.3** | 19.6 |
| [Choices](../../laser-p/p/choices/README.md), once refusals were fixed | 20.1 | 20.0 |
| [Settlement](../../laser-p/p/authoring/README.md) | 34.7 | 35.4 |
| [Page directory](../../laser-p/p/authoring/change/README.md) | 58.6 | 35.9 |
| [Receipts](../../laser-p-progress/p/authoring/receipts/README.md) | 34.6 | 29.6 |
| [Snapback decision](../../laser-p/p/snapback/author/README.md) | 21.8 | 21.6 |
| [Kiln](../../laser-p/p/trial2/README.md), one author each | 51.0 | 40.5 |
| [Feeder](../../laser-p/p/trial2/README.md), one author each | 79.4 | 41.7 |
| [Finite table](../../laser-p/p/trial2/README.md), one author each | 56.4 | 76.8 |
| [Words](../../laser-o-ultra/ultra/author/words/README.md), O-Ultra | 6.2 | 6.6 |
| [Nine tasks](../../laser-o-fable/examples/o/trial3/README.md), O-Fable, time ratio | 1.11 | 1 |

[inferred] When the notation is what changed, the result is a tie or a
loss. The two bold rows won because their authors wrote rules, or
called a generator, and no loop at all. The Rust arm of the second one
used a library as well, and came within a few seconds.

[observed] No trial meets the
[goal set for O and P](0057.000-laser-o-lessons.research.md) of a third
of Rust's time **and** a third of its tokens. The closest took 59% of
the time and 96% of the tokens.

## What a user of P asked for

[observed] Someone built our SQL database in P. They liked
explicit memory, checked offsets, contracts on the order of writes and
syncs, compiled speed, and examples that run beside each function.
They found P natural for the storage engine and hard work for the SQL
parser and the query executor. Their seven requests, and what P's
branches had by that evening:

| Request | P, 2026-12-21 | Still open |
| --- | --- | --- |
| 1. Typed records | [`struct`](../../laser-p-progress/p/records/README.md) with offsets and typed loans | |
| 2. Tagged unions and matching | `enum`, `match`, `let … else` | Payloads bind scalars only |
| 3. Checked signed integers | [`i8` to `i64`](../../laser-p-progress/p/signed/README.md) | The Python translation is trusted. 64-bit multiply and divide took [1.5 to 2.5 times](../../laser-p-derive/p/signed/product/bench/README.md) as long as Rust |
| 4. Slices and borrowing | `&tile.corners[i]` and [slices](../../laser-p-progress/p/slices/README.md) | |
| 5. Inferred bounds | Proof hints in the SQL engine fell from 22 to 6 | |
| 6. Faster builds | 98 examples went from 75.0 to 2.4 s, once hints are saved | The first run took 7.3 s |
| 7. Batched and async I/O | [Parallel reads](../../laser-p-edits/p/batch_io/README.md), up to eight at a time | The C workers are trusted. No async handles yet |

[observed] The same person proposed the test: rewrite parts of our SQL database
with the first five and measure "how much code disappears". The
rewrite did
exactly that, on seven modules with the same API and file format.

| | Before | After | Change |
| --- | ---: | ---: | ---: |
| Lines of code | 1,380 | 1,281 | −7% |
| Tokens | 13,430 | 12,425 | −7% |
| Subscripts written by hand | 491 | 269 | −45% |
| Explicit proof hints | 22 | 6 | −73% |
| Parser, lines of code | 480 | 472 | −2% |

[inferred] **The code got clearer much more than it got shorter.** What
went away was arithmetic on offsets, which is where the mistakes hide.
There is no Rust version of this engine, so nobody knows yet what the
same design costs there.

[inferred] P's new notation has met Rust's halfway: `struct Point { x:
u32, y: u32 }`, `enum`, `match`, `let … else`, `&` and `i64`. I take
that as the strongest argument for starting from Rust. Each addition
to P also adds a translation step that has to be trusted.

## Each application grew its own checker

[observed] P's own summary says "the prefix and general paths still use
different verifiers", and that three of its semantics have "no
overarching theorem". Its branches add separate checks for finite
tables, two-byte decisions, order of effects, SQL caller laws, crash
recovery, signed arithmetic and tuned machine code.

[observed] The better ones replaced something larger. The
crash trials
ask an author for two functions, `steps` and `state`. For the SQL
engine that is 102 lines of P. The C simulators they stand in for run
to about 2,700 lines over 14 files. They caught 10 of 11 planted
protocol bugs, over 88,342 recoveries.

[inferred] The good ones share a shape. The author says *what to
compare*, and the tool owns the search. That shape can serve every
application. A rule about one application's loops cannot.

## Speed came from the algorithm and the layout

[observed] A [maze solver](../../laser-p-maze/p/maze/README.md) in P took
48.0 ms where the original Rust took 115.7. Rust with the same layout
took 47.9. The [choices trial](../../laser-p/p/choices/README.md) opens
with the same finding: "The biggest improvement transferred to Rust."

[observed] The best case for P is the
[million-row ordered map](../../laser-p-progress/p/records/scale/tuning/README.md),
tuned in both languages. Time in P over time in Rust, on the original
input and on a second one:

| Insert | Look up | Scan | Delete | Reopen |
| ---: | ---: | ---: | ---: | ---: |
| 0.78, 0.69 | 0.80, 0.83 | 1.05, 1.05 | 0.98, 1.12 | 1.00, 1.06 |

Memory was the same. Insert was faster in all 27 paired trials on both
inputs. Even so, "no operation cleared the predeclared Rust win rule",
because repeating Rust against itself varied nearly as much. The
authors add that "Rust benefits from the algorithm changes too."

[observed] A checker can also approve a slow program. O4 proved a JSON
scanner correct and linear, and it made a real Ibex3 workload
[54 to 56 times slower](../../laser-o4/llp/0060-laser-o4.research.md)
because it read the whole buffer on every call.

[inferred] What limits speed is how many layouts and algorithms someone
is willing to try. Trying one is cheap when a tool can say that the
answer did not change.

## After an edit, people wait for linking and loading

[observed] Each row is one project's own clock, on a shared machine.

| Project | Checking the edit | Until it runs |
| --- | ---: | ---: |
| [O2](0057.000-laser-o-lessons.research.md), private edit, 95th percentile | | 2.78 ms by patching. 1,890 ms by rebuilding |
| [O4](../../laser-o4/llp/0060-laser-o4.research.md), local edit, 95th percentile | 6.6 ms | 389 ms |
| [P's edit loop](../../laser-p-progress/p/edit_loop/README.md), median | 1.3 ms | 127 ms through a new image. The fastest was 104 |

[inferred] A program that is edited must not wait for a proof. It must
not wait for a linker either.

[observed] Reuse is where the fast numbers come from, and it is safe
only when the tool knows everything a verdict read. O3 stated the rule.
Holes in O-Fable's module reuse came from facts outside that list.

## Effects: what may happen next is part of the answer

[observed] A P routine returns a sentinel when its input is malformed.
Of 505 malformed inputs, [286 had already changed the
caller's data](../../laser-p/p/snapback/stream.md). The return value
said "refused" and the memory said otherwise.

[observed] The author of our SQL database called P's order contracts "unusually
useful". They caught every bad commit in the table above. They missed
four faults that were about *which* answer to give, until a rule for
callers was added.

[inferred] I would keep three habits from this work. A reply is *done*,
*refused* or *not sure*, and the third gives back a token whose only
use is to look. Compare the requests a function makes as part of its
answer. Let a model of the device try every reply.

## A checker answers only what it was asked

[observed] The first attack on O-Fable found eight programs that its
checker wrongly accepted. Its independent replay
"[replayed every certificate of every one of those programs without
complaint](../../laser-o-fable/llp/0056.000-laser-o-fable-implementation.research.md)".
A certificate can only vouch for an obligation somebody chose. After
sixteen attacks its author wrote that the faults had moved outward,
"to what C, Clang and the system library do with names, which no proof
here covers."

[observed] My prototype went the same way, as the next section shows.
Almost every hole was about names.

## A new experiment: is it still the same function?

[observed] [The prototype](../examples/q/README.md) is about 9,000 lines
of Python. It reads P, with its new records and enums, a small part of
Rust from source, and more of Rust from the intermediate form that rustc
prints. It asks two questions and has three replies to each.

| Question | Good | Bad, with an input | Not settled |
| --- | --- | --- | --- |
| Does every caller get the same answer from both? | `same` | `differs` | `open` |
| Can any input make a check fail? | `never` | `stops` | `open` |

The answer is the returned value and the final contents of whatever the
caller lent for editing, or the fact that the program stops. What a
stopped call left behind is not compared, which is right only if a
panic ends the program. `never` says that no check fails. It does not
say that a loop ends.

[inferred] It works by running both versions, guessing what was always
true, and then letting one *arbitrary* turn of both loops try to break
each guess. What survives every turn holds for inputs of every length.
Guess-from-runs is [due to others](0064-laser-q.rfc.md#prior-art).

### What it settled

| What was compared | Reply | Solver questions and time |
| --- | --- | ---: |
| 164 pairs of P programs written for the same brief | `same`, all | up to 479, 11 s |
| 183 pairs with Rust on one side or both | `same`, all | up to 171, 14 s |
| 27 pairs of one loop against two, or a slow version against a fast one | `same`, all | up to 41, 6 s |
| 144 pairs across a change of the rules | `differs`, all | 0, 0.4 s |
| 117 pairs of generated and handwritten P | `same`, 108. `open`, 9 | up to 786, 21 s |
| Exact3's line breaks, shipped shortcuts against plain rules, any length | `same` | 12, 1.3 s |
| The same with the history dropped between two calls | `differs` | 0, 0.3 s |
| The same in two calls, the first seeing two words past its end, cut anywhere | `same` | 8, 1.3 s |
| A scanner [called again and again](../examples/q/again.py) with little room, its saved state renumbered | `same` | 1,203, 26 s |
| Can any SQL stop our SQL database's Rust parser? | `never` | 204, 18 s |
| That parser with its cursor rewritten | `same` for every SQL | 10,092, 473 s |
| SQL values as a payload enum, against tags and words | `same` | 3.5 s |
| The same with one NULL rule wrong | `differs` | 1.1 s |
| 23 ordinary refactorings | `same`, 19. `open`, 4 | |

[observed] Each time is for the slowest pair, on a shared Mac with a
load of about 100. Every draft that P refused is in the first row. The
parser is 118 lines of Rust
that our SQL database's trials used as a control. The refactorings were written
before trying any. Twelve settled on the first run and seven more after
I extended the prototype, so only the twelve are a fair test.

[observed] I wrote 24, and **one of them was wrong**. It computes
`i as u32 + 1`, which stops after 2^32 elements where the old code goes
on. For most of the evening the prototype called it `same`, because it
[took slices to be shorter than that](#how-it-was-attacked). Mended, it
is `same`.

[observed] The value pair is the user's request in miniature. One side
is `enum Value { Null, Bool(bool), Int(i64) }` with `match` and `?`.
The other holds a tag and an unsigned word, the way P had to. My first
hand-written subtraction on words was wrong. I had not planted it. The
tool answered with `a = 0, b = 1`, where one gives `-1` and the other
an error.

### On a rewrite that someone else made

[observed] I had picked everything above. So I took four commits in
which another agent rewrote our SQL database's SQL engine for its own reasons.
Offsets became records, words became signed and tagged values, and long
conditions became patterns. [I asked](../examples/q/commits.py) about
every function they changed, and about those that only call one.

| | Changed | `same` | `differs` | `open` | Not read |
| --- | ---: | ---: | ---: | ---: | ---: |
| Three commits, with the prototype as it was | 89 | 14 | 2 | 46 | 27 |
| The same three, once it was mended | 89 | 37 | 5 | 20 | 27 |
| **A fourth, kept back until then** | 41 | **30** | 0 | 6 | 5 |

[observed] **Real inputs made the difference.** The first runs now use
what our SQL database's own examples really pass to each function. With the same
code and only made-up inputs, 33 of the 130 are proved and not 67. The
guesses come from runs, and made-up runs seldom get far into a parser.
A second repair lets a short loop stand among many choices.

[observed] Five differ, and [nobody outside can tell](0064-laser-q.rfc.md#which-caller).
Runs found two of them. The solver found three that 600 made-up runs and
every real one had missed. Whatever it cannot read reaches the disk. An
answer takes about ten seconds, and I stopped at 40.

[inferred] These commits held no mistake that a user could see. So they
show that such a proof can often be had, and not that it helps. This is
one application, and I had its parser in view when I built the reader.
Patterns in place of conditions may also be an easy kind of change.

### The cheap rival

[observed] I changed one token in the line-break rules, 72 times over.
The comparison said `differs` for 68 and `same` for 4. rustc's build
showed the difference for all 68. It showed none for the other four in
100 million runs each.

[observed] **Random runs alone found nearly as much.** With arbitrary
inputs they noticed 66 of the 68, half of them within 936 runs. With
inputs made to meet the interesting values they noticed all 68, the
last after four million runs. That takes seconds in compiled code.

[inferred] So a proof is not how you find a wrong change. Random runs
come first. The proof adds the other verdict: `same`, for every input
and every length, which no number of runs can give.

### How it was attacked

[observed] More than forty wrong `same`s have been found and fixed.
Astra 6.3 found a little over half in five sessions with the code. I
found most of the others by rereading, and random programs found one.
Astra's provider cut all five sessions short, so a clean result is
still owed.

[observed] **Two came from the question and not the code.**
Astra read only the design, and asked what its first listing does with
2^32 edits. The prototype had given Rust's slices the shorter lengths
of P. It also said that a law holds when the law itself stops. No test,
trap or random program here had asked either question.

[observed] Since the reader moved to rustc's own intermediate form
there have been about 25. One was in the proof engine. **The rest came
from working out, from printed text, things rustc already knows:**
which body a call runs, which constant a name means, how wide an
enum's number is, whether a destructor runs. Random programs from my
own generator found none of these, in 315 programs and 18,900 runs. A
generator covers what its author thought of.

[observed] **Three more came when I first asked P itself.** My reading of
Rust had been checked against rustc from the start. My reading of P had
only been checked against me, because P looked small enough. When I ran
[P's own engine](../examples/q/engine.py) beside it, four things were
wrong. A cast drops bits and is not a check. A number takes the width of
what it meets. Fresh storage is zero. And `&&` works out both sides. All
but the third had let a wrong `same` through.

[observed] What guards it now:

- 42 pairs of ordinary Rust that differ in rustc's build. None comes
  back `same`.
- 51 more traps for the proof engine, with 38 conditions that each have
  a trap which passes when the condition is taken out.
- P's engine, on 600 random P programs and on the 1,143 examples that P's
  and our SQL database's authors keep beside code the reader takes. No
  disagreement.
- 2,296 one-change mutants of real programs, 2,721 changed random
  programs, 2,083 random programs asked whether they can stop, and
  11,378 put through the recipes. No wrong verdict.
- A one-token change with every run that shows it hidden from the
  proof: 384 random Rust functions and 40 changes to the SQL parser.
  No wrong `same`. This is the harshest test I found.
- 32 functions and 566 random ones that the reader runs exactly as
  rustc's build does.

### What it cannot do

- **It reads very little existing Rust.** Of 2,661 functions in Laser's
  workspace, 60 can be read whole. 2,497 fail at once because of a
  parameter's type, most often `&str`, a tree or a path. Data is the
  obstacle. Syntax mostly is not. In our SQL database's P it reads 85 of 127.
- **It forgets.** A bound that was checked before a loop is unknown
  inside it, unless the loop checks it again.
- **It leaves some ordinary edits open**: stopping once the answer is
  known, making one loop from two, counting down, and two at a time.
- **It does not know multiplication** beyond small cases, or summaries
  such as one bit per locked slot.
- **Nothing checks its proofs.** Solver answers, the recipes' code and
  the reader are all trusted. Twelve Lean theorems cover the ideas and
  not the Python.
- **It is slow.** Seconds are normal and the parser took eight minutes.
  One run used 36.7 GB before I stopped it. Runs are capped now.
- **It has had no author trial.** Whether it saves anyone time is
  unknown.

## What real edits get wrong

[confirmed] On 2026-12-22 Charlie Cheever approved the first stage of
[Laser Q](0064-laser-q.rfc.md#1-what-do-real-edits-need): take real
edits, find the wrong ones, and see which tool would have noticed.

[observed] The sample is every change that an agent made to an existing
P function from December 19 to 22 and then ran or committed. I replayed
the saved sessions, to get back drafts that no commit holds. Another
Claude session built the comparison by runs without seeing the edits,
and froze it at `a23ff6e0a7`. The prover is the frozen prototype. The
[labels and answers](../examples/q/real/edits.json) are kept without
the code, and [count.py](../examples/q/real/count.py) prints the numbers.

[observed] The [rules](../examples/q/real/RULES.md) came first, and I
labelled each edit before I asked a tool about it. I was not quite
blind. I had run the prover on four commits the day before, and 134 of
the 210 edits below touch a function from them.

[observed] **Of 210 edits meant to change nothing, none was wrong.**
They come from 78 commands and commits in 11 sessions. The highest rate
that still fits is 1.7% of edits, 4.6% of commands or 28.5% of sessions
(95%). The first is too kind, because the edits of one command are alike.
Another 36 were meant to change something, and 60 belong to P's own tests
and tuning.

[observed] Four things speak for the zero:

- A fresh agent saw only the words and the code. It agreed with me on
  the purpose of 95% of 246 edits, and none looked wrong to it. It took
  eleven more for harmless than I did, and five of those differ. Four
  drop the second of two syncs in a row. The first had succeeded and
  nothing was written since, so no disk can tell. The fifth runs into P's
  own mistake, below. So the zero holds by its labels too.
- After 12 of the commands came a message of failure. I read all 12.
  None was about the edit.
- Of the 147 edits from sessions, 50 changed again later, none to
  repair the edit before.
- This is what shows each of them right:

| | Edits |
| --- | ---: |
| A proof | 84 |
| Only promises differ, and P erases those | 13 |
| Runs find no difference, and two readers agree | 68 |
| A tool shows a difference, harmless for a reason that I could name | 24 |
| Two readers alone, because no tool could settle it | 21 |

[observed] The last row is the weakest, and 11 of those 21 are in code
that stores things. My rules call an edit settled only if a tool has
looked at it for long. Read strictly, the 21 are not settled, and the
wrong ones are between 0 and 21 of 210.

[observed] One thing speaks against it. I changed one label after a tool
had answered. I had taken an edit in a Bun program for a faster version,
and the runs showed a difference. It adds a second way of sampling, so I
now count it as meant to change something. The second reader, who knew
nothing of the runs, had called it that too.

### What each tool said

| The 210 edits | Same, or no difference | Differs | Gave up | Not read, not asked |
| --- | ---: | ---: | ---: | ---: |
| Runs, three searches of 1 s | 151 | 23 | | 36 |
| Runs, three of 10 s | 150 | 24 | | 36 |
| The prototype, 40 s | **84** | 4 | 55 | 67 |
| CBMC on P's own C, up to 4 elements | 43 | 8 | 64 | 95 |

[observed] So 40% are proved the same (33 to 47%), and 38% if I leave
out the commits that had helped me mend the prototype. Of the 67 that it
cannot read, 48 reach the disk. CBMC settles four that the prototype
leaves open.

[observed] The 68 edits that rest on runs and two readers got 60 seconds
for each search as well. That showed nothing new. The prototype and CBMC
found eight harmless differences by themselves. The runs showed seven of
them and cannot read the program of the eighth.

[observed] CBMC came with [Kani](../examples/q/bounded.py), which reads
only Rust. Asked about 25 ordinary Rust edits, Kani said the same for
all, up to 4 elements and in about 2 seconds each. Of nine pairs that do
differ it caught seven. The other two need more than 2^32 elements.

[observed] **The runs can see.** Of the 36 edits meant to change
something they showed 24. Of the other 12, six change nothing by
themselves, four only accept more inputs, one adds a check that good
data never trips, and one cannot be read.

[observed] **They also raise questions.** They too showed differences on
24 harmless edits, though not on the same 24 as in the table above. 13
of them need arguments that no caller passes. Four come
from P's own mistake, below. Two need a page with unsorted keys, which
opening a file refuses. In two a parameter changed along with its
callers, and in two the difference is in another function of the same
edit. One is only in what a refusal leaves behind, and every caller drops
that. If only what an exported function shows had counted, 9 of the 24
would be left, along with 23 of the 24 that were meant.

[observed] **One disagreement was P's own mistake.** The prover called
two versions the same, and the runs did not. P's compiler
[runs a `fold` once too often](../issues/closed/20261222-p-fold-in-a-branch-runs-once-too-often.md)
inside an `if`. P had refused four right drafts because of that, with a
message about a bounds check. It accepted a small example and returned 7
where the text says 0. Now it refuses such a loop and says why.

### Would the runs have noticed a mistake?

[observed] A mistake could hide in the 68 edits that rest on runs. After
the second panel I planted small random ones in the lines that those
edits had changed, up to two in each, and asked the same frozen
comparison about them. I did the same with the proved edits. Of the 261
mistakes, 4 turned out to be harmless. In 12 of the 152 edits none
fitted.

| Planted in | Mistakes | Found in 1 s | In 10 s | In 60 s |
| --- | ---: | ---: | ---: | ---: |
| Edits that rest on runs | 114 | 103 | 108 | 111 |
| Edits that are proved | 143 | 143 | | |

[observed] **None was left for a proof to find.** Ten seconds missed six,
and the prover can read none of them, because they all reach the disk.
Three of the six needed a minute, and one of those reads a page of the
file into the wrong place. The last three show only if two copies of the
database are both valid, equally new and different.

[inferred] Real mistakes are not random slips. So this shows how closely
the runs look at this code. It does not say how many real mistakes they
would miss.

### Which mistakes did get in

[observed] Mistakes did reach P programs and their hosts in those days.
I found twelve in the sessions and the reviews. Six more were
caught before there was any code, four by reviewers of a design and two
by the agent's model.

- **Ten were in the storage of our SQL database**, which is private, so only
  the kinds are told here: what still holds after a sync has failed, what a
  reader may see and when, and what is cleaned up after an interruption.
  Reviewers found six, and the agent's tests, its simulated disk or
  the agent itself found four.
- In Bun, a shortcut with the same result changes `RegExp.$1`. The agent found it.
- `escape` writes without checking for room. P's checker found it.

[inferred] **P's checker found one of the twelve, and a question about
*same* would have found none.** The first was meant to change something.
The one in Bun hid in a side effect that nobody compared. The other ten
were in new code. Independent reviews found six, and the agents found
five, three of them with a simulated disk or a test.

### The mistake that passed the crash trial

[observed] One of the ten got furthest. Astra had suggested that change.
P accepted it, the agent's model found nothing wrong, and it passed
16,160 interrupted reopens. Neon refuted it five minutes after the edit.

[observed] P has had a general crash trial since the evening of that
day, `file crash`. It finds another of the ten at once. It
still passes this one, after 29,076 simulated recoveries, because on its
disk a write stays visible after a failed sync. A
[study on Linux 5.2](https://www.usenix.org/system/files/atc20-rebello.pdf)
found the same for ext4 and XFS. Btrfs went back to the old data.

[observed] I tried a small explorer. It starts the compiled program again
from every state of the disk that faults can lead to, until nothing new
turns up. The program here commits twice.

| Disk | Shared sync | As it was kept | First SQL engine | After its repair |
| --- | --- | --- | --- | --- |
| P's `file crash` | passes | passes | **wrong** | passes |
| The same faults, explored to the end | passes | passes | **wrong** | passes |
| A failed sync can also take writes back | passes | passes | **wrong** | passes |
| An interrupted write can also ruin its block | passes | passes | **wrong** | **wrong** |
| Both | **wrong**, 27 s | passes, 19 s | **wrong** | **wrong** |

[inferred] So the answer depends on the disk one assumes. A crash trial
should say which disk that is, and offer a harsher one. The explorer is
167 lines of C, kept outside git in `target/raw/q-crash` on the machine
where this was done. Whether P should have it is not decided. Another
session has since [tried ten of the mistakes](0065-one-question.rfc.md#models-find-real-mistakes-though-not-all)
against a model of its own and reports that five show.

### What agents already do

[observed] They compare versions themselves. At least 13 messages, from
six sessions, report that an old and a new version agreed on the same
inputs, up to 54,770 of them. Each of the three large rewrites of
our SQL database had such a comparison. It took 1.5 to 4 minutes to write and
about 10 seconds to run.

[observed] P's refusals cost little here. In applications there were 89
different ones, planted faults included. Half of the time P accepted the
program within a minute, and three quarters of the time within 4.2. The
sessions were active for about 190 hours, if a pause counts for half an
hour at most. At most 13 of those, or 7%, lay between such a refusal and
the next program that P accepted.

### A first use for proofs?

[observed] A proof is worth most where nobody reads the code. While the
second panel sat, another Claude session offered such a case: a compiler
from Ibex's bytecode to P, with every result compared with the
interpreter. So far it is a toy compiler and some programs written by
hand, on the branch `research/laser-q-ibex5` in `examples/q-ibex5`. The
session changed the prototype for it. It reports that all 26 right
programs are now proved the same, and none of 99 wrong ones. Nobody has
reviewed that.

[observed] I [asked the runs](../examples/q/real/compiled.py) about the
bugs that this trial plants in its compiler. To its short programs I
added longer ones, made by its own generator. A bug is known to matter
if one of 440 plain random runs shows it.

| Length in instructions | Bugs known to matter | Found in 1 s | In 10 s | Other bugs | Found in 10 s |
| --- | ---: | ---: | ---: | ---: | ---: |
| 6 to 12 | 76 | 76 | | 18 | 3 |
| 50 and 100 | 70 | 67 | 70 | 42 | 22 |

[observed] Where the three late ones sit, no run had left the program
yet, and the report of the runs lists those exits as not reached. Ten
seconds also found all 12 of the trial's handmade mistakes that need no
floats. One of those is so rare that the trial's own runs never met it.

[observed] **The prover could do something that runs cannot.** It got the
20 bugs that nothing had shown and seven minutes for each. It proved
eight of them harmless, and I read those eight and agree. It could not
settle the other 12. Nine of them sit in blocks that 3,000 random inputs
never came to. It also proved 12 of the 16 right versions of the longer
programs, in 6 to 240 seconds. The other four are two programs in which
those inputs miss some blocks. This prover takes its guesses from runs,
so where no run comes it is blind too.

[inferred] So the runs belong behind such a compiler first, with inputs
that reach every block. The proof then adds a yes for every input.
Whether that is worth its price is for those who ship the compiler to
decide. These programs only add, subtract, compare and jump. A real
compiler also has calls, objects and strings, and about those this says
nothing.

### What follows

[inferred] For finding mistakes, proofs of *same* have nothing to do in
work like those real edits. The runs can take over the comparisons that
agents write by hand. P has had them [as a command](../../laser-p-progress/p/runs/README.md)
since December 22.

[inferred] Half of the real mistakes were about what a program may still
assume after something outside it failed. Neon reads this more strictly
and counts three. That is where another tool could help, and where
another reader already does. But all twelve come from a few days, mostly
of building storage engines. They do not show where mistakes are in
general.

[observed] The evidence is narrow. It covers four days of strong agents,
11 sessions and some commits. Two thirds of the 210 are from one SQL
engine, and as many replace words and offsets with typed records. Runs
stopped at 60 seconds, and not at the 1,000 that my rules asked for. A
mistake that nobody has noticed, and that no run reached, would be
missing here.

[observed] Proofs reach less elsewhere. Outside the typed records 19 of
73 edits are proved (26%), and in code that stores things 6 of 48. The
sample takes only functions that kept their name and their file. That
left out nine. Five moved to another file with nothing but their headers
changed, and the runs see no difference in them. Four are gone, and only
functions in the sample had called them.

## Keep, change, drop

| | From | Why |
| --- | --- | --- |
| Keep | P | Examples beside functions, run by the interpreter and by native code |
| Keep | P | Memory the caller hands over. No hidden allocation |
| Keep | P | Order contracts, and crash trials from `steps` and `state` |
| Keep | O3, O-Fable | Reuse a verdict only while everything it read is unchanged |
| Keep | O-Fable | Regular attacks by someone other than the author |
| Keep | O-Ultra | A plain version as the meaning of a tuned one |
| Keep | O2, P | Millisecond edits by patching what runs |
| Change | O, P | A refusal becomes `open`. The program still builds, runs and is tested |
| Change | O4, P | Compare two programs with one tool, and not one tool for each shape |
| Change | P | Proof hints are found by the tool. When it fails, it asks for an example |
| Drop | O, P | More notation, until a trial shows that it pays |
| Drop | O2–O5 | A custom backend as a first step |
| Drop | all | Goal counts as a sign of progress |

## What this evidence cannot show

- The tasks are small and most trials have three authors per arm. All
  authors were strong models, and none were people.
- The machine was shared, with loads from 25 to over 70. Small
  differences in time mean little.
- The real edits are from four days, strong agents and mostly one
  database.
- P is moving quickly. Several results here landed while I was writing.
- The projects measured different things. I compare within a trial and
  avoid ranking the languages.
- I designed Q while reading this. Someone who did not should check
  whether I gave P's results their due.

## Tests worth keeping

[inferred] These small cases told good tools from bad ones. Any
successor should start with them.

| Case | The input that matters |
| --- | --- |
| [Light bars](../../laser-p/p/trial2/array-new/clasp.lsrp) with `spare[0]` | widths `[4,3,4]`, colors `[0,0,1]` |
| Sensor log, before and after its rule changed | bytes `173, 0, 0` |
| Line breaks with the history dropped | after `(`, a space and then a letter |
| [Settings](../examples/q/tour/in_place.rs) applied in place | edits `[0, 0x8000000]`: refused, and slot 0 changed |
| [Locked settings](../examples/q/tour/locked_fast.rs) checked too early | edits `[0, 0]` |
| [SQL `AND`](../examples/q/typed/value_wrong.rs) with NULL | false AND NULL is false |
| [Save](../examples/q/tour/save.rs) again when unsure | the first write did happen |
| A policy that always refuses | any request at all |
| An enum one byte wide | variant 255, plus one |
| [A position kept in a `u32`](../examples/q/typed/narrow.rs) | a slice of more than 2^32 elements |
| A law that stops | any input that stops it |
| Exact3's text in two calls, one word short | `[37, 35]`, then `[27, 34]` |
| [Bun's scanner](0057.000.000-k-evidence-for-p-and-q.research.md#a-blocked-line-feed-in-bun), paid twice | a fourth call, after the last byte |
| P's `a && b` where `b` reads past the end | any `a` that is false |
| A changed rule, judged only against the old one | the right and the wrong version look alike |
| Two branches that each keep the rule, merged | the merge does what neither branch did |
| [A recovery that shares its last sync](#the-mistake-that-passed-the-crash-trial) | a sync that fails and takes writes back, then an interrupted write |
| [Looking after a failed sync](../examples/q/tour/tour.rs) to see if a record is there | it is there, and a crash loses it |
| P's `fold` [inside an `if`](../issues/closed/20261222-p-fold-in-a-branch-runs-once-too-often.md) | any input for which the branch falls through |

## What this asks of Q

1. Never refuse a program that works. Say what is not settled, and
   build it.
2. Compare answers. Local safety is one part of an answer.
3. Start from a language whose authors already know it.
4. Run first, prove second. A difference comes with an input.
5. Take the meaning from the compiler that builds the program, as
   resolved items and never as names.
6. Keep one engine for every application, and let authors say what to
   compare.
7. Keep proof off the path from an edit to a running program.
8. Treat a reply that is not sure as a value with its own rules.
9. Expect to be wrong, and pay someone else to show it.
10. Start from what real callers pass, and judge at the boundary that
    they can see.
11. When a function is called in pieces, compare the whole conversation.
12. Ask what a program may still assume after a write, a sync or a call
    has failed. Half of the [real mistakes](#which-mistakes-did-get-in)
    were there. Most were in new code, which has no older version. The
    shared sync had one, and only a harsher disk tells the two apart.

## Replay

[observed] `python3 -B examples/q/replay.py` reruns the experiment and
marks any line that no longer matches. Its [README](../examples/q/README.md)
lists the requirements and the saved output. The K note's
[archive](0057.000.000-k-evidence-for-p-and-q.research.md) replays
separately. Figures for O and P come from the linked documents, and I
did not rerun those projects.
