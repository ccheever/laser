# LLP 0065 panel answer — Opus 5.6

**Reviewer:** Claude Opus 5.6 (`claude-opus-5-6`), in the session that wrote the request, ran the trials and wrote LLP 0065. **This is the author's own answer and not an independent review**
**Date:** 2026-12-22, finished at 03:20:38 local time, before either of the other seats had answered
**Redactions:** None in the answer. In what was sent, personal names, link targets to local files and the "Related" and "Author" lines were removed, and so were LLP 0064's Review and Replay sections.
**Method:** One pass. Every seat got the same message and saw no other seat's answer. This seat wrote the message and had read the repository.
**Outcome:** Three ideas and a control. It would try the first, one question about ordinary programs, 70 out of 100. [LLP 0065](../0065-one-question.rfc.md#the-ideas-and-what-became-of-them) says what became of each. This answer does not accept the Draft.
**SHA-256 of the answer:** `636a07c8c43b4abd7b869f92a3ecd93e6efcd4eac79ad36c43250cf413d39aae`

What was sent, SHA-256

- The request · `65e045bef28d9357013b924a402f06903f801211302938d8ddb39eab40a8d116`
- The request and its four attachments, as one message of 20,247 words · `61a32198e5a48d2a351cc419fc964728fd0e8facc0b24574f749ac8e3f6f15cc`

The attachments were LLP 0063, LLP 0064, P's short guide with its chapters on
machine control, crash trials and order files, and programs. The programs were
`apply.rs`, `locked.rs`, `locked_bits.rs` and `locked_fast.rs` from
`examples/q/tour/`, and from the SQL database written in P its commit path,
the order file and crash trial of that, and its values.

**Two statements in the request are wrong.** The warm reopening that showed a
transaction which was gone after a cold one was caught in a design. It never got
into a program. And the log record that was taken for a torn one was a damaged
record, not a good one.

The request, in full

> You are one member of a small panel. Do not spawn agents, clone anything, run remote
> commands or edit files. Everything you need is in this message, so do not look for
> other files. Another member gets exactly this message. You will not see each other's
> answers.
>
> # What we want from you
>
> **Your best idea for a much simpler design that does everything, or nearly everything,
> that two experiments called P and Q are for.**
>
> We build an experimental systems language and its tools. AI agents write most of the
> code in it. P and Q are two attempts. Each works in part, and together they have become
> too much: too many concepts, commands, checkers and lines. We do not want a merger of
> the two with a new name. We want to know what you would build if you had learned
> everything they taught and could start again with one page.
>
> If you have two or three ideas that really differ, give them all, best first. We can
> try more than one. One strong idea is better than three weak ones.
>
> You are free to propose a smaller language, no language, only a tool, a library in a
> language that exists, another model of what a program is, or something we have not
> thought of. If you break one of the decisions listed below, say which and why it is
> worth it.
>
> # What P and Q are for
>
> Number these in your answer. "Nearly everything" means you may give some up. Say which.
>
> 1. **Writing.** An agent writes and changes code at least as fast as in Rust. A program
>    that works is never refused.
> 2. **Memory.** Safe. Layout and allocation are visible and chosen by the author. Records,
>    tagged unions, signed numbers, slices.
> 3. **Edits.** After an edit, say whether any caller can get a different answer, and show
>    an input that proves it.
> 4. **Tuning.** A fast version stands on a plain one. What is known of the plain one holds
>    for the fast one.
> 5. **Rules.** State a rule and know that it holds for every input. When somebody wants it,
>    the guarantee is as strong as a machine-checked theorem, for less effort than writing
>    the proof.
> 6. **Stops.** Say whether any input can make the program stop.
> 7. **The outside.** The order of writes and syncs, a reply that says "it may have
>    happened", recovery after a crash, several requests in flight.
> 8. **Pieces.** Code that stops when its output is full and goes on later. Live state that
>    moves to a new version of the code.
> 9. **The machine.** Control down to one register or one instruction where an author wants
>    it, and a check on the code that was really linked.
> 10. **Speed of work.** From a saved edit to a run in about 100 ms. Proof never delays a run.
>     Builds faster than Rust's, with little disk.
> 11. **Neighbors.** Works with TypeScript on the same memory, and through the C ABI.
> 12. **Cost.** Promises such as "reads at most 16 bytes past its answer", and a warning
>     when something gets 50 times slower.
> 13. **Parts.** What a caller relies on survives a change inside what it calls.
>
> Beyond these: beat optimized Rust at run time. The programs we care about are a layout
> engine, a JavaScript engine, a database and an operating system.
>
> # How big they are now
>
> **P** is a language with its own compiler and checkers.
>
> - An author meets typed records and enums, loans (`read`, `edit`), slices, `split`, `scope`,
>   `reserve` and `drop`, four kinds of loop, and about a dozen kinds of clause and directive:
>   `needs`, `gives`, `clean`, `keep`, `down`, `assert`, `each`, `auto`, `validate`, `scan`,
>   `unroll`, `spread`, order files, caller laws, and `//%` lines for instructions.
> - 32 top-level commands. Three of them have 19 subcommands between them.
> - At least fifteen separate checkers and comparers: one for source obligations, one for
>   scanners, one for 256 byte values, one for byte pairs, one for scalar functions, one for
>   histories of calls, one for derived writers, one for resumable writers, one for policy
>   decisions, one for file modules, one for the order of effects, one for callers, one for
>   crashes, one for linked machine code, and one that runs two versions side by side.
> - About 154,000 lines of tool, test and experiment code. 54,000 are for machine control. The
>   checker for source obligations is 10,900 lines of Rust. Three of its semantics (the
>   interpreter, the C it emits, and the machine model) have no theorem that joins them.
> - One real application, a small SQL database of about 5,000 lines, with about 200 proof
>   clauses.
>
> **Q** is a design and a prototype.
>
> - It asks two questions about ordinary code. *Does every caller still get the same answer?*
>   *Can any input make this stop?* The replies are `same`, `differs` with an input, and `open`.
> - It runs both versions first. If no run shows a difference it guesses from the runs what
>   stays true and lets a solver try to break each guess with one arbitrary turn of the loop.
> - The prototype is 9,000 lines of Python with two readers, four proof strategies and a
>   solver. A separate tool that only runs two versions is 2,700 lines. More than forty wrong
>   `same`s have been found and fixed. Most came from misreading the program.
>
> # What we have learned
>
> The two attached documents have the detail. In short:
>
> - **Checkers refused right programs.** All 26 refusals that could be traced were of programs
>   that worked. That was the whole gap to Rust in one blind trial.
> - **Checkers passed wrong programs.** One wrong program met all 71 of its proof goals. Safety
>   is not the answer.
> - **A second version of the answer caught them**: an example, the old version, a plain rule,
>   a simulated disk.
> - **New notation has tied Rust at best.** The two trials that beat Rust did so because the
>   author wrote less program: only the rules, or a call to a generator. 26 s against 45 s,
>   and 16 s against 20 s.
> - **Runs found nearly every planted wrong change** when they were compiled and aimed. No proof
>   has yet found a mistake in real work that runs had missed. What a proof adds is `same` for
>   every input, so that somebody may rely on it without looking.
> - **Agents do not get plain rewrites wrong.** This is new, nobody has reviewed it, and the
>   documents below were written before it. We collected 210 real edits by agents that were
>   meant to change nothing, from 78 commands and commits. **None was wrong** (95% limit: 1.7% of
>   the edits, 4.6% of the commands). Q's prover showed 84 of them (40%) to be the same for every
>   input and could not read 67. At least 31 of the 210 were made only to satisfy P's checker. It
>   is four days of strong agents, mostly on one database.
> - **The mistakes that did get into programs were about the outside and about state that lasts.**
>   Reviewers from other model families found seven: a last sync shared by two steps of recovery
>   (P's checker and its crash trial both passed it), an acknowledged commit lost after a sync that
>   failed, freed pages that were not wiped, a cached page mask that was trusted, two roots inside
>   one 16 KiB page of the disk, a good log record taken for a torn one, and a warm reopening that
>   showed a transaction which was gone after a cold one. The agents' own tests or models found
>   three: a cancellation that left a lock held, a fall back to an old state on a weaker simulated
>   disk, and a shortcut in a JavaScript engine that changed `RegExp.$1`. P's checker found one, a
>   missing check for room.
> - **Speed came from the algorithm and the layout.** Rust got the same gains from the same
>   changes.
> - **After an edit people wait for linking and loading**, not for checking. Checking a small
>   edit takes 1 to 7 ms, and running it from a new image 100 to 400 ms.
> - **With effects, what may happen next is part of the answer.** A write that may have
>   happened is not a write that failed.
> - **Each new application grew its own checker.** The better ones share a shape: the author
>   says what to compare and the tool owns the search.
> - **Most wrong proofs came from reading the program wrongly**, not from the proof.
>
> # Decisions so far
>
> - Nothing in production changes. These are experiments.
> - Q is to start from P's language and not from Rust. The reason is that Rust's data types,
>   names and generics made programs hard to read for a prover, and that this project exists to
>   replace Rust. You may argue against it.
> - Not wanted: a tracing garbage collector, lifetime parameters as in Rust, macros or build
>   scripts that run arbitrary code, a new general compiler backend while C through Clang
>   will do.
> - People here review tests, rules and reports. They do not review code.
>
> # Five tasks
>
> Use these to show your design. We will try the ideas on the same five.
>
> **T1. Settings.** Apply a batch of edits to eight slots, all or none. The top byte of an edit
> is a slot, the rest its value. If any slot is out of range change nothing and return the
> position of the first bad edit, counting from one. Otherwise return 0. The change: a slot that
> holds zero is locked, and an edit to it is bad. An edit earlier in the same batch can lock a
> slot. Two mistakes that were really made: writing straight into the slots, and checking all
> the locks before the first write.
>
> **T2. Line feeds in pieces.** Write the position of every line feed of a text into an array
> that the caller lends. The text arrives in pieces and the array may be full, or have no room
> at all. The next call goes on. The mistake that was really made: a position that was owed when
> the array was full got lost or paid twice, which shows on the third or fourth call.
>
> **T3. Commit.** A database keeps pages, two root slots and an epoch. To commit it writes the
> changed pages to unused places, syncs, writes the root for the next epoch into the older slot,
> and syncs. Every call can fail, succeed in part, or fail after it did its work. The machine
> can lose power anywhere, and then any part of what was not synced may be on the disk. After a
> restart the database must show the last state it acknowledged or the one it was writing.
> P's version is in attachment 4.
>
> **T4. Sum by hand.** `total = total + x[i] * factor + bias` over 32-bit words, wrapping. One
> author wants to choose the instruction for the middle, another wants the total in one register,
> a third wants four at a time with a tail.
>
> **T5. Values.** Arithmetic and comparison of SQL values: null, 64-bit integers that must not
> overflow, and texts up to 23 bytes. P's version is in attachment 4. The mistake that was
> really made: false AND null came out as null.
>
> # How to answer
>
> Under 3,500 words in all. For each idea:
>
> 1. **The idea in two sentences**, and the insight that makes it simpler.
> 2. **Everything an author has to know**, as a list. Then what the tool has to contain, and
>    what has to be trusted.
> 3. **T1 with its change, and T3, written out** as an author would write them, and what the
>    tool answers. A line or two for each of T2, T4 and T5.
> 4. **The thirteen points**: how each is met, by number, or that it is given up.
> 5. **What goes away** from P and from Q.
> 6. **The weakest assumption**, and the smallest experiment that could kill the idea within a
>    day, with the number that would kill it.
>
> Then finish with two short answers. Which of your ideas would you try first, and how sure are
> you, from 0 to 100, that it is a real simplification and not the same work somewhere else?
> What is the most tempting simple design that you rejected, and why?
>
> Skip praise and introductions. If you are unsure of something, say so.

The unabridged answer follows.

---

# My own answer to the same brief, written before reading anyone else's

## Idea 1. One question, and everything outside the program is a program

**In two sentences.** There is one kind of claim, `assert`, and one question, "can this assert
fail?". The old version, the plain version, the disk, the other caller and even the processor
are ordinary code that a test function, called a law, puts beside the program.

**Why that is simpler.** All of P's fifteen checkers compare two programs or check a condition
for every input. They became fifteen because each has its own idea of what the second program
is: a rule file, an order file, a simulator in C, a machine model in Python. Write the second
program in the same language and one tool serves them all.

### What an author has to know

1. A small typed language: records, enums, loans that only go down into calls, owned buffers,
   `if`, `match`, `for`, `while`, `return`.
2. `assert`. An index, a sum, a cast, a `match` and two `edit` loans of one array have one built
   in. A failing assert stops the program. Nothing is ever refused for want of a proof.
3. `law`: a function whose arguments may be anything.
4. `old.f`: `f` as of the last commit.
5. The outside is a module, and a build picks the real one or the model.
6. `luck`: an array of numbers that a model reads whenever something may go either way. It is an
   argument like any other, so a failure comes with the luck that caused it.
7. The answers: an input that breaks it, *always* (holds for every input), or *not found*, with
   how much was tried.
8. Three commands: `run`, `ask`, `build`.

Two laws need no author. `f` stops for no input. `f` answers as `old.f` did.

### What the tool has to contain

A front end and a C emitter, one runner (generate, run natively, shrink), one prover (enumerate
if small, otherwise guess from runs and take one arbitrary step), and a library of models: disk,
clock, order of replies, later a processor. My guess is 12,000 to 15,000 lines.

**Proofs never change the program.** Checks stay in the build. Removing two redundant ones gained
under 1% over a whole workload, and more than forty wrong `same`s were found. So a wrong proof can
mislead a reader and can never make a program unsafe.

**Trusted.** For runs: the models of the outside. For *always*: the front end, the step rule and
the solver. It is as strong as Rattle's only after that one step rule and one meaning are
themselves checked by a machine. There is one of each to check and not fifteen.

### T1

    fn apply(edit slots: u32[8], read edits: u32[]) -> u32 {
        var next = slots
        for i in 0..edits.len {
            let at = edits[i] >> 24
            if at >= 8 || next[at] == 0 { return i + 1 }     // the change is `next[at] == 0`
            next[at] = edits[i] & 0xffffff
        }
        slots = next
        return 0
    }

    law all_or_none(slots: u32[8], edits: u32[]) {
        var after = slots
        if apply(edit after, edits) != 0 { assert after == slots }
    }

On saving the change: `apply differs from old: slots [0,..], edits [1]: 0 before, 1 now.
all_or_none: always.` The first is the change that was wanted. A faster version is a second
function with the law `assert fast(..) == apply(..)`. Both real mistakes break one of the two laws.

### T3

The model of the disk is about 100 lines, written once: a cache, a medium and a list of what is not
yet synced. Luck decides whether a write fails, does half, or works and says it failed. A failed
sync may forget what it was asked to save while the cache still shows it. The process may die and
keep the cache, or the power may go and keep any part of the list.

    law survives(luck: u8[]) {
        var disk = Disk(luck)
        create(edit disk)
        var told = 0                               // the newest state somebody was told of
        var tried = 0                              // the newest one that was started
        while disk.more() {                        // the machine stops once in every round
            let n = open(edit disk)
            if n == REFUSED { continue }
            assert told <= n && n <= tried
            told = n                               // whoever opened it has seen n
            tried = n + 1
            if commit(edit disk, tried) == 0 { told = tried }
            disk.stop()
        }
    }

One law covers a failed sync, a crash in recovery, a warm and a cold restart, and a reply that says
"it may have happened". P's order file goes: the order of writes matters only because of what a
crash would show, and this law asks that.

**T2.** `law pieces(text, cuts, rooms) { assert in_pieces(text, cuts, rooms) == at_once(text) }`.
**T4.** The hand-made body is a second function, `sum.arm64`, in instructions or intrinsics. The
tool writes the law and runs the linked code. A proof needs a model of the instructions, which is
again an ordinary function over a register file.
**T5.** A law may hold a table of the nine answers of AND, or call SQLite through the C ABI. Then it
only runs.

### The thirteen

1 yes, nothing is refused. 2 yes. 3 yes, the law against `old`. 4 yes, the law against the plain
one. 5 yes when the prover gets there, otherwise the honest "not found". 6 yes. 7 yes, through the
models, one request at a time (see idea 2). 8 checked, and written by hand (see idea 2). 9 by
running the linked code; a proof about linked bytes is given up at first. 10 yes, since a proof
never blocks. 11 unchanged. 12 the runner counts steps and the highest index read, and an assert may
use both. 13 a caller's law about its supplier is asked again when the supplier changes.

### What goes

`needs`, `gives`, `clean`, `keep`, `down`, `each`, `auto`, `validate`, `scan`, `unroll`, `spread`,
order files, caller laws, pins, plans, `split`, about thirty commands and fourteen checkers. From Q:
the Rust reader, and `never` and `same` as separate questions.

### The weakest assumption, and how to kill it

That one engine without hints reaches *always* often enough and that the models find real mistakes.

- **Strip.** Take every `keep`, `down`, `gives`, `assert` and `clean` out of the database's SQL
  engine and ask whether each function can stop. Dead if under half of the functions that P proves
  get an *always*, or if the median takes more than 10 s.
- **World.** Write the disk and the law above once, then run them on the versions of the commit
  path that had the mistakes the reviewers found. Dead under 6 of 10.

## Idea 2. A function that waits is a value

**In two sentences.** A function that uses the outside, or that hands out one item at a time, is
compiled into a plain record (where it is, and its live variables) and a step. Stopping when the
output is full, a crash, a batch, a cancellation, several requests in flight and moving to new code
are then all just "what happens between two steps".

It adds one word to the language, `wait`. It replaces P's resumable writers, boundaries, batches,
checkpoints, retained state, migration, atomics and jobs. T2 is written as if the array were endless,
so the item that was owed cannot be lost: it is in the record. In T3 the law can stop the machine
between any two steps without a model of threads.

**Weakest assumption.** That the record costs nothing where nothing waits and little where something
does. Dead if T2 made this way is over 1.15 times the hand-written one, or if the transformation
takes more than about 600 lines.

## Idea 3. Only the plain program is source. Fast versions are build products

**In two sentences.** Authors write and read plain code only. An agent in the background writes fast
versions, the tool admits one only after its law against the plain one holds, and it is thrown away
when the plain one changes.

It removes tuning from the language: the optimizer is an agent and the law is its type checker. The
two trials that beat Rust did so because the author wrote less. A layout is shared by many functions
and cannot be swapped one function at a time, so it stays in the source.

**Weakest assumption.** That a changed plain program does not run slowly for long. Dead if a new fast
version costs an agent more than a few minutes, or if more than a third of the wins need a layout.

## The control. No language at all

Rust, a crate with the same models, and the same laws as tests. Any idea above has to beat this one on
the five tasks, or the language is not what helps.

## Which first, and how sure

Idea 1, with the control beside it. 70 of 100 that it is a real simplification. The rest of the
doubt: the prover is still hard work, and somebody has to think of the law.

**The most tempting one I reject:** runs only, no prover. It would have found every mistake we know
of. It gives up "for every input", which is the point of this project.
