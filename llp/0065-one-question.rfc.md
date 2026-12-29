# LLP 0065 — One question about ordinary programs

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Verification, Pilot, Interop
**Author:** Claude (Opus 5.6), at Charlie Cheever's request
**Date:** 2026-12-22
**Related:** [What Laser O and Laser P taught us](0063-laser-o-and-p-lessons.research.md), [Laser Q](0064-laser-q.rfc.md), [Laser P](../../laser-p/llp/0062-laser-p.research.md), [the prototype](../examples/one/README.md), [what came of building it](0065.001-laser-r.research.md)

**Since then:** it has been built as Laser R, and
[LLP 0065.001](0065.001-laser-r.research.md) tells what came of it. R looks like
Laser K now. The samples here keep the older spelling.

## Decision requested

[confirmed] On 2026-12-22 Charlie Cheever asked for "a meaningfully
simpler design that captures everything we are going for in P and Q or
almost does", for the best ideas of the rest of the panel, and said that
if there is more than one, "we can try them all".

[inferred] There were five. **Three of them turned out to be one design,
and that is what I propose.** The other two are to have no new language
at all, and to let agents write the fast code. The design in three
sentences:

> There is one question, *can this `assert` fail?* The old version, the
> plain version, the disk and the processor are ordinary programs that a
> law puts beside yours. A function that waits for the outside is a value,
> so a law can stop it anywhere, drop it, and look inside.

[observed] A [prototype](../examples/one/README.md) of 1,300 lines does
the five tasks that the panel was given. P has 32 commands and at least
fifteen checkers. This has three commands and asks one question.

[inferred] Three things speak against taking it as it is.

1. **It missed the rules that were set for it in advance.** They are
   [below](#the-ideas-and-what-became-of-them), mine and Neon's.
2. **The language has not earned its place yet.** The same store, disk
   and laws in plain Rust catch the same mistakes, about as soon after an
   edit. The language wins in [two places](#is-a-language-needed) only.
3. **Nobody but me has written a program in it.**

### What to decide

1. **Go on with this design, and try it on one real program written twice**,
   once in this language and once in Rust. I recommend it. The storage
   core of our SQL database is about 850 lines of P, and most of the real
   mistakes were in code of that kind.
   [What I would do next](#what-i-would-do-next) has the rules for it.
2. **Whether agents may write fast versions as a trial.** That is the
   fifth idea, and it needs authors. The
   [decision of the same day](0064-laser-q.rfc.md#what-was-decided) is that
   no author trial runs for now, so I have not tried it. What I could
   count without authors [does not speak against it](#most-past-speedups-kept-their-data-layout).
   I would run the first trial before this one.
3. **Whether P and Q wait meanwhile.** Nothing here changes them.

## The design

### One question

A **law** is a function whose arguments may be anything. This is the
first task: a batch of settings is applied all at once or not at all,
and a slot that holds zero is locked.

```text
fn apply(edit slots: u32[8], read edits: u32[]) -> u32 {
    var next = slots
    for i in 0..edits.len {
        let at = edits[i] >> 24
        if at >= 8 || next[at] == 0 { return i + 1 }
        next[at] = edits[i] & 0xffffff
    }
    slots = next
    return 0
}

law all_or_none(slots: u32[8], edits: u32[]) {
    var after = slots
    if apply(edit after, edits) != 0 { assert after == slots }
}
```

The lock is new. This is what the prototype says about the change:

```text
all_or_none: not found in 616645 runs, 1.0 s
apply_as_before: broken at line 3 (4 runs, 0.000 s)
  slots = [0, 0, 0, 0, 0, 0, 0, 0]
  edits = [0]
  result: 0 before, 1 now
all_or_none: always, for arrays up to 4 (0.3 s)
```

There are three answers. **Broken** comes with an input. **Always** says
what it holds for. **Not found** says how much was tried.

Two laws need no author. `apply_as_before` holds a changed function
against its old version. `NAME_never_stops` says that a public function
stops for no input. Those are [Q's two questions](0064-laser-q.rfc.md),
and here they are two asserts. A fast version is a second function with
the law that it equals the plain one.

**Nothing is refused because it could not be proved, and no proof removes
a check.** A wrong proof can mislead a reader. It cannot make a program
unsafe.

### The outside is a program

[`disk.one`](../examples/one/disk.one) is a disk in about 100 lines: what
the cache shows, what the medium holds, and what has not been saved. A
write may be refused, do half, or work and say that it failed. A sync that
fails may forget what it was asked to save while the cache still shows it.
Then the process dies, or the power goes.

All of that is decided by `luck`, an argument like any other. So a
failure is an input, and it can be played again and made shorter. This is
the mistake that P's checker and its crash trial both passed, planted in
a small store:

```text
survives: broken at line 49 (3832 runs, 0.061 s)
    ...
    opened 1
    write 1536, 1600, 1664, 1728             the changed pages
    sync
    write 0                                  the new root
    sync interrupted
    -- the process dies, the cache stays
    write 0                                  opening saves the root again
    write 512                                and blanks the other one
    sync interrupted                         with one sync for both
    -- the power goes
```

Now neither root is whole, and the next opening refuses. I shortened the
start and joined lines. The words on the right are mine.

[inferred] **The answer should name the disk.** The store in the prototype
survives a plain disk and one where a failed sync takes writes back. It
does not survive one that ruins the unit or the page it is writing, one
that skips a write of equal bytes, or one where a saved byte goes bad.
That says what the design relies on, and a reader can judge whether it may.

### A function that waits is a value

`wait v` hands out `v`. The next call goes on after it, with its
arguments lent anew. This is a whole commit:

```text
fn commit(edit root: Root, pages: u8[PAGE][PAGES], dirty: u32, ok: bool) -> Ask {
    var next = root
    next.epoch += 1
    for i in 0..PAGES {
        if (dirty >> i) & 1 == 1 {
            next.homes ^= 1 << i
            next.sums[i] = hash(pages[i])
            wait Ask.Write(page_at(i, next.homes), pages[i])
            if !ok { return Ask.Refused }                       // nobody can see any of this yet
        }
    }
    wait Ask.Sync
    if !ok { return Ask.Refused }
    wait Ask.Write(root_at(next.epoch), pack(next))
    if !ok { return Ask.Unsure }
    wait Ask.Sync
    if !ok { return Ask.Unsure }
    root = next
    return Ask.Done
}
```

The compiler turns it into a record, which says where the function is
and what it still needs, and a step. A crash or a cancellation is
dropping the record. An output that is full is a `wait` in a loop, so
the item that was owed cannot be lost. P has resumable writers,
boundaries, batches, checkpoints and retained state for this.

**A wait may have a name**, and then a law can look inside a story that
stopped there:

```text
wait Ask.Sync as Fenced                 // in the program

match w.job {                           // in the law: what is known at each place
    Fenced => return still && w.job.t != r[0] ^ r[1] && next(w, 0)
    ...
}
```

With that, the prover needs no loop. It takes one arbitrary turn from any
state that the law allows, and the answer holds for histories of every
length. This is where my idea and Astra's meet. Astra asked authors to
write phases and a record by hand, because a proof needs them. The
compiler already makes both.

### The library owns the loop

This is the rest of Astra's idea. A loop whose proof is worth having is
written once, in a library, and proved once.
[`batch.one`](../examples/one/batch.one) applies a batch or nothing, in a
plain way and in a fast way that first checks everything against a small
view of the state. An author says what is special:

```text
use batch as settings with State = u32[8], Item = u32, View = u32,
    allowed = unlocked, put = set, view = locks, look = look
```

The library's law is about **one item**. If it holds, the fast version
equals the plain one for a batch of any length. That step is a
[theorem in Lean](../examples/one/batch.lean). Q
[left this function `open`](0064-laser-q.rfc.md#a-program-and-a-change).
Here the law about one item is settled in 0.1 to 0.2 seconds.

### What an author has to know

- Words, arrays, records and tagged unions. All are values.
- `read` and `edit` lend an array to a call. A loan cannot be stored.
- `if`, `match`, `for`, `while`, `return`, `wait`.
- An index, a sum, a cast and two overlapping `edit` loans are checked
  while the program runs. `+%` wraps.
- `assert` and `law`. `luck`, for a model of the outside.
- `use ... with`, for a library.
- `run`, `ask`, `build`.

### What the tool is

A reader (220 lines), a C emitter with `wait` in it (680), the commands
(170) and a runner in C (230). It proves by trying every case if there
are few, and otherwise by giving the same C to CBMC, which comes with
Kani. [NOT-DOING](../rules/NOT-DOING.md) keeps SMT solvers out of the
product. This only calls one, as an experiment.

[inferred] A tool for real work would be larger. My guess was 12,000 to
15,000 lines and Neon's 15,000 to 20,000. P has about 154,000 with its
tests and experiments.

## What it covers

[inferred] These are the thirteen things that P and Q are for, as the
panel got them.

| What for | How | Shown so far, on small programs |
| --- | --- | --- |
| 1 Writing | Nothing is refused for want of a proof | **No.** Only I have written in it |
| 2 Memory | Values, loans that cannot be stored, checks that stay | In part. There is no allocation yet |
| 3 Edits | The law against the old version | Yes |
| 4 Tuning | The law against the plain version | Yes |
| 5 Rules | Laws, with *always* where it can be had | In part. The way from the text to the prover has no proof |
| 6 Stops | The law that nobody writes | Yes |
| 7 The outside | A model is a program | In part. One request or batch at a time |
| 8 Pieces | `wait` | Yes, but not moving live state to new code |
| 9 The machine | Code by hand is a second function, run after linking | In part |
| 10 Speed of work | A proof never delays a run | **Missed.** 450 ms from edit to answer, and the goal is 100 |
| 11 Neighbors | The C ABI | In part. TypeScript was not tried |
| 12 Cost | Count steps and the highest index read, and assert on them | No |
| 13 Parts | A caller's law is asked again when its supplier changes | No |

### What goes, and what is lost

| Today | Here |
| --- | --- |
| P's `needs`, `gives`, `keep`, `down`, `clean`, `each`, `auto` and the rest | `assert` |
| Order files, caller policies, crash trials, and the checkers for resumable writers, derived writers and histories of calls | A law and a model |
| Boundaries, batches, checkpoints, resumable writers, retained state | `wait` |
| Machine control and its checkers, 54,000 lines | A function by hand in C or assembly, held against the plain one |
| Q's `same` and `never` | Two laws that nobody writes |
| Q's guessing of what a loop keeps true | A library's loop, one turn of a story, or arrays up to a length |

[inferred] Four things are lost, and I would accept each.

1. **Proofs about linked machine code.** Such code is only run.
2. **Proofs for every length of an arbitrary loop.** They come from a
   library or from an invariant that somebody writes.
3. **Finding a missing check before the program runs.** It becomes a stop
   or a broken law.
4. **Removing checks that were proved needless.** On one byte loop the
   checks cost up to 1.8 times against C without them, and
   [the same in Rust](#is-a-language-needed).

## The ideas, and what became of them

The panel's answers are in full in the [reviews](#review). Each came with
a result that should end it, and I had set such rules for mine before I
measured.

| Idea | From | The rule | What happened |
| --- | --- | --- | --- |
| **One question**, and the outside is a program | Opus 70/100, Neon 70/100 | *Always*, without hints, for half of the functions that P proves. Median within 10 s | **Missed.** 51 of 127. Median 1.7 s |
| | | Finds 6 of the 10 real mistakes | **Missed.** [5](#models-find-real-mistakes-though-not-all), one of them in only 4 of 11 searches |
| | | Neon's: a run within 150 ms of an edit, none of 7 real mistakes missed, no wrong proof in 500 mutants | **Missed.** 450 ms, 2 missed, none wrong in 126, and [one found later](#what-is-weak) |
| **A function that waits is a value** | Opus, Neon | At most 1.15 times the time of one by hand, and 600 lines | **Met.** 1.00 to 1.06, and under 100 lines |
| **The library owns the loop** | Astra 76/100 | A commit is proved for one arbitrary turn within a day, with at most 20 lines of invariant, and each of six faults is refused | **Met but for the length.** About a second, all refused, 27 lines |
| **No new language** | Neon, and my control | Neon's: a run within 300 ms, 500 MB, and 75% of 30 functions read and settled within 10 s | **Not settled.** 520 ms on a busy machine, 12 MB, and 5 of 7 proofs within 10 s |
| **Only the plain program is source** | Opus, Neon | Mine: a fast version costs an agent minutes, and at most a third of the wins need another layout. Neon's: 7 of 10 hot functions within 5% of Rust | **Not tried.** It needs authors. The rule about layouts is met: [15 of 93](#most-past-speedups-kept-their-data-layout), 16% |

[inferred] I still propose the first three as one design. The rules it
missed are about how far the prover reaches and which mistakes a model
can see, and I say below what is behind them. But
a rule that is set in advance and then argued away is worth nothing, so
take this as my judgment against the numbers and not as their verdict.

[inferred] All three seats turned down the same tempting design: runs
only, and no prover. It would have found every mistake that this one
found.

## What the trials showed

`python3 -B check.py` in [`examples/one`](../examples/one/README.md) runs
the prototype's claims again in about 15 seconds. The first two trials
below used a private database and programs from saved sessions, so only
their numbers are here.

### Models find real mistakes, though not all

[observed] I wrote one disk and one law in P and ran them, unchanged, on
the versions of real programs that had the mistakes that reviewers and
tests had found.

| Real mistake | Found |
| --- | --- |
| A last sync shared by two steps of recovery | Yes, on a disk where one saved byte goes bad, by 4 of 11 searches of 80 s. See below |
| An acknowledged commit lost after a failed sync | Yes, within 0.02 s |
| Freed pages that were not wiped | No, in 482,000 stops on a plain disk |
| A cached page mask that was trusted | No, in 292,000 stops on a plain disk |
| Two roots in one 16 KiB page | Yes, within 0.6 s |
| A damaged log record taken for a torn one | Yes, after 150 stops, on a disk where a saved byte goes bad |
| A fall back to an old state | Yes, after 205 stops, on a disk that skips a write of equal bytes |
| A warm reopening that shows what a cold one does not | It was only ever a design. A planted one was found |
| A lock held after a cancellation, and a shortcut in a JavaScript engine | Not tried. They are not in P |

[observed] When a sync failed, my disk put back what its cache had shown
before. That copy may never have been saved. Another session noticed this
on 2026-12-22, and says that Btrfs, the system that takes writes back,
returns to what is on the medium. With that rule its own search of the
shared sync went through all 4,186 states and found nothing. LLP 0062.005.004
had said the same of its model and withdrew the shared sync as a
precaution.

[observed] One saved byte that goes bad does tell the two versions apart.
With at most one bad byte in a history and 64 keys in each commit, the
shared sync lost its state in 3 of that session's 4 searches of 80
seconds, and in 1 of my 3 with other seeds. The repaired version held in
all 7. With few keys in a commit, neither lost anything in 4 searches
each. My disk could spoil a byte at every stop. In the searches where the
repaired version lost its state as well, two bytes had gone bad, one in
each copy, and no version survives that. The history I was shown named
only one of the two, and I had blamed torn writes.

[observed] The other session also reports that the repaired version of
the log that takes a damaged record for a torn one fails when a byte goes
bad, because a bit that disappears still looks like a torn write. I could
not check that, because those programs are gone.

[inferred] The two that were not found may not be visible to any caller.
Unwiped pages look like a missing safeguard, and the page mask needs the
caller's own memory to be out of date. I did not prove either.

[observed] The database as it is now survived 139,951 stops on a plain
disk. I planted seven mistakes in it and searched for each three times.
All 21 searches found theirs. For six of the mistakes it took at most 0.2
seconds, and for a last sync shared by two steps 0.3, 0.3 and 13 seconds.
P's own crash trial had found six of the seven. The database does not survive
disks that ruin what they are writing or let a saved byte go bad. Its own
documents leave those out of what it promises.

[observed] LLP 0064 recommends to plant the real mistakes once more and to
see [which disk catches which](../../laser-q/llp/0064-laser-q.rfc.md#what-i-recommend-now).
This is that table. Each cell is one search of 20 to 25 seconds, and
**x** means that the law was broken. (x) took searches of 80 seconds. At
most one byte goes bad in a history.

| Program | Plain | Ruins the unit it writes | Ruins the page around it | Takes failed writes back | Skips a write of equal bytes | A saved byte goes bad |
| --- | --- | --- | --- | --- | --- | --- |
| Loses an acknowledged commit | x | x | x | x | x | x |
| Two roots in one 16 KiB page | | x | x | | x | |
| Shares the last sync | | | | | x | (x) |
| The same, repaired | | | | | x | |
| Takes a damaged record for a torn one | | x | x | | x | x |
| Falls back to an old state | | x | x | | x | x |
| The database now | | x | x | | | x |
| The same without padding around its roots (planted) | | x | x | | x | x |

[inferred] **The kind of disk matters more than the amount of search.** A
plain disk shows one of the five mistakes. The disk that skips equal bytes
shows the fall back, and the database as it is now survives it, so that
one would be a fair test for it. It is no test for the shared sync,
because the repaired version breaks there as well. The test for that one
is a single bad byte, and it takes a longer search.

### Without hints, *always* is reached for two functions in five

[observed] I took every proof clause out of the SQL engine and asked Q's
prover whether each of its 127 functions can stop. It can read 85. For
51 the answer was *never*, for 34 it stayed `open`, and none stops. P
proves all 127, with clauses.

[inferred] So a design without hints gives up more than half of what P
can say for every input. The prototype does not have that prover. Its
*always* is for small arrays, one turn, or a library's loop.

### One turn of a commit can be proved

[observed] This was Astra's test. Two pages with two homes each, two
manifests, and publication by flipping one bit. The prover takes any
state that the invariant allows and any one turn: a step, a failed or
torn write, a dead process, lost power.

| | By hand, [`phases.one`](../examples/one/phases.one) | As a story, [`story.one`](../examples/one/story.one) |
| --- | --- | --- |
| The right one | *Always*, 0.7 to 1.5 s | *Always*, 0.8 to 1.8 s |
| Faults refused by the prover | 7 of 7 | 8 of 8 |
| Faults found by runs | 7 of 7, within 700 runs | 8 of 8, within 900 runs |
| Lines of invariant | 27 | 29 |

[observed] The prover's first four complaints were about my own work and
not about the commit: an invariant that said too little, a state of the
disk that made no sense, a read whose failure nobody looked at, and a
note about what a reader may see that was not reset. No run had shown any
of the last three.

[observed] Leaving out any one of the invariant's 27 conditions makes the
proof fail. [inferred] So it cannot be cut to Astra's 20 lines by leaving
something out. The story itself has 27, so the author writes as much again.
That is a real price, and it buys an answer for every history. It would
be worth it for a commit and not for most code.

### Waiting costs at most 6%

[observed] Line feeds in pieces, 1 MiB in pieces of 4 KiB, with room for
64 or 4,096 positions. Medians of 151 turns, three times over. The ratio
to a record by hand was 1.02 to 1.06 at `-O2` and 1.00 to 1.04 at `-O3`.
The version by hand against itself gave 0.99 to 1.01. My first way to
compile it, jumping back into the middle of the loop, had cost 1.10 to
1.83.

### The laws were too weak in one place

[observed] I changed one token or line at a time in four programs, which
gave 220 mutants. Runs of 0.2 to 1.5 seconds broke 202. In 126 cases the
prover was asked as well, and it never said *always* to one that a run
breaks. No mutant had a loop that never ends, and there
[it is wrong](#what-is-weak).

- **A store that never commits anything passed both of my laws.** They
  said what may not go wrong, and nothing said that anything goes right.
  One line each repaired that. I count the mutants after the repair.
- **A mistake that needs several faults in a row takes seconds to find.**
  Two more mutants go on opening after a write or the last sync has
  failed. Eight searches found them after 0.3 to 12 seconds.
- Of the other 16, fifteen change nothing that a plain disk can show. In
  the last, the store never loads anything, so nobody sees that it is
  wrong.

### Most past speedups kept their data layout

[observed] This is about the fifth idea, where agents write the fast code
and only the plain version is source. A fast version that stores its data
in another way is hard to hold against the plain one. An agent sorted the
[93 speedups](../examples/one/speedups.md) that were kept in the ports to
K and P by what had to change. I checked 16 of them.

| What changed | Speedups | Share |
| --- | ---: | ---: |
| Only the inside of one function | 47 | 51% |
| What a call takes, does or returns | 30 | 32% |
| The layout of data | 15 | 16% |
| The algorithm of the whole component | 1 | 1% |

[observed] With every row that could also count as layout it is 23%. I
had set the limit at a third.

[inferred] So layout does not end the idea, but **a law about one
function would reach only half of these.** For most of the others the law
has to be about the caller. Six, five of the layout rows and the last
one, keep something else between calls and need a law about stored data.

## Is a language needed?

[observed] The [control](../examples/one/rust/) is plain Rust: the same
store, disk and laws, a runner of 102 lines, and Kani for proofs.

| | This language | Rust |
| --- | --- | --- |
| Mistakes planted in the store and found | 9 of 9 | 9 of 9 |
| Longest search for one of them | 0.8 s | 0.1 s |
| From an edit to an answer, median of 20 | 447 ms | 517 ms |
| Lines: the store, the disk | 80, 97 | 72, 86 |
| Lines: a commit with phases by hand, and its proof | 158 | 143 |
| A checked loop over bytes, ns a byte | 0.26 to 0.93 | 0.26 to 0.92 |
| Seven proofs, all settled | 0.3 to 1.8 s | 0.5 to 35 s |
| A story that waits | Yes | `async`, but its arguments cannot be lent anew for each step |
| A law that looks inside it | Yes | No. The phases have to be written by hand |

[inferred] **So the question and the models are what helps, and they do
not need a language.** The language brings two things.

1. **Proofs that are quick enough to wait for.** On the two smallest
   questions Kani was as fast. On the other five it took 4 to 22 times as
   long. Part of that is that Kani also asks about every pointer.
2. **Code that waits and can still be proved**, without writing a state
   machine by hand.

[inferred] Both matter most where the real mistakes were, in code that
talks to a disk. Whether they are worth a compiler is what the next trial
has to say.

## What is weak

- **The way from the text to the prover has no proof.** Most of the wrong
  answers that we found in Q came from misreading programs. Here there is
  one reader and one C text for runs and proofs alike, so a misreading
  that is in both would not show. Q's prototype found a mistake in P's
  compiler because it reads P on its own. Nothing here would do that.
- **The prover has been wrong once.** [observed] For
  `law ends(n: u32) { while n > 5 { } }` it says *always*, right after a
  run has said that it does not end. CBMC takes it for granted that an
  empty loop ends, unless it is told not to. I found that later the same
  day, with the first tests for [Laser R](../../laser-r/r/README.md), which does tell
  it. The prototype stays as it was.
- **A model can be wrong.** The disk is my reading of what disks do.
- **Small languages grow.** Neon called this the weakest assumption of its
  own first idea. This one has no allocation, and a database or a
  JavaScript engine will want more than that.
- **Somebody has to think of the law.** The mutants helped with that.
- **The trials are small, and I made them.** I wrote the programs, the
  mistakes and the control.

## What I would do next

[inferred] **One real program, written twice.** The storage core of the
SQL database, in this language and in plain Rust with the same models. An
agent with fresh eyes writes the Rust one. Both face the same laws, those
of the real mistakes that a store can have, and the current P version.

I would set these rules before starting.

1. The language goes on only if at least a quarter of the laws that reach
   *always* there do not reach it in Rust within ten seconds, or if a
   real mistake is found there and not in Rust.
2. It stops if its tool passes 5,000 lines to carry this one program, or
   if the program runs more than 5% slower than the Rust one.
3. If it stops, keep the disk, the laws and the runner as a Rust library.
   That was Neon's second idea, and it would be the simplest design of all.

[inferred] Two smaller steps would help P now, whatever is decided. Its
crash trial could offer the [disks above](#models-find-real-mistakes-though-not-all)
by name. And a rule that says what may not go wrong should come with one
that says something goes right.

[inferred] A [second panel on Q](../../laser-q/llp/0064-laser-q.rfc.md#what-the-second-panel-said),
on the same day, wants no proofs in P now and would keep them for code
that nobody reads. This design fits that. Runs come first, a proof is
asked for, and what it is best at is a fast version beside a plain one,
or a commit.

## Review

[observed] Neon and Astra got the same message, saw no other answer and
had no access to the repository. I wrote my own answer before either had
replied. All are unabridged.

- [Neon](reviews/0065-one-question.panel-neon.md): three ideas
- [Astra 6.3](reviews/0065-one-question.panel-astra.md): one idea
- [Opus 5.6](reviews/0065-one-question.panel-opus.md): three ideas and a
  control. This is the author's own answer

[observed] **Two statements in the message were wrong.** The warm
reopening was caught in a design and never got into a program. The log
record that was taken for a torn one was a damaged record, not a good
one.

[inferred] Nobody has reviewed this document, the merged design or the
trials. The panel saw only the brief. A second pass should ask first
whether the comparison with Rust is fair.
