# LLP 0066 — What can be proved, and where it pays: Laser R, Laser P and Rattle

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification
**Author:** Claude (Opus 5.6), at Charlie Cheever's request
**Date:** 2026-12-22
**Related:** [Laser R](0065.001-laser-r.research.md), [maximum control in R](0065.002-maximum-control.rfc.md), [Laser P](../../laser-p-progress/llp/0062-laser-p.research.md), [an earlier reading of Rattle](../../laser-p-progress/llp/0050-anthropic-rattle.research.md)

## What was asked

[confirmed] On 2026-12-22 Charlie Cheever asked to compare five things: Laser R and Laser P today, the ceiling of each
in its present direction, and Rattle today. It should cover all that people care about in verification, and above all
what is worth proving for ibex, Exact, Exposé, our SQL database, Snapback and apps built with Exact.

[observed] The session that wrote R passed on a second question from Charlie Cheever: should [R and P be
combined](#both-together)?

## The answer in short

[inferred] **For our SQL database R and P now promise the same: no input stops the whole engine.** This morning only P
did. With nine more lines of facts R also proves the order of writes: it refused six of six planted mistakes there, and P
three. I wrote them on a copy, and its author has since put them into the engine. P stays for now. R has passed its last
trial since, so the next feature should decide.

[inferred] **P is still the better prover for small kernels.** It follows them down to the finished binary, and deeper
things can be proved by hand in Lean. R has no way there.

[inferred] **R's prover is a day old, and was wrong 24 times on that day.** All of that is repaired. A mistake in the
prover costs R a stop, because every check stays in what ships. In P it can cost memory. But one of the 24 was a hole in
the language of R, and that one could cost memory too.

[inferred] **R's best part is still its laws, and laws need no R.** Laws and a model of a bad disk found all six logic
mistakes that I put into the database. The two provers saw one of them between them.

[inferred] **Together they make sense as two floors and not as one language, and for the database alone.**

[inferred] **Rattle proves the most, and we cannot use it.** It covers full behaviour, unsafe code, threads and the
bytes of the executable. It is also an unmaintained preview for x86-64 Linux, and foreign code ends every theorem.

[inferred] **Most of what goes wrong in our products is out of reach for all five.** That is late answers, lost or
doubled writes, stale state, and commands that hit the wrong thing, in running code in several languages. Random
orders of events on the real code find these. Proof pays for a few small cores.

| | Which of the five | Prove this | Leave this to tests | Both together? |
| --- | --- | --- | --- | --- |
| Our SQL database | **R or P**, about equal in what they prove. P until a new feature in both has decided | Nothing stops it, the order of writes | Right answers, bad disks, power cuts | Share the tests now, a kernel later |
| ibex | **CBMC on the C itself**, one function at a time as R does it. P for small kernels | Sizes in the C fast paths, the bytecode verifier | Compiled against interpreted code, collections at every step | P alone, under Rust |
| Exact | **P** for small decisions | Rights, releases, "a refused step changes nothing" | Updated against fresh, orders of events, crashes | No |
| Snapback | **P** for one core | A page and the pending writes on it | Wake-ups, lost replies, schema changes | No |
| Exposé | None needed | The gate before flashing, what may be logged | Whether the image holds all that it opens | No |
| Apps built with Exact | None | Close to nothing in each app | Random orders with a slow and failing server | No |

## How this was made

[observed] I am Claude (Opus 5.6), made by Anthropic, which also makes Rattle. The same model wrote R. The session
that wrote R asked for this document, and asked me to be hardest on R. Nobody independent has reviewed it. That session
read it, ran the deciding parts of lines 2, 10 and 15 again, and counted the facts in P again. It got the same. It then
brought up to date what had changed since: the facts about the order of writes, and what a second attack on R found.

[observed] I ran R and P on copies: R as of 12:45, at 2282d760b4, at e58ecea71a and at 25dfb5bf21, with its engine of
12:53 and at the end of 14:33, and P at 678a887a4c, 046f41bafc and b5806f2b8c. The machine was very busy, so times are
rather too long than too short. Rattle needs x86-64 Linux and did not run here. What I say about it comes from its
[repository](https://github.com/anthropics/rattle) as of 2026-12-17, its only commit, read on 2026-12-22.

[observed] Five helpers read the history of the products, and I looked up about fifty of the commits that they named.

These words mean the same in every table:

- **all**: proved for every input.
- **small**: proved up to a small size, or for a fixed small number of things.
- **hunt**: searched or tested, without a proof.
- **no**: nothing looks at it, or it cannot be said.

## What I tried myself

[observed] On 2026-12-22. A *fact* is a line that only helps the prover, such as `needs`, `gives` or `keep`.

| | Question | R | P |
| --- | --- | --- | --- |
| 1 | Can anything stop the database's storage part? | No: all 57 functions, with 40 lines of facts | No |
| 2 | And the whole engine? | No: all 144 functions. 6 to 9 s from nothing, 2.4 s after an edit. 68 lines of facts, and 7 of functions for facts | No: all 128 functions in 0.8 s, with 72 lines of facts |
| 3 | Small programs of mine that really fail | 53 of 53 noticed | 29 of 29 refused |
| 4 | 12 harmless edits to the storage part | 11 still closed, 0.7 to 3.5 s | 11 still accepted, 0.6 to 0.8 s. Both fail on the same one |
| 5 | 8 matching mistakes with indexes | 8 noticed | 5 refused. Accepted: a page with 28 rows where 27 fit, and two more |
| 6 | 6 mistakes in logic, such as a missing sync or a checksum that is not compared | The prover notices none, the laws all 6 in about a minute | The checker notices 1, the disk trials 5. The sixth needs a full cache. An engine that saves only two changed pages passes the disk trial that I ran |
| 7 | A function with a local array of 32 MB | Listed now, "takes 30.5 MB of stack", if a whole file is asked. The engine takes 188 KB at most by that sum, and 57 when I measured | Refused: 64 KB at most, and no recursion |
| 8 | A table is checked once, and then trusted | Can be written, but the prover cannot use it | Proved, with `each` |
| 9 | "An answer counts at most once", four open requests, any number of steps | Proved in 0.9 s, 3 of 3 planted mistakes noticed | Cannot be said: "contract reads storage" |
| 10 | Assumptions that contradict each other | Noticed | Accepted in silence |
| 11 | `biggest` returns the smallest, and no fact says otherwise | Accepted | Accepted |
| 12 | Does the finished Arm64 code of my binary search do what the source says? | Cannot be asked | Proved in 0.9 s. 15 of 15 wrong instructions refused with an example, 6 of 6 harmless ones accepted |
| 13 | The same for the database | Cannot be asked | Refused for all five entries that I tried. What ships goes through a C compiler. By its own documents 120 functions that its SQL tests reach do pass, in a build for tests |
| 14 | C that ibex ships: `String.repeat`, before and after its overflow was fixed | The method works **without R**: CBMC finds the overflow in 0.1 s, and nothing in today's code in 2 s, with one fact about the heap | |
| 15 | 6 mistakes in the order of writes, such as a page saved after the root | 6 refused, once I had added nine lines of facts and one word of state. They are in the engine now, with a tenth line, and there it is eight of eight | 3 refused. Its policy covers three small functions. Pages or the map saved after the root are accepted, and a commit that goes around them |
| 16 | Small mistakes made at random, the same kinds in both engines | 94 of 293 refused. Of the rest, 45 give wrong answers in silence and none stops the engine | 53 of 330 refused. Of the rest, 54 are silent and none stops it |
| 17 | Anything at all in the caller's memory, in the pages and in the file, changed between calls | It never stopped, in 1.6 million sequences of about 19 calls. Without the facts it stopped within 72 sequences, 8 times of 8 | It never left its memory, in 120,000 such sequences. With one bound loosened on purpose it did, 9 times of 24 |
| 18 | Programs made at random: is a "yes" ever wrong? | Never, in 6,500 programs. **But a reader found 15 holes** that were there during the first 3,900 | Never, in 1,396 that it accepted. With masks broken on purpose, 36 of 89 were noticed |

[observed] **R's prover broke its word today.** At 2282d760b4 it said "fails no check" about `length([x + 1, 2])`, and
about a function that calls itself for ever with named arguments. By its author's report somebody found 15 such holes
within an hour, by reading, after the author's own six. A second attack found that all of these were closed, and found
one more: a record that is copied onto a place which shares some of its bytes. Then a second reader, new to all of it,
found two that were left. A fact was read with the names of whoever calls the function. And a list could keep a loan, so
an accepted program could use the memory of a function that had returned. All 24 are repaired. My random programs
saw none of the 15. They catch crude mistakes, fine ones take a reader. Nobody read P's checker like that today.

[observed] **Some of what ships in R is not proved.** `build` writes some loops twice, and the copy does up to 64
turns at a time. Two loops of the engine ship with one. It is only tested. 2,981 random loops of mine found no
difference, and then a reader found three: a counter called `i8`, a sum of numbers without a type, and records too large
to copy. They are repaired. What an `extern fn` does is not looked at either.

[observed] **A proof that nothing stops says little about right answers.** To please their provers, R's SQL part cuts
numbers down to their range in 45 places, and P's storage part cuts every index. P's SQL part reports an error
instead. I expected more silent mistakes in R from that, and did not find them: 27% of the mistakes in SQL were silent
in both (16). But by its author's report two of twenty planted mistakes went unnoticed once guards had replaced the
stop. A new law finds one of them again. R's laws noticed 91 of the 102 SQL mistakes that its prover let through. One
that they missed: texts of one length that differ only from the eighth letter on count as equal. There is a law for
that now.

[observed] Lines 9 and 15 are one trick that its author had not thought of: a rule about stored state in a record.

## The dimensions

[observed] for the three columns about today, [inferred] for the two ceilings. Rattle's column says what its documents
claim. A number in brackets points to the list above.

### Nothing goes wrong

| | R now | P now | R's ceiling | P's ceiling | Rattle now |
| --- | --- | --- | --- | --- | --- |
| Memory safety | **all**, while it runs: a bad index stops the process | **all**, before it is built | **all** | **all**, in the binary too | **all**, with unsafe code and a heap |
| No input can stop it | **all** for the engine (2, 17) | **all** for the engine (2, 17) | **all** | **all** | **all** |
| It comes to an end | **all** where closed, but 2^64 turns count as an end | **all**, same limit | same | same | **all** for total functions, and those do no input or output |
| Stack | **all**, with a figure, for whole files (7). Not for C that they call | **all**: bounded by rules, but no figure | **all**, with a figure | **all**, with a figure | **no**: a program that overflows its stack "satisfies any contract" |
| Memory | **all**: it never allocates, the caller lends | **all**, the same, and `reserve` can fail | same | same | **no** |
| Time | **no** | **no**. A branch counts steps for sampled inputs | **hunt** | **small**: counted instructions | **no** |

### It does the right thing

| | R now | P now | R's ceiling | P's ceiling | Rattle now |
| --- | --- | --- | --- | --- | --- |
| It meets a specification | **hunt**, and **small** for 14 little laws | **all** for two kernels, by hand in Lean. Else clauses about single words | **small** | **all** for kernels that run alone, by hand | **all**: zlib, a ray tracer, its own compiler |
| The new version equals the old | **hunt**, or **small** | **all** for straight code and folds, else **hunt** | **all** for loops that go in step | **all** for more kinds of loops | **all**, by hand |
| A rule holds after any number of steps | **small**: a record of fixed size, but any number of steps (9) | **no** for stored state (9) | same | **all** | **all** |
| Is the specification too weak? | **hunt**: `doubt` plants mistakes. Laws noticed 1,293 of 1,541 by its report, 91 of 102 in mine | **no** general tool. The disk trial plants 14 | same | **hunt**: it has the parts | **no**. In a field report 2 of 3 planted mistakes passed contracts that an AI wrote |

### Files, formats and protocols

| | R now | P now | R's ceiling | P's ceiling | Rattle now |
| --- | --- | --- | --- | --- | --- |
| Writes and syncs come in the right order | **all** for the engine (15) | **all** inside three functions, **hunt** around them (15) | **all** | **all** | **all**, as a list of system calls |
| A crash loses nothing that was promised | **hunt** on a model of a bad disk | **hunt**: nine kinds of disks, two million runs a minute | **small** | **small**, a model in Lean by hand | **no**: system calls "rather than what ends up on disk" |
| A damaged file gets an answer | **all** | **all** | **all** | **all** | **all** |
| Write and read back gives the same | **small** for fields, **hunt** for pages | **hunt** | **small** | **all**, by hand | **all**: zlib |
| Late, doubled and lost answers | **small**: a few slots, but any number of steps (9) | **small**: walks a finite number of states | same | **all** for small machines | **all**, except that something happens at last |
| Devices end up with the same data | **hunt** | **hunt** | **small** | **small**, or by hand | **no**: on its list of open questions |

### Threads, numbers and secrets

| | R now | P now | R's ceiling | P's ceiling | Rattle now |
| --- | --- | --- | --- | --- | --- |
| Races and deadlocks | **no** | **no** | **no**, by design | **no**, by design | **all**: threads, atomics, locks with levels |
| Overflow of whole numbers | **all** where closed | **all** | **all** | **all** | **all** |
| Floating point | **no**, there is no such type | **no**. It has the numbers, and knows nothing about a result | **small** | **small**, and much work | **all** |
| Time tells nothing about a secret | **no** | **no** | **no**, by design | **all** for kernels | **no**: an open question |

### Boundaries, compilers and the binary

| | R now | P now | R's ceiling | P's ceiling | Rattle now |
| --- | --- | --- | --- | --- | --- |
| Calls from C, JavaScript or the system | A null pointer or an overlap stops the process | The caller owes everything, and nothing looks | same | Checks at the door | Contracts of foreign code are believed. **No** theorem remains |
| The binary does what the source says | **no**: trusts Clang, and its own copy of some loops | **all** for kernels, on six targets (12). **no** for the database as it ships (13) | **no**, by design | **all**, for the database too | **all**, to the last byte |
| A garbage collector | **no** | **no** | **no**, by design | **no**, by design | possible |
| A compiler or JIT | **hunt** | **hunt**: register liveness agrees for 155 ibex functions | **hunt** | **all** for single passes | **all** for its own, with 1.8 million lines of specifications, proofs and lemmas |
| Logic of layout and interface | **hunt** | **hunt** | **hunt** | **small** | possible |

### Trust

| | R now | P now | R's ceiling | P's ceiling | Rattle now |
| --- | --- | --- | --- | --- | --- |
| What has to be right | Python from today, CBMC, Clang, the copied loops | Python front end, Rust checker of 8,030 lines, Clang. For kernels a machine model in place of Clang | same | same, without Clang | Front end, proof kernel, models of x86 and Linux, each contract |
| Who checks the checker | Its author, random programs, and two readers in three rounds. 24 holes in a day, all repaired | Altered programs, a second engine, Lean in parts. One false answer repaired this week | A second prover | A small checker of stored proofs | AI audits: four closed proofs of *false* in December, some defects open. No person has read it |
| What a wrong proof costs | A stop: all checks stay. A hole in the language costs memory, and there was one | Memory: the checks are gone | same | same | Memory as well |

### Effort and use

| | R now | P now | R's ceiling | P's ceiling | Rattle now |
| --- | --- | --- | --- | --- | --- |
| Facts for 1,000 lines of code | 50 | 32 | about the same | the same. Hundreds with Lean | 800 of specification and 1,800 of proof for zlib |
| Length of the same database engine | 1,500 lines | 2,263 lines | | | none. Rust takes 2,370 |
| Work of an agent until the proof stood | An hour and a half for the whole engine, tool included. The author knew both | not measured | | | Its own guide says to "expect twenty runs or more" |
| Answer after an edit | 2.4 s for the whole engine, at worst 3.5. Laws a minute | 0.8 s, with the binary about 1 s | same | same | "Seconds" for a small crate, 50 s in a field report |
| A harmless edit breaks a proof | 1 of 12 (4) | 1 of 12 (4) | fewer | fewer | not measured |
| What a "no" tells | The line, and `ask` looks for an input | The missing fact, and `breaks` found an input for 23 of my 29 | same | same | At times values, at times an open goal |
| Price while it runs | Every check stays: 8% on average, 19% at worst | None | same, on purpose | None | None |
| Where it runs | Wherever Clang does. Tried on macOS | C anywhere, proved binaries on Arm64, x86-64, RV64 and Wasm | same | more targets | x86-64 Linux |
| Age and care | One day, and it may stop | Four days, 603 commits, 32 commands | | | Five days in public, "not maintained" |

[observed] Other sources: R's [README](../r/README.md), [report](0065.001-laser-r.research.md) and
[direction](0065.002-maximum-control.rfc.md); P's [README](../../laser-p-progress/p/README.md), [control
guide](../../laser-p-progress/p/CONTROL.md) and [where verification
stops](../../laser-p-progress/p/tune/README.md#where-verification-stops); Rattle's README, threat model, audits, zlib
example and issues 281 and 369.

## What cannot be said at all

[observed] This is about today.

- **R:** floating point, a heap, threads, how long something takes, what a function in C gives back, anything about
  the machine code. Facts about every element can be written, but help no proof.
- **P:** clauses about stored state, the order of writes across a whole commit, "the result is sorted", anything about
  the result of floating point, recursion, memory that somebody else changes, how large the stack is.
- **Rattle:** time, memory, the stack, the disk behind a system call, secrets, that something happens at last.
- **None of them:** that a screen looks right, or that this is what somebody wanted.

## Ceilings: what is only work, and what the design rules out

[inferred] All of this is judgement.

| | Only work | Ruled out, and why |
| --- | --- | --- |
| **R** | Facts about all elements, and for functions in C. A proof for the copied loops. Floating point, slowly: CBMC knows it | **The binary**: Clang writes it, and R plans no code generator of its own. **Theorems for all sizes**: the prover looks at one turn of a loop and knows no other induction. **Threads**: "a different question". **Faster code by proof**: withdrawn, all three seats of the panel were against it |
| **P** | Clauses about stored state. A figure for the stack. Planting mistakes as a command. The whole database through the binary check. Constant time for kernels. Checks at the door for C callers | **Threads that share memory**: every rule assumes memory that nobody else changes. **A collector or a tree of objects**: no recursion, no pointers in data. **Large programs** such as a user interface engine: its language is made for kernels. The Python front end stays trusted |

[inferred] **R has reached its ceiling for engines like this one, P is far from its own.** R says that nothing stops
it, how much stack it takes, and in which order it writes. For the rest it gets to small sizes. Then comes a wall:
Clang below, no induction above. P has parts for more, its machine model and the road to Lean. But that road is by
hand, trusts the exporter, and covers two kernels so far.

[observed] R had a [last trial](0065.001-laser-r.research.md#the-last-trial) with four rules, and would have stopped
for good if one of the first three had failed. **1**, an empty list with at most 60 lines of facts: holds, with 48.
**2**, an answer within ten seconds: holds, 3.5 s at worst. **3**, twenty mistakes by somebody else, each of which
really stops the engine and has to make the list longer. By the author's report 15 of the first twenty did, and the
other five can no longer stop it. So ten more were made in the same way, and all ten did. I was not to look at them. In
my own sample 24 mistakes really stop it, and all 24 were listed. **4**, never a wrong yes, unless the cause is found,
repaired and told: wrong 24 times, each time repaired, and told in the report. [inferred] So it holds, but the last
rule only by its exception.

## What to prove in each product

[observed] for what went wrong, with a commit of that product in brackets, [inferred] for the rest. The five columns
say what one *could* get for the deciding part, written again in that language. The code that ships would not be
covered. Only the database exists in R and P. *Kernels* means small parts only. *Order* means the order of writes and
nothing else. *Rewrite* means that a whole subsystem would have to move to Rattle. [inferred] Numbers of issues are
weak evidence. Models wrote most of them, and wrote more where they looked more.

### ibex

[observed] It already uses Verus, Lean, Z3 and CBMC on parts. Models that read the code found most defects, and
fuzzers three. The conformance tests pass, and did not find the first line.

| Property | What went wrong | R | P | R later | P later | Rattle | Best tool |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A cache hit gives what the full lookup gives | A cache knew only the shape of the receiver. Node says `1 2`, ibex `1 1` | small | small | small | all | all | A model where objects of one shape can differ, and runs with caches on and off |
| No reference is used after a collection unless it was kept alive | Eight times (c241dbcf) | no | no | no | no | rewrite | A check at build time, and a collection at every allocation |
| C fast paths stay in bounds, sizes never wrap | `String.repeat` wrote past its string (76224e25) | all | all | all | all, binary too | no | **CBMC on the C that ships (14)**: 40,278 lines in `ibex-vm` |
| Accepted bytecode cannot break the interpreter | A "certified" verifier took bad bytecode (97a44c31) | hunt | all | small | all | all | Verus, where the code is: 3,644 lines |
| Old objects that point to young ones are known | A guard was the wrong way round (a0c1a71d) | small | no | small | no | rewrite | Check the whole heap after each collection |
| Compiled code does what the interpreter does | `a[i] = i` wrong with vectors (40abac19) | no | no | no | kernels | no | Run both, in CI. The fuzzer for it is not there yet |
| Any budget of fuel gives the same effects | Little fuel lost a microtask (0dd9240d) | no | no | small | small | rewrite | Run the tests with every small budget |
| A bad snapshot is refused, a good one comes back the same | 17 entries in issues, fixes and audits | all, for "refused" | all, for "refused" | same | all | all | P or a fuzzer |

### Exact, the framework

| Property | What went wrong | R | P | R later | P later | Rattle | Best tool |
| --- | --- | --- | --- | --- | --- | --- | --- |
| What is updated equals what is built fresh | 26 issues, 13 of them severe (9698695b09) | hunt | hunt | hunt | kernels | rewrite | Random edits on the real engine and on each host |
| An answer counts once, for its own request, and each request ends | 13 orders of events broke a law (ed9fe03cd2) | small (9) | small | small | all | all, but "ends" | Its explorer on the real code. A small proof besides |
| Work never has more rights than its caller | 36 issues, 31 severe. One rule broke six times in a month | all | all | all | all | all | **Proof**: 5,900 lines. Each break took another path, so tests miss them |
| A commit survives a crash, and the store always opens | 1,296 of 12,885 crash images failed (73096dbc2d) | order | order | order | order | no | Its crash explorer, and measuring what each platform keeps (78128e468c) |
| The accepted release never goes back | Broke four times | all | all | all | all | all | **Proof**, or every state of a small machine |
| A refused step changes nothing | Six paths left half a change (daaf4dbfbc) | hunt | all, with `clean` | hunt | all | all | P's `clean` says just this |
| What the check accepts runs on every host | Ten apps passed and crashed on Android (619dc92145) | no | no | no | no | no | One table from which all sides are made |

[inferred] Not worth a proof: the decoder of plans, where nobody has seen a crash and a fuzzer is enough, and layout
against browsers, where the browser is the specification.

### Apps built with Exact

[observed] In 204 graded pairs, apps in Exact had 322 bugs and native ones fewer, 1.58 against 1.14 for each app. In
apps that lived longer, two of three defects were about state and order. The 135 that reported passing tests had 1.53
bugs each.

| Property | What went wrong | R | P | R later | P later | Rattle | Best tool |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Nothing typed, saved or sent is lost or doubled | Saving before the note had loaded sent an empty title (fed91cffc9) | small | small | small | all | no | Random orders of undo, reload and retry. Proof pays once, for an outbox in the framework |
| A command acts on what it was meant for | In a mail app, "archive" hit another conversation when the list had changed | small | small | small | all | no | Random orders. Better a type for "this row" that cannot go stale |
| There is always a way on | "Stop" got lost when it came before the job had a number (c32d896d5c) | small | small | small | small | no | Random walks with slow and failing answers |
| After a write, every view of it asks again | 26 of 154 defects were old data on the screen | no | no | no | no | no | The compiler of Exact can check this |
| Accepted, stored and shown are the same | Typing 09302026 saved 2026-01-10 | hunt | hunt | small | all | no | Tests with random values |
| While locked, nothing is shown or accepted | In a chat app, "delete" could be confirmed over the lock | small | small | small | all | no | Try all states |

[inferred] None of the five reads an app's source. What can be proved belongs in the framework, once. A search among
394 suggested properties for apps kept 21, and none would have caught a recorded mistake.

### Exposé

[observed] Nearly all of its trouble was with images, flashing, scripts and tools. One defect was about memory safety.

| Property | What went wrong | R | P | R later | P later | Rattle | Best tool |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Only bytes that have already started are flashed, and a tested way back exists | A test phone was out of use for two weeks | all | all | all | all | no | A gate small enough to try all cases |
| The image holds all that it opens, in the right form | A list was ignored (76229b88). A program was for the wrong processor (a0a06bc1) | no | no | no | no | no | A program that reads the finished image |
| "Saved" is said only after reading back from the right device | A lasting write went to a RAM disk (486fe450) | order | order | order | order | no | CBMC on 250 lines of C, where two failures still count as success |
| Handshake and log work with any timing | The phone stopped waiting after 10 s, the console came after 40 (2aea6ed5) | no | no | no | no | all | Loom on 165 lines of Rust |
| Only what is allowed gets into a log | Key material did (fbd8484c) | all | all | all | all | all | Proof, or all short inputs: 150 lines |
| The validator computes what the producer computes | 32 against 64 bits of precision (be9e61e4) | no | no | small | small | all | One function for both |
| Messages of the modem are read safely | A field said 8 bytes and had 7 (0f3363aa) | all | all | all | all | no | P or a fuzzer |

### Snapback

| Property | What went wrong | R | P | R later | P later | Rattle | Best tool |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A page shows one state of the server, and each pending write once | A pending +1 counted twice (201c45d245). Seventeen rounds of review | small | small | small | all | all | **Proof** of 4,600 lines without input or output, or laws on a model. Tests did not find it |
| A write happens at most once, and is reported truthfully | A refused write was reported as sent (bf7dbf2c95) | small (9) | small | small | all | all | Random loss of replies on the real code, and a small proof |
| Hidden rows change no answer, and a rule sees the old and the new row | A rule saw only the new row (b2036dd821), found with Lean | small | small | small | all | all | Its oracle, extended to sync |
| A commit that changes an answer wakes who waits for it | 34 issues | hunt | hunt | hunt | hunt | all | Random commits, compared with asking anew |
| A new schema is adopted completely or not at all | 18 issues | hunt | hunt | small | small | no | A crash at every step |
| All pages together equal the whole answer | 3 of 4 rows, and called complete (40900b0ff7) | small | hunt | small | all | all | Random tests, fairly good today |

[inferred] A server on Linux is the one place where Rattle could come into question one day. But this one sits on
SQLite, which is foreign code, and then no theorem remains.

### Our SQL database

[observed] This is the one product where both languages can be measured.

| Property | What went wrong | R | P | R later | P later | Rattle | Best tool |
| --- | --- | --- | --- | --- | --- | --- | --- |
| No input stops it | The highest commit number, and junk in the caller's memory, stopped R's engine. Repaired | **all** | **all** | all | all | all | **Either** |
| A promised commit survives | A row was lost after a failed write. On a Mac, `fsync` did not reach the drive. Repaired | order (15) | order, in part (15) | small | small | no | Facts about stored state, bad disks, and real power cuts |
| After a crash there is the state before or after | Fails on disks that ruin or rot what was saved, and that stays so by decision | hunt | hunt | small | small | no | Laws on bad disks |
| Trees stay sorted, and an index changes no answer | Two kinds of made-up catalogs were accepted. Repaired | hunt | hunt | small | all, by hand | all | SQLite as referee, and R's laws |
| The file does not grow for ever | 176 pages became 290 in 400 rounds. Repaired | hunt | hunt | hunt | hunt | all | Long runs |
| A failed statement changes nothing | A status came back before the rollback | hunt | hunt | small | small | all | Laws |

## Where testing is the better tool

[inferred]

- **The specification is another program.** ECMAScript has its conformance tests, layout has browsers, SQL has SQLite.
- **The question is what a platform does.** Whether `fsync` reaches the drive has to be measured.
- **The code is spread over four languages.** Drive the real thing through random orders of events.
- **Two sides have to agree.** Make both from one table, then there is nothing to prove.
- **Somebody has to look.** Text that is cut off, and taste.

[observed] **Real defects got past proofs, each time where the proof and the real thing differ.**

- ibex: the model of the cache assumed that objects of one shape share a prototype.
- ibex: the proof of `>>` was about an intermediate form, and the emitted code was wrong (18f9a987).
- ibex: the verifier let out an internal cell 11 hours after its proof joined CI, which did not ask for it (f23ebe07).
- Exact: two defects of the compiler were in its Lean model too (12ed2d7ee7, e919fc0fa9).
- P: with the same wrong mask in both programs, `--fold` proves them equal.

## Both together

[inferred] Yes, and as R's author says, as two floors and not as one language: R on top for everything, P below where
every cycle counts. I differ about the seam, about what to share first, and about "everything".

| | Proved | Tested | Trusted |
| --- | --- | --- | --- |
| R on top | Nothing stops it, the stack, the order of writes (15) | Right answers | Clang, CBMC, the copied loops |
| The seam today | Nothing: `extern fn` takes no facts. A call with overlaps stops | Same answers: `ask` missed 3 of 4 mistakes that I put into a kernel | What P promises, the call |
| The seam, closed | Same answers for every input, and what P needs and gives | | The call |
| P below | The finished code does what P's source says | | P's checker and its model of the processor |

[observed] **The seam need not stay a test.** I closed it by hand for a loop that counts bytes, with a plain version
in P in between. One CBMC question, "does one turn of both lead from any same state to the same state?", ties R's loop
to it for every length, in 0.3 s. P's `--reference` ties it to finished code on six targets, in 1.5 s, if the loops go
in step. Both refuse a mistake that shows only at element 1,000,000. [inferred] A tool could write the version in
between, and nobody would have to trust it. A contract alone closes nothing: `result <= xs.len` allows many answers.

[observed] **As a test it is not enough.** A tool that holds C or assembly against plain R was [built the same
day](0065.002.008-fast-beside-plain.rfc.md) and is out again. It noticed 16 of 18 planted mistakes in small functions, and
8 of 22 in two large loops. There, too, a kernel of P was tied to plain R by a proof, and that worked.

[observed] **P's proven code is not fast by itself.** That loop takes 448 ns for 1,000 bytes, and 17 in plain R,
because Clang uses vectors. A search for which P has a vector form takes 48 against 74, and on runs of 5 to 64 bytes a
fifth of the time of plain R: 1.4 to 2.8 ns against 7 to 14. [inferred] So P helps where it has a form for the loop.
**And a wrong yes of P reaches all memory above it.** R's best argument, that a wrong proof costs only a stop, ends at the first kernel.

[inferred] **It changes something for the database alone,** the only product that could have R on top. Share the tests
first: P's crash simulator for R's engine, R's laws for P's. One driver of mine ran both (17). A kernel comes later,
if a clock asks for it. ibex can use P's floor by itself, under Rust. Other processors R has already.

## What I would do

[inferred]

1. **Leave the database with P for now.** It has that engine, and waiting costs nothing. But lines 2, 7 and 15 took
   away my reason of this morning: about what ships, P proves no more than R.
2. **R has passed its trial since. Port nothing.** Give the next real feature to two agents that know neither engine, one
   in R and one in P. Count time, lines and the mistakes that get through, and keep one engine. I expect R's.
3. **If R loses that comparison,** it ends as a language. Its laws, `doubt` and the sum of the stack go to P.
4. **Let somebody read P's checker for an hour, as somebody read R's.** A wrong yes costs more there.
5. **Give P what R does better,** whatever becomes of R: clauses about stored state (9), which could carry the order
   of writes (15), a warning about contradictory assumptions (10), and a command that plants mistakes.
6. **Put the method of `stops` on the C of ibex:** one CBMC question for each fast path. Line 14 took me 70 lines.
7. **Prove two cores outside the database:** rights in Exact, and the page with its pending writes in Snapback.
8. **Write down what each proof assumes, and test that on the real thing.** The defects above came in there.
9. **Leave Rattle alone** until it has Arm64 or a maintained release. Then read it again.

## Where I am least sure

- **I am the model that wrote R, and today my verdict moved towards R.** Somebody else should repeat lines 15 and 16.
- **R's prover** changed three times while this was written.
- **Random mistakes** fall on different things in both engines, so only large differences count.
- **P's policy for the order of writes.** It refused my tries to put a whole commit into it. That may be my fault.
- **P's ceiling for the binary of the database.** I only saw it refused. This may be weeks of work, or not worth it.
- **Rattle's column** rests on its documents, which are frank about its holes. I could not run it.
- **The products.** The helpers read histories, and saw what went wrong through issues that models wrote.
- **"Close to nothing" for apps.** A framework that owns the outbox and the rows could change that.
