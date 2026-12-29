# LLP 0064 — Laser Q

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Verification, Pilot, Interop, Ibex3
**Author:** Claude (Opus 5.6), at Charlie Cheever's request
**Date:** 2026-12-21
**Related:** [What Laser O and Laser P taught us](0063-laser-o-and-p-lessons.research.md), [Laser P](../../laser-p/llp/0062-laser-p.research.md), [Laser O](0057-laser-o.rfc.md), [Behavioral change contracts](0006.003-behavioral-change-contracts.rfc.md), [K evidence for P and Q](0057.000.000-k-evidence-for-p-and-q.research.md), [Does P need a successor to use Q?](../../laser-p-progress/llp/0062.008-p-and-q.research.md), [Five goals](0000.000-fire-goals.principles.md)

## Decision requested

[inferred] **Where this stands on 2026-12-22.** The first stage has been
counted, and a [second panel](#what-the-second-panel-said) has read the
result. All three reviewers advise against building Q as a language or a
tool of its own, and so do I. [What I recommend
now](#what-i-recommend-now) is below, for Charlie Cheever to decide. The
rest is the design as it was, with what has changed since. At their
request another session has also drafted
[a simpler design](0065-one-question.rfc.md) for what P and Q are after.
Nobody has reviewed that one, and I do not judge it here.

[confirmed] Charlie Cheever asked on 2026-12-21 for a Laser Q with the
same goal as P, designed independently. That goal is a synthesis that
prioritizes simplification, transfer between applications and
capabilities that combining discoveries makes possible, with production
unchanged.

[confirmed] The same evening they approved a first step: teach the
prototype P's new records and enums, and take this design to a
[panel](#what-the-panel-said). Both are done.

[inferred] **Laser Q is two questions about ordinary code.**

> *Does every caller still get the same answer?*
> *Can any input make this stop?*

Q runs the program first and answers with an input when it can. If no
run shows a difference, it tries to prove that none exists, for inputs
of every size. If that fails it says so, and the program still builds.
There is no new notation and nothing to annotate. **A proof never
changes what a program does. It changes what you may say about it.**

[inferred] Q rests on three claims. This is where each stands.

1. **Do not refuse a program that works.** In trials the evidence is
   strong. In four days of real work P's refusals
   [cost little](0063-laser-o-and-p-lessons.research.md#what-agents-already-do),
   at most 7% of the active time, and nobody has given authors a P that
   only remarks.
2. **A proof about a change is worth having**, even beside runs that
   look for differences. It can be had for 40% of the
   [real edits](0063-laser-o-and-p-lessons.research.md#what-real-edits-get-wrong)
   that were meant to change nothing. **None of those edits was wrong**,
   so for finding mistakes the proofs had nothing to add. Whether they
   let agents ship faster code that nobody has read, nobody has tested.
3. **Rust is a better place for it than P.** I wrote this design for
   Rust. **The new evidence goes against me.** The prototype reads 85 of
   the 127 functions of our SQL database's SQL engine in P, and 60 of the 2,661
   in our Rust workspace.

### What was decided

[confirmed] On 2026-12-22 Charlie Cheever settled what comes next.

1. **Real edits come first, and no author trial runs for now.** The
   panel had split on this. All three reviewers want a strong comparison
   by runs as the thing to beat, so [stage 1](#1-what-do-real-edits-need)
   builds that and measures it on real edits.
2. **Q starts with typed P and not with Rust.** That also removes a
   conflict. Laser was restarted to [replace Rust](../rules/NOT-DOING.md),
   and Q on Rust keeps Rust's notation and compiler, with the lifetimes
   and macros that the restart ruled out. Rust can follow once rustc has
   a stable way to be asked what a program means. The listings below are
   still in Rust.
3. **Saved agent sessions may be read** for the mistakes in them, and
   **Kani may be installed**.

### What I recommend now

[inferred] This is my own view, after the
[second panel](#what-the-second-panel-said). Charlie Cheever decides.

1. **Do not build Q as a language or a tool of its own**, and put no
   proofs into P now. The comparison by runs is what the count can
   justify, and P has had
   [that](../../laser-p-progress/p/runs/README.md) since December 22.
2. **Give P's crash trial disks with names**, some of them harsher than
   today's. Make it one small step with an end: replay the
   [mistakes that got in](0063-laser-o-and-p-lessons.research.md#which-mistakes-did-get-in),
   and see which ones each disk catches. The harsher disks stay a choice,
   because they also fail programs that are right for the disk they were
   written for.
3. **Keep a second reading of P.** The prototype reads P without P's
   compiler, and that is how it showed that P
   [runs a `fold` once too often](../issues/closed/20261222-p-fold-in-a-branch-runs-once-too-often.md).
   Run both on the same programs and compare. That needs no solver.
4. **Keep the proofs for code that nobody reads**, such as a fast version
   beside a plain one. Judge them by what only they can settle. Do
   nothing more on them until somebody wants to ship such code, and then
   build the small independent checker first.
5. **A compiler for Ibex may be the first such case.** In a
   [small test](0063-laser-o-and-p-lessons.research.md#a-first-use-for-proofs)
   the runs found every bug that is known to matter, and the prover
   showed that most of the right programs are right for every input. So
   put the runs behind that compiler now, and decide about the prover
   once it has something to ship.

[inferred] Steps 2 and 3 are work on P, which other sessions maintain.
Nothing here changes K or production Rust.

## A program and a change

A batch of settings is applied all at once or not at all.

```text
/// Apply a batch of settings. The top byte of each edit is a slot and the
/// rest is its new value. If any slot is out of range, change nothing and
/// return the position of the first bad edit, counting from one.
pub fn apply(edits: &[u32], slots: &mut [u32; 8]) -> usize {
    let mut next = *slots;
    for (i, &edit) in edits.iter().enumerate() {
        let slot = (edit >> 24) as usize;
        if slot >= 8 {
            return i + 1;
        }
        next[slot] = edit & 0xff_ffff;
    }
    *slots = next;
    0
}
```

Someone wants to lose the copy. The obvious way is to write straight
into `slots`. It compiles, stays in bounds and passes a test that
applies good edits. These replies are the prototype's own output.

```text
differs apply: edits = [0, 0x8000000], slots = [1, 0, 0, 0, 0, 0, 0, 0]
        old: 2, nothing changed
        new: 2, slots[0] = 0
```

The second edit is bad, and the first has already gone in. So they look
at every slot number first and then write, in two loops:

```text
same    apply: equal things survive any one step, after split
```

That holds for every batch of every length. Next, the rules change. A
slot that holds zero is locked. The plain version gains one condition,
and the fast one gains the same condition in its first loop:

```text
differs apply: edits = [0, 0], slots = [1, 0, 0, 0, 0, 0, 0, 0]
        old: 2, nothing changed
        new: 0, slots[0] = 0
```

The first edit locks slot 0, so the second should fail. The fast version
looked at the locks too early. A third author keeps one bit per slot
that will be locked by then. That one is right, and Q cannot tell:

```text
open    apply: 600 runs agree, but the loops do not line up
```

[inferred] Every one of these builds and runs. Nobody was asked for an
invariant, and nobody was told to rewrite code that works. I wrote all
the versions myself to show the replies. They are in
[examples/q/tour](../examples/q/tour/tour.rs).

[observed] Look at what the last two reports compared. They set one new
version against another. Set against the old `apply`, all three locked
versions part from it on the same input and in the same way:
`edits = [0]`, where the old one returns 0 and each new one 1.
**When a rule changes, the old program cannot tell a right version from
a wrong one.** Somebody has to write the new rule twice.

## What an author writes

[inferred] Typed P or Rust, with three conventions about where files go.
None is required.

| Folder | What it holds | What Q asks |
| --- | --- | --- |
| `src` | What ships | Is it the same as on `main`? |
| `plain` | The same functions, written to be read | Does `src` agree with it? |
| `laws` | Functions returning `bool` | Do they say yes for every input? |

A law is an ordinary function that calls the code it is about. It holds
if it says yes to every input. One that stops has not said yes. What it
does to its arguments on the way does not matter.

```text
/// A batch that is refused changes nothing.
pub fn refused_changes_nothing(edits: &[u32], slots: &[u32; 8]) -> bool {
    let mut after = *slots;
    if apply(edits, &mut after) == 0 {
        return true;
    }
    for k in 0..8 {
        if after[k] != slots[k] {
            return false;
        }
    }
    true
}
```

[observed] The prototype proves this law of the plain version, and that
no input makes it stop. The two-loop version inherits both, because it
is the `same`. Asked about that version alone, the prototype says
`open`. It finds the input that breaks the law in the in-place version.

[inferred] Tests stay where they are. Their inputs are the first ones
Q runs. A promise about the input is an `assert!` at the top of the
function. It is code like any other, so adding one that turns callers
away is a difference. A law that no small change to the program can
break is reported as saying nothing.

[inferred] The best use of `plain` may be code that already exists.
Exact3 ships shortcuts in its line-break rules. With the
[plain rules](../examples/q/lines/plain.rs) beside them, Q shows that
the shortcuts change nothing, in about a second and for a text of any
length.

## What a save says

[inferred] On each save Q runs the examples and looks at every function
whose meaning could have moved. The report is about behavior.

- **`same`**: every caller gets the same answers. That covers what is
  returned, what it finds in memory it lent, what was asked of the
  outside world, and whether the program stops. Nobody has to read the
  diff to find out.
- **`differs`**: the shortest input, the old answer and the new one. If
  you meant it, keep it. It becomes an example. If you did not, you
  have a failing test.
- **`open`**: the reason, and what would help. Usually that is an
  example with an unusual value in it.

[inferred] A caller that catches a panic can look at what was left
behind, so that has to count as well, unless the build aborts.
[observed] We have both kinds. Ibex's release builds abort, and Laser's
[C embedding](../targets/ibex_embed_c/Cargo.toml) catches panics at
every export. The prototype assumes that a panic ends the program.

[inferred] No reply says that a loop ends. Two versions that both run
forever are the `same`. Running out of stack or memory is not covered
either.

[inferred] `same` says nothing about time or memory. O4 proved a scanner
correct that made a real program 54 times slower. Q runs both versions
anyway, so it reports how long each took and what each allocated. That
is a measurement and not a promise.

[inferred] A change that is meant to do one thing can say so with a
function `changed(..) -> bool` that names the inputs it covers. Q then
asks for `same` everywhere else. For the inputs it names, only a second
version of the new rule can say what is right. The prototype does not do
this yet.

[inferred] **What ships when a fast version is `open`?** I suggest the
plain one, until someone signs for the fast one. The report names every
signature. Without a plain version, `open` ships like any Rust program
does today. This is a policy, and a person should choose it.

### Which caller?

[observed] In the real rewrite of our SQL database's SQL engine, five functions
gave a different answer. All five are private, and nothing outside can
tell. Three differ only on
arguments that an earlier check turns away, such as a sum of two texts.
Two return the same error for a damaged row and leave something else
behind in a buffer, which every caller then drops. 2,500 random SQL
expressions showed no difference, and neither did the 40,357 calls that
the author compared.

[inferred] So the question belongs at the boundary, to functions that
something outside can call. A proof about a private function is a step
on the way there. One that differs is worth a report only if a function
that calls it cannot be settled without it. The prototype does not know
this yet, and reports all five.

[observed] Other functions are called again and again on pieces of a
longer text, with little room for their answers. One call's reply is
then not enough. In a line-feed scanner of Ibex, 67,920 single omissions
were tried. [19,407 of them](0057.000.000-k-evidence-for-p-and-q.research.md#checking-each-retry-in-ibex)
changed only the positions written, while every other field agreed.
Another 130 changed only how much was consumed, and 113 of those lost an
event at the next refill. In Bun, an obligation that was
[paid twice](0057.000.000-k-evidence-for-p-and-q.research.md#a-blocked-line-feed-in-bun)
showed on the fourth call and not before.

[inferred] For these, the answer is every word of every call, in order:
what was written, how much was taken, and what the reader has at the
end. One more call after the last piece belongs to it. An ordinary
function that plays the caller says how the pieces are passed. It sits
with the laws.

[observed] The prototype [tries this](../examples/q/again.py) with three
callers. A place that is never written is `differs` to a caller that
sees everything, and `same` to one that looks only at what was read.
Renumbering the scanner's saved state is `same` to all three, for any
text, any number of calls and any room in each. Exact3's line breaker in
two calls is `same` as in one if the first sees two words past its end,
wherever the text is cut. With one word, `[37, 35 | 27, 34]` gets a wrong
break, whichever of two equal versions is called.

## Two questions, many uses

[inferred] The programs vary. The question does not.

| You want to know | Compare | Tried |
| --- | --- | --- |
| Did a refactoring change anything? | before and after | yes |
| Is the fast version right? | plain and fast | yes |
| Does a rule always hold? | the law, and the same law saying yes | yes |
| Can it panic? | the program and its own checks | yes |
| Is the port right? | the old language and the new | yes, P and Rust |
| Can it stop and go on later? | one long run and several short ones | yes |
| Did the merge do something new? | the merge and each branch | by running only |
| Do two readings of the brief agree? | two authors' versions | in part |
| Does recovery find the right state? | the recovered state and the live one | no |
| Can a secret be seen? | two runs that differ in the secret | no |

[inferred] This is the simplification I would claim. P has three
commands that compare two programs, each for its own kind of program,
and a separate checker for several of the other rows.

[inferred] What is proved of one version holds for every version that is
the `same`. One plain version with its laws can carry many fast ones.
One reviewer thinks that this may be the best economic case for proof.

## How it decides

[inferred] Q tries the cheap things first. It stops at the first one
that settles the matter.

**1. Run both.** Inputs come from the examples, from what callers really
passed while those ran, from the numbers that appear in the code, and at
random. In my tests this found almost every wrong change. It also feeds
the next step, whose guesses come from runs. With real arguments the
prototype proved 67 functions of that rewrite, and 33 without.

**2. Take one step.** Line the two loops up. Guess that whatever was
always equal during the runs stays equal. Then let the solver pick
*any* state in which the guesses hold and *any* next element. If one
turn can break a guess, drop the guess and start over. What is left
holds after every turn, so it holds for every length.

```text
old:   state s  --x-->  s'        both leave with the same answer,
new:   state t  --x-->  t'        or both go on and the guesses still hold
```

The guesses are small: two things are equal, a table's first `n` cells
are equal, `x <= y`, `x + y == z`, a value stays below a limit, a value
equals something the other program computes. Nobody writes them.

**3. Try a recipe.** Some programs are the same but their loops do not
line up. A recipe turns one into a shape that does. `split` turns "work
on a copy, then copy back" into "check everything, then act". It
applies only when checking does not read what acting writes. That is
exactly what the locked version breaks. `carry` keeps a table between
turns where the program rebuilt it. Q tries them all. Authors never
name one.

**4. Say `open`.**

[observed] Twelve small [Lean theorems](../examples/q/Q.lean) state why
one step and the recipes are enough. The prototype's Python has not
been proved to follow them.

[inferred] Where the answer is mostly `open` today: multiplication,
early stops once the answer is known, fusing two loops, running
backwards, and summaries such as a bit per slot. Each could be a new
recipe or a new kind of guess. That is the engine's work. It is never
the author's.

## Where the meaning comes from

[inferred] **Q must take a program's meaning from the compiler that
builds it, after every name has been resolved.** This is the most
expensive lesson from the prototype. It read rustc's intermediate form
as text, and about 25 wrong `same`s followed. Nearly all came from
working out from a name what rustc already knew. An overridden constant
was read as the default. A user's `clone` was taken for the library's.
A one-byte enum overflowed, and the reader thought it was eight bytes
wide.

[observed] P was easier, and I still got it wrong. Its own front end
turns records, enums and signed words into plain P, which has few kinds
of steps. I had misread four of them, such as `&&`, which works out both
sides. Three led to a wrong `same`. Nothing noticed until I ran
[P's own engine](../examples/q/engine.py) beside the reader.

[inferred] **So a reader is held to the compiler for as long as it
exists**, on random programs and on every example that authors keep. For
Rust the engine asks rustc for:

- which body each call runs, with its type arguments;
- the number and width of each enum variant;
- what runs when a value is dropped;
- the value of each constant, for this target and these flags.

[inferred] The flags are part of the question, and so is what a panic
does. Q fixes one profile and keeps overflow checks on in every build,
so an answer about the development build is an answer about the
release. K's trial of removing
two redundant checks from a loop gained
[3% on prepared input and under 1% overall](../examples/rattle/assessment.md).
Q could remove checks it has proved. I would leave that alone at
first. Today a wrong proof costs a wrong claim, and then it would cost
memory safety.

[observed] rustc's interface for this,
[`rustc_public`](https://goals.rust-lang.org/2026/rustc-public.html), is
still nightly-only. A 2026 project goal is to publish it. Until then Q
would pin one compiler version, as the prototype does with 1.97.0.

### What it does not understand

[inferred] Some calls lead to code that Q cannot read. If the edit left
those calls alone, Q can still compare what surrounds them. It looks at
each body the call can reach and decides which of two kinds it is.

- **A function of its arguments.** The same arguments give the same
  result. Whatever the arguments lead to counts as an argument, and
  whatever the call may write counts as a result.
- **An effect.** This is any call that can reach a static that changes,
  a lock, a clock, unsafe code or the outside world, and any call whose
  body Q cannot see. Both versions must make the same effects with the same
  arguments, in the same order and equally often. **Each reply is a new
  unknown**, and it is the same one for both versions. Two reads of a
  device are two unknowns, so returning the first is not the same as
  returning the second.

[inferred] Much of Rust's library is unsafe code inside, so `Vec::push`
would count as an effect. A short list says which library calls depend
only on their arguments. That list has to be trusted.

[inferred] A black box may stop the program. `never` then covers the
code around it, and lists the boxes. **What was asked for before a stop
counts too.** So a call that can stop may not move past a write. On the
input that stops it, only one of the two versions has written. The
prototype keeps to this for P's requests.

[inferred] A `differs` that rests on replies must be one that a model of
the device can produce. Without a model it is `open`.

[inferred] **Black boxes matter more than anything else for reach.**
The prototype reads 60 of 2,661 functions in Laser's workspace, because
of the types of their data. In our SQL database's typed P it reads 85 of 127,
and the other 42 all reach the disk. It has black boxes only for
division and for P's requests for memory. Threads, floating point,
unsafe code and recursion are outside it altogether.

[observed] The edits look kinder than the functions. I scanned up to
400 recent commits in each of Laser, Ibex and Ibex2. Where a function
kept its header, the median edit changed 5 to 7 lines out of 29 to 71.
Between 26% and 37% of those edits touched only plain lines, with no
strings, closures, macros, growable storage or generics.

## Effects, memory and batches

[inferred] Effects go through *ports*, which are ordinary traits. What
may be done only once is a value that can be moved and never copied.
Rust already enforces that.

```text
log.reserve(record)   // a Space, or the record back when there is no room
space.write()         // a Wrote
hold.look()           // where it is, or the space back

pub enum Wrote<'a, D> {
    Done(usize),
    Refused(Space<'a, D>),   // nothing happened, and here is your space back
    Unsure(Hold<'a, D>),     // it may have happened, and only looking will tell
}
```

[observed] The easy mistake is to write again after `Unsure`. In the
[full example](../examples/q/tour/save.rs) that does not compile. The
space holds the record and the log it came from. So there is nothing
left to write again, in this space or a new one (E0382), and no other
log to ask. An author may hold several spaces at once, which my first
listing did not allow. A reviewer noticed.

[observed] **Looking does not settle it on every disk.** A reviewer
noticed that too. After a failed sync a record may be readable and still
be gone after a crash. On a [simulated disk with a cache](../examples/q/tour/tour.rs),
`save` says that the record is in and a crash then loses it, for 6 of 16
pairs of replies. So a device may answer `look` only if it knows what a
crash would leave. If it does not, the answer is still `Unsure`.

[observed] Types cannot stop someone from making a second record with
the same contents. A model of the disk that tries every reply finds that
one saved twice. It also shows that `save` stores its record once or
gives it back, and that two spaces written in either order store both.

[inferred] What Q adds to Rust here:

- The requests a function makes are part of its answer, in order and as
  often as it makes them. A write and then a sync is not a sync and
  then a write.
- Requests may trade places only inside a batch. A batch is handed over
  at once, and the device may do any part of it in any order. The model
  therefore tries every order of the replies, and a crash that leaves
  any part of it done. Two separate writes never trade places, even to
  different blocks, because a crash between them would show it.
- A ticket that is dropped without being used is reported. Rust lets
  it go quietly.
- Crash trials come from two functions, as
  P has shown:
  one that takes steps and one that says what the state is.

[inferred] Memory is a port too. A function that may allocate takes a
`Space`. Any other allocation is reported, never forbidden.

[observed] This part is the least tested. The prototype has one example
of it, and P has real applications. P's order contracts also check
every path through the code. A model checks the replies and sizes it
is given.

## Speed, builds and machine code

[inferred] **Run-time speed.** Q gets ahead of Rust only if trying a
faster version becomes so cheap that authors try many. `same` is the
price of a try. I expect most gains from layout and algorithms, as in
[every earlier trial](0063-laser-o-and-p-lessons.research.md#speed-came-from-the-algorithm-and-the-layout).

[inferred] **Machine code.** A fast version may use intrinsics or
chosen instructions. Its plain twin says what it means. The solver needs
a model of each instruction used, which the prototype lacks. P checks
the linked words of installed functions. I would keep that as one more
rung for the few that need it, and not build another.

[inferred] **Builds.** Proof is never on the path from a save to a
running program. That path still has to be fast. P's
[edit loop](../../laser-p-progress/p/edit_loop/README.md) checks an edit
in 1.3 ms and runs it from a new image in 127. Nothing in Q makes rustc
fast, so Rust would need a tier of its own that patches running code.
Every full build then runs the same inputs through both, and where they
disagree the compiler wins.

### Against today's goals

| [Goal](0000.000-fire-goals.principles.md#laser-k-objectives) | Q on P | Q on Rust |
| --- | --- | --- |
| Faster to write and change | A tie on a first version, if refusals were the whole gap. It has to win on changes. **Untested** | The same |
| Builds faster than Rust | P's edit loop | Not by itself |
| Beats optimized Rust | [Close on one large map](0063-laser-o-and-p-lessons.research.md#speed-came-from-the-algorithm-and-the-layout), and no win yet | Equal at the start |
| Control down to the instruction | P's | What Rust has, which is less |
| Cheap to prove correct | This is what Q is for | The same, once it can read more |
| Works with TypeScript | As P does in its Bun trials | As our Rust does through Ibex3 |

[inferred] Q does not cover this table alone. It is a bet on the first
and fifth rows.

## How long an answer lasts

[inferred] An answer records everything it read: the resolved steps of
both functions and of whatever they call, the compiler, the flags and
the version of Q. It holds until one of these changes. A black box
counts by its compiled body, so that a new library asks again.

[inferred] A change to Q itself throws every answer away. Most come
back from the runs and the first step. The slow ones can be replayed
from their saved guesses, which skips the search.

## What you have to trust

| | Prototype | Q |
| --- | --- | --- |
| rustc, LLVM, the machine | trusted | trusted |
| Reading Rust | about 1,200 lines that work out names from text | rustc's own answers, plus a small translation |
| Reading P | P's front end and 900 lines, held to P's engine | P's own checked lowering |
| What the library does | 134 stand-ins, each tested against it | the library's own steps, and a short list |
| The guesses | not trusted, since each is checked | the same |
| Checking one step | the engine that also does the search | a separate, small checker |
| The solver saying "impossible" | trusted | its proof is checked |
| Recipes | theorems in Lean, conditions in Python | conditions checked by the small checker |
| `differs` | replayed by a separate interpreter | replayed in both compiled programs |

[inferred] I would build that small checker first and keep it small. It
takes the final guesses and asks three things. Do they hold at the
start? Does every turn keep them? Does every way out give the same
answer? The prototype asks the same three.

[inferred] Then keep attacking. Three kinds of attack earned their
place. Hide every run that shows a change, and see whether the proof
notices. Take out a condition, and see whether its trap slips by. Ask
someone other than the author to look. My own random programs found
almost nothing that Astra 6.3 and slow rereading did.

## What the P user asked for

[observed] Someone who built our SQL database in P gave seven
[priorities](0063-laser-o-and-p-lessons.research.md#what-a-user-of-p-asked-for).
P has since built the first four: records, tagged unions, signed
integers and slices. That is close to a description of Rust, and was the
point where I stopped sketching a notation of my own. Q adds to the
rest, in either language.

| Priority | With Q |
| --- | --- |
| 5. Inferred bounds | Never needed to build. `never` needs them, and Q finds them or says `open` |
| 6. Incremental builds and proofs | Answers are kept until something they read changes. Proof never delays a run |
| 7. Batched and async I/O | Several tickets at once, with a model that tries every order |

[inferred] What the same person liked must survive: memory that is
handed over, checked offsets, contracts on the order of writes, and
examples beside functions. On P all of it stays. On Rust, order
contracts would become tickets and a model, which I expect to be
**weaker** until stage 5 shows otherwise.

[observed] The user guessed that the first five features would make a
lot of our SQL database's code disappear. The SQL engine lost 7% of its lines
and 45% of its handwritten subscripts. [Stage 6](#6-does-it-transfer)
asks what Rust would do with it.

## What combining these makes possible

[inferred] None of these exists yet. Each follows from having one cheap
answer to one question.

1. **Let two agents read the brief.** Each writes the function on its
   own. Their shortest disagreement is a question for the customer,
   asked before anyone picks a side, and the answer becomes a test.
   This needs no proof at all, and works in any language. It also
   catches a wrong first version, which `same` would preserve. Two of
   three reviewers call it the most undersold idea here. It would not
   have helped in P's trials: across
   [347 pairs](0063-laser-o-and-p-lessons.research.md#what-it-settled)
   of answers to one brief, none disagreed. Those briefs were exact.
   Try it on a vaguer one, with two different models.
2. **Review the change in behavior.** "For a batch with a bad slot, the
   answer went from *nothing changed* to *slot 0 changed*. All else is
   the same." The [goals](0000.000-fire-goals.principles.md#1-extremely-agent-native)
   say that people review tests, contracts and reports, and never code.
   This is such a report.
3. **Let anyone optimize.** An agent can try faster versions all night.
   Only those that are `same` reach you, and each keeps every law of the
   plain one.
4. **Catch merges that are wrong but clean.** Two branches each kept a
   rule about idle bytes. Their text merged without conflict. On
   [174 of 511 inputs](../examples/q/replay.txt) the merge did something
   neither branch did.
5. **Swap code while it runs.** What survives one step is a map from
   the old loop's state to the new one's. That is what a running
   program needs to change versions halfway through.

## What goes away, and what is lost

[inferred] **On P**, authors no longer need proof hints, or to know
which of several commands compares which kind of program. The project
can drop the checkers that each compare one shape. It keeps P's front
end, compiler and guide.

[inferred] **On Rust**, the notation, the loan rules and the guide would
go too. So would things that P has and Q would not: a compiler of its
own, checks on installed machine words, budgets such as how many bytes a
scanner may read past its answer, the order of effects on every path,
and a database written in it.

## Alternatives

| Alternative | For | Against |
| --- | --- | --- |
| **Typed P that only remarks, with Q's two questions** | The prototype reads two in three real edits, and proved 40% of those meant to change nothing. Order contracts, budgets and checked machine words stay. Without its refusals, P tied Rust on the [trial](0063-laser-o-and-p-lessons.research.md#right-programs-were-refused) where I could take them out | Keeps a compiler, verifiers and a guide alive, and each feature adds a trusted translation. No help for the Rust we have. No author has used it. On real edits neither refusals nor wrong rewrites cost much |
| **Runs only**, compiled, guided by coverage | Cheap, works on any program in either language, found nearly every wrong change here. Measures time and memory as well | Cannot say `same` |
| **P as it is** | Built already. A large ordered map took 17 to 31% less time than Rust to insert and look up, though not by P's own rule for a win | Refuses programs that work. Its proofs do not say whether a rewrite is the same |
| **Bounded checking of Rust**, such as Kani | Mature, exact, and takes types that my reader cannot. Q could write the harness, which I first held against it. It settled [25 of 25](0063-laser-o-and-p-lessons.research.md#what-each-tool-said) ordinary edits, up to 4 elements. Four of them are `open` here | Says nothing past that size. CBMC, which Kani uses, settled 51 of the 210 real edits in P's own C |
| **Annotated Rust**, such as Verus or Creusot | Mature. Proves deep properties of data structures | The author writes the proof, and a right program can be refused. Refusals are what P's authors lost their time to |

[inferred] **The first two rows are the ones to beat.** I had recommended
the second first, and then the first. After stage 1 I recommend only the
second, as a part of P. The first needs a reason that the count did not
give. Codex is trying a small form of it, with
[a rule of its own for stopping](../../laser-p-progress/llp/0062.008.000-check-a-change.rfc.md).

[inferred] A reader for K is possible too. K's own checked lowering
would give it firmer ground than mine.

### What happens to a check that P cannot prove?

[inferred] If a refusal becomes a remark, the check stays in the program
and stops it, as in Rust. The report lists each one and what it cost. So
memory stays safe, and P's speed has to be measured again wherever such
checks are left. Rules about the order of writes stay errors. They
caught all 26 [planted commit faults](0063-laser-o-and-p-lessons.research.md#wrong-programs-passed),
and nothing at run time would make up for them.

## Stages

[inferred] Each stage has a result that ends the work. The numbers are
my suggestions. Fix them before a stage starts.

**One rule stands above the rest.** A wrong `same` or `never` stops the
stage it turns up in, whatever the other numbers say. Work resumes once
the cause is repaired and a fresh hidden set, made by someone else,
finds no more.

### 1. What do real edits need?

No trial and no new language. Two things to build, and one to count.

- **A strong comparison by runs**, for typed P and for Rust. It compiles
  both versions and starts from the examples, from what callers really
  pass and from the numbers in the code. It steers towards branches it
  has not reached, shrinks what it finds, and reports what each version
  cost.
- **A sample of real edits**, picked by date and never by shape, from
  our SQL database, Laser, Ibex and Exact3. Finished work hides mistakes: four
  commits to our SQL database held none that a user could see. So the sample
  needs what agents had before they fixed it, from repair commits and
  from saved sessions.

Then count over **all** of them, also those that nothing can read.

| | Go on with proofs | Stop | Found, in P |
| --- | ---: | ---: | --- |
| Wrong edits that the runs miss | over 10% | under 5% | no such share, because no edit was wrong |
| Edits meant to change nothing that are proved `same` | 40% | under 20% | 40%, 84 of 210 |

Going on takes both rows. If the runs miss almost nothing, proofs do not
earn a place in finding mistakes. They could still earn one in stage 4,
where a claim about every input lets somebody ship a faster version that
nobody has read.

Try [Kani](#alternatives) on the same edits, with harnesses that Q
writes. What it settles, nobody has to build.

#### What stage 1 says

[observed] It was counted on 2026-12-22 for P, by
[rules](../examples/q/real/RULES.md) that were fixed first.
[The research](0063-laser-o-and-p-lessons.research.md#what-real-edits-get-wrong)
has the sample, the answers of each tool and the limits. Rust was left
out, because Q starts with P.

- **No edit that was meant to change nothing was wrong**, out of 210. The
  sample allows for 1.7% of edits at most, or 4.6% of commands (95%).
- **84 of them are proved `same`.** That is 40%, exactly the threshold,
  with an interval from 33 to 47%.
- **No wrong `same` turned up.** The runs disagreed with one, and there
  P's compiler was wrong. For two others the difference was in another
  function of the same edit.
- **The runs showed a difference in 24 of 36 edits that were meant to
  change something.** Eleven of the other 12 have
  [a reason not to show one](0063-laser-o-and-p-lessons.research.md#what-each-tool-said),
  and one cannot be read.
- **Twelve mistakes did get into programs.** Comparing versions would have
  found none of them.

[inferred] Going on takes both rows, and the first is empty. No tool that
compares versions can find a mistake that is not there. So the proofs do
not go on for finding mistakes. A sample of weaker agents, or of larger
rewrites, could still say something else.

[observed] **The rule itself was weak.** Astra 6.3 showed that it could
let through a prover that finds nothing. Suppose the runs miss 11 of 100
wrong edits, all in code that reaches the disk, and the prover cannot
read that code but proves 40% of the right ones. Both rows would say go
on. What counts is the mistakes that *only* the proofs find, with the
same computing time. I asked that afterwards with
[planted mistakes](0063-laser-o-and-p-lessons.research.md#would-the-runs-have-noticed-a-mistake).
Ten seconds of runs missed 6 of 257, and the prover can read none of the
six.

### 2. Do proofs help authors?

[inferred] Stage 1 gives no reason to start this one. I keep it for the
day that something does.

Two groups of fresh authors work in the language that stage 1 favors.
Both have the same tests and the same comparison by runs. One also sees
what is proved, and what is `open` and why.

- **Tasks** come from the sample of stage 1, chosen before the prover
  has seen them. Some right answers will stay `open`, as in real work.
- **A proof arrives when it is done**, not before. How it does when it is
  ready beforehand is worth knowing. Report that apart. It never counts
  as a win.
- **A change of rule** gives both groups the same second version, written
  by someone who has seen only the brief. Or both pay for one.
- **Many tasks, few authors on each**, paired by task. To see an error
  rate of 10% cut in half takes about 430 separate decisions in each
  group.
- **Fixed beforehand**: the smallest gain that matters, how much worse
  still counts as no worse, and when to look a second time.

Report wrong changes that were let in apart from right ones that were
sent back, and record what authors did with a proof once they had it.

**Go on** if the proofs save wrong decisions or time by the margin that
was fixed. **Stop** if the interval leaves such a gain out. If it holds
both a gain and nothing, the answer is *not known*. That can end the
spending. It does not show that proofs are useless.

The same kind of trial can ask whether P's refusals should become
remarks: P as it is against [P that only remarks](#what-happens-to-a-check-that-p-cannot-prove).

[inferred] **Here the panel's split remains.** Astra 6.3 would run one
trial with five groups: Rust and remarking P, each with and without
proofs, and P as it is. Then the winner has also beaten what we have. I
prefer two small trials. Rust and P need not be weighed by authors if
stage 1 shows where the edits can be settled.

### 3. Does it reach real edits quickly?

Build the engine in Rust, with black boxes and the small checker. It
reads P's checked core, or rustc's resolved form if Rust leads. Try it
on a new sample, picked as in stage 1 and set aside before the work
starts. Count over all of it.

| | Go on | Stop |
| --- | ---: | ---: |
| Edits that get `same` or `differs` within 100 ms once warm | 40% | under 20% |
| Edits meant to change nothing that are proved `same` | 50% | under 20% |

To go on takes both. Either one is enough to stop, because differences
alone can be had from runs. Anything else means keeping it for the kinds
of code where it works, and not going further. Before going on it must
also give no wrong `same` on 10,000 hidden changes from a generator that
someone else writes.

### 4. Does it make code faster?

[inferred] The panel calls this the best case for proofs, and stage 1 did
not test it. Someone reviews one plain version. Agents then write many
fast ones. Runs and timings discard most of them, and a proof is spent
only on those that are left. Before that, build the small checker for
the proofs, and have others attack it.

Pairs of authors tune the same code for a fixed time, with and without
Q. Compare what they ship against matched and shipping Rust, with the
timing rules in [CLAUDE.md](../CLAUDE.md). Use Exact3's line breaking,
for which this experiment has a plain version. Count the wrong versions
that pass the runs and fail the proof, and the right ones that are
proved.

**Stop** if the interval for their gain includes zero.

### 5. Is it safe with effects?

P has its order contracts, and keeps them. This stage is for Rust, if
Rust comes next: our SQL database's log with tickets and a model, under P's
simulated device. Plant the 26 commit faults and the nine changes of
behavior that P's trials used.

**Continue** only if Q catches all 35 and passes the right versions.
P's order contracts and its later
rule for callers
do that between them. Otherwise bring those contracts over as they are.

### 6. Does it transfer?

Take an application that nothing here was built on, and let its own
authors use the tool. If Rust comes next, also write our SQL database's SQL
engine in ordinary Rust, with the same API and file format. Judge it
with P's own comparison
and SQLite, and plant the same faults in both engines. The pager is the
control, because P's user found it natural.

**Adopt** Q if fewer faults escape than without it or as many, authors
need no more time, and no workload runs slower beyond the noise.
**Stop** if any of these clearly fails, or if Q needs a single trusted
line that only this application uses. Report the lines of code, and
decide nothing by them.

## Approvals this would need

- **Stage 1** had what it needed: Kani, and leave to read saved sessions
  for the mistakes in them.
- **Disks for the crash trial** are work on P. Other people maintain it,
  and some programs that pass today would fail on a harsher disk.
- **Stage 2** needs a P that remarks instead of refusing. Other people
  are working on P. It also needs a budget for authors.
- **Stage 3** needs a solver. "SMT solver integration" is on the list of
  things not being built in [the scope fence](../rules/NOT-DOING.md),
  and a person has to change that. The prototype borrows the CaDiCaL
  that ships with K's Lean toolchain, one process for each question.
- **Reading Rust** needs rustc's unstable interface, so a pinned
  compiler.
- **The fast edit tier** needs an emitter. The fence allows one only if
  cached Clang at `-O0` with `lld` misses 150 ms. P has one already. For
  Rust, try rustc's Cranelift backend before asking.

## What could sink it

1. **No visible benefit.** This is what stage 1 found. Runs had found as
   many wrong changes in
   [my trial](0063-laser-o-and-p-lessons.research.md#the-cheap-rival)
   and in [October's](0006.003-behavioral-change-contracts.rfc.md). In
   210 real edits there was nothing wrong to find. A proof then says only
   what was true anyway. Of 257 mistakes that I planted in such edits, no
   proof found one that the runs had missed.
2. **Reach.** The P that I measured is one application, and the reader
   was built with it in view. Stage 1 adds a little: 12 of 24 edits in
   Bun, `batch_io` and `jobs` were proved, and none of 7 in `store`,
   `file` and `checkpoint`. On Rust, data types stop it. If black boxes
   do not help, Q is a tool for kernels and parsers there.
3. **Another wrong `same`.** More than forty have been found so far, the
   latest three when I first asked P's own engine. Expect more.
4. **Too many `open`s.** Then people learn to ignore the tool. Of the
   real edits one in four is `open`, and one in three is not read.
5. **A wrong first version.** `same` preserves mistakes. Laws, plain
   versions and a second reading of the brief help only if someone
   writes them.
6. **A language that moves.** P changes daily, and each rustc upgrade
   reopens the reading.

## Open questions

- Should `open` block a release, or only be signed for?
- How many authors is stage 2 worth?
- Is a plain version worth writing where none exists? An agent can write
  one. Then who checks that?
- `never` does not say that a loop ends. Is that enough for a server?
- Which edits do our agents get wrong? Not the ones that should change
  nothing, says stage 1. Does that hold for weaker agents, for other
  applications and for a rewrite that takes days?
- What could find a mistake in a recovery before a reviewer does? The
  [answer depends on the disk](0063-laser-o-and-p-lessons.research.md#the-mistake-that-passed-the-crash-trial).
  Which disks should a P program have to survive?

## Review

### What the second panel said

[observed] On 2026-12-22 the same three models were asked what to do with
Q after stage 1. They read this design, the research, and the rules and
numbers of the count. My recommendation was left out of what they got.
None of them saw another's answer. The Opus seat counts least, because
that model wrote the design, made the count and wrote this summary.

| | What it would do | How sure |
| --- | --- | ---: |
| [Neon](reviews/0064-laser-q.panel2-neon.md) | Stop Q as a thing of its own and keep the prover out of P. Give the crash trial named disks at once, compare at the boundary of a program, and try a P that only remarks | 75 |
| [Astra 6.3](reviews/0064-laser-q.panel2-astra.md) | Keep the runs in P and work on failures next. Keep the prototype for an optimization | 88 |
| [Opus 5.6](reviews/0064-laser-q.panel2-opus.md) | The same, but with the disks as one small step, and with the prototype kept as a check on P | 80 |

**All three** say the following, and I agree.

- Do not build Q on its own, put no proofs into P now, and do not simply
  count again.
- Stage 1 asked whether strong agents break routine edits. That is not
  what proofs are best at. They would let somebody ship a fast version
  that nobody has read.
- The crash trial should say which disk it assumes and offer harsher ones.
- What the documents undersell is P's mistake with `fold`. It showed
  because something else read P on its own. That is worth keeping.

**Some points came from one seat.** This is what I found when I checked.

| From | Claim | What I found |
| --- | --- | --- |
| Astra | The rule of stage 1 could let through a prover that finds nothing | True. [I asked the better question afterwards](#what-stage-1-says) |
| Astra | After a failed sync, seeing a record does not mean that it survives | True, and my own example relied on it. [Corrected](#effects-memory-and-batches) |
| Astra | 68 edits rest on fewer runs than planned | True. Of the [mistakes planted in them](0063-laser-o-and-p-lessons.research.md#would-the-runs-have-noticed-a-mistake), ten seconds find 108 of 114 |
| Neon | Comparing private functions raises false alarms, so compare at the boundary | Mostly true. It would leave 9 of 24, four of them P's own mistake, and lose 1 of the 24 differences that were meant |
| Neon | Refusals were the whole gap to Rust in trials, so try a P that only remarks | In real work they took [at most 7%](0063-laser-o-and-p-lessons.research.md#what-agents-already-do) of the active time |
| Neon | Only three of the twelve mistakes are strictly about a failed write or sync | True if read strictly. My half is a wider reading |
| Neon | Away from the typed records far fewer edits are proved | True, 26%, and 6 of 48 in code that stores things |
| Neon | Runs can check new code too, if it is written twice or stands beside a small model | [Trials point that way](0063-laser-o-and-p-lessons.research.md#a-second-version-of-the-answer-caught-them). Ten of the twelve mistakes were in new code, where no old version helps. Not tried on real work |
| Opus | The refuted recovery may be among the four dropped syncs that I called harmless | No. In those four the first sync had succeeded and nothing was written since. Both readers had called the refuted one a change |
| Opus | The runs missed 3 of 25 differences that other tools showed | No. They cannot read those three programs. Of eight such differences they showed seven |
| Opus | An older version did show the shared sync, once the disk was harsh enough | True, and [the research](0063-laser-o-and-p-lessons.research.md#what-this-asks-of-q) had said otherwise. So failures can be inputs for the comparison by runs as well |
| Opus | The sample leaves out functions that were moved or split | True. [It left out nine](0063-laser-o-and-p-lessons.research.md#what-follows), and I found nothing wrong with them |

**The split is about how much failures deserve next.** Astra would put the
next work there, because a bad recovery passed 29,076 trials and only the
harsher disk showed it. Neon calls that a quick win, and warns against a
roadmap built on twelve mistakes from one kind of program. Opus is
between them. It would plant the twelve again and see how many a harsher
disk catches.

[inferred] I side with Opus on this. The small step is cheap, and its
result is what the other two disagree about.

[observed] Another session has done much of that step since. It
[reports](0065-one-question.rfc.md#models-find-real-mistakes-though-not-all)
that a model of such disks shows five of the ten mistakes that it looked
at, the shared sync among them. Two that a disk might have shown did not
show, one had never got into a program, and two are not in P. I have not
checked this.

[observed] The panel did not know of the
[compiler for Ibex](0063-laser-o-and-p-lessons.research.md#a-first-use-for-proofs).
Nobody has reviewed what I did after it, which is that part, the planted
mistakes, the correction to `look` and my last two recommendations.

### What the panel said

[observed] On 2026-12-21 three reviewers got one and the same message
and did not see each other's answers. They read this draft as it was
before the present revision. The Opus seat is the model that wrote the
design, so it counts least.

| | What it would do | How sure |
| --- | --- | ---: |
| [Neon](reviews/0064-laser-q.panel-neon.md) | Not run the trial. Build the comparison by runs, let P only remark, look at real commits, and then decide about proofs | 75 |
| [Astra 6.3](reviews/0064-laser-q.panel-astra.md) | Run the trial with its five groups, changed | 89 |
| [Opus 5.6](reviews/0064-laser-q.panel-opus.md) | Not run the trial. The same as Neon, with a check at run time wherever a bound is not proved | 72 |

**All three** said that tasks picked for being provable favor the
proofs, that a proof worked out beforehand is close to an answer key,
that twelve authors in a group are too few, and that the comparison by
runs must be strong and must be measured. I agree with all four. Stages
1 and 2 are new because of them.

**Some points came from one seat.** I checked what I could.

| From | Claim | What I found |
| --- | --- | --- |
| Neon | The listing for tickets cannot hold two spaces at once | True, E0499. It can now |
| Astra | After a change of rule, a report against the old version cannot tell right from wrong | True. Three new versions, one of them wrong, give the same report |
| Opus | About one real edit in five would be proved | Half were, in P. Unknown for Rust |
| Opus | The draft does not say what an unproved bound becomes | True. [It does now](#what-happens-to-a-check-that-p-cannot-prove) |
| Neon | My scan of commits leaves out functions whose header changed | True, for 7 to 15% of the functions changed |
| Neon | Kani needs no harness from an author, and could settle one that is `open` here | True. It settled all four ordinary edits that are `open` here, up to 4 elements |

**The split is about what comes next.** Charlie Cheever
[decided it](#what-was-decided) the day after.
Neon and Opus would look at real edits before any trial. Astra would go
to a mended trial, and keep P as it is among the groups.

[inferred] I side with the first two, and one result moved me further.
The Opus seat said it would go to typed P if the reach held for
our SQL database's history and not for Rust. I then asked about four real
commits, and [for P it holds](0063-laser-o-and-p-lessons.research.md#on-a-rewrite-that-someone-else-made).
For Rust I know only that the prototype reads little. How many wrong
edits escape the runs, which that seat also wanted to know, was not
known then. [Stage 1](#what-stage-1-says) found no wrong edit at all. The
second panel has seen both results.

### Before the panel

[observed] Astra 6.3 had reviewed this document twice that day,
[first](reviews/0064-laser-q.astra.md) as a draft and
[again](reviews/0064-laser-q.pass2-astra.md) after a revision. What
changed:

- **Two wrong verdicts.** The first listing counted positions in 32
  bits, and stops on a batch of 2^32 good edits and a bad one. The
  prototype gave Rust's slices P's shorter lengths, and it let a law
  that stops pass. It said `same` and `never` where neither was true.
  Both are repaired and have traps. Following the same thread, I found
  that it also ignored what a panic leaves behind.
- **Effects.** The first draft let two replies count as one, compared a
  batch as a set, and let an author save a record twice. The second let
  a ticket from one log be shown to another, and did not say that a stop
  may not slide past a write.
- **The trial** first compared Q with random runs as a whole, and left P
  out. Then its groups could win by turning everything down.
- **The strongest rival was missing.** It is now the first alternative.

## Prior art

The idea is old. The closest work I know:

- [Regression verification](https://cris.iucc.ac.il/en/publications/regression-verification-proving-the-equivalence-of-similar-progra/)
  (Godlin and Strichman, 2013) proves that similar programs are equal
  and treats calls they share as unknown functions.
- [SymDiff](https://www.microsoft.com/en-us/research/publication/symdiff-a-language-agnostic-semantic-diff-tool-for-imperative-programs/)
  (CAV 2012) reports differences in behavior between two versions.
- [Data-driven equivalence checking](https://doi.org/10.1145/2509136.2509509)
  (Sharma and others, OOPSLA 2013) guesses from runs and proves one
  step. The core of Q's engine is theirs.
- [Semantic program alignment](https://doi.org/10.1145/3314221.3314596)
  (Churchill and others, PLDI 2019) lines up loops from runs. It
  verified a handwritten vector `strlen`.
- [REM2.0](https://arxiv.org/abs/2601.19207) and
  [RustAssure](https://arxiv.org/abs/2510.07604) check that Rust
  refactorings and C-to-Rust translations keep their meaning.
- In this repository, [O-Ultra](../../laser-o-ultra/ultra/flow/README.md)
  proves a tuned loop equal to a plain one, and
  [LLP 0006.003](0006.003-behavioral-change-contracts.rfc.md) proposed
  contracts for changes.

[inferred] What I have not seen together: no annotations, an input for
every difference, replies that never block, and the same two questions
for refactorings, laws, merges and ports.

## Replay

```sh
python3 -B examples/q/ask.py examples/q/tour/apply.rs examples/q/tour/apply_fast.rs
python3 -B examples/q/ask.py --law examples/q/tour/law.rs examples/q/tour/apply.rs
python3 -B examples/q/ask.py --law examples/q/tour/law.rs examples/q/tour/in_place.rs
python3 -B examples/q/ask.py --stops examples/q/tour/apply.rs
python3 -B examples/q/typed.py examples/q/typed/value.rs examples/q/typed/value_wrong.rs
python3 -B examples/q/ask.py examples/q/typed/cart.lsrp examples/q/typed/cart_wraps.lsrp
python3 -B examples/q/commits.py
python3 -B examples/q/replay.py
```

[observed] The [README](../examples/q/README.md) lists what these need,
what they printed and where the prototype is known to be weak. It is
evidence for this proposal and is not a start on stage 3.
