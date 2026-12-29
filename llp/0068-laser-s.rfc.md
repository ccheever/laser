# LLP 0068: Laser S, the language

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Verification, Interop
**Author:** Claude Opus 5.6, requested by Charlie Cheever
**Date:** 2026-12-22
**Revised:** 2026-12-23, for what was built that day. Reasons and the test stand as they were
**Related:** [Fast bodies with a small checker](0068.000-small-checker.rfc.md), [JavaScript values in place](0068.001-javascript-objects.rfc.md), [Build around R](0067.001-build-around-r.rfc.md), [Objectives](0000.000-fire-goals.principles.md#laser-k-objectives), [One language](0067-one-language.rfc.md)

[confirmed] Charlie Cheever, 2026-12-29: "Let's promote S to be what the main branch of the laser repo is about." Since then it is
simply called Laser, and K, O, P, Q and R are no longer in the tree. [Where they are](0000-fire.explainer.md#purpose-and-current-state). This page keeps the old name.

This is where to start reading. It replaces LLP 0067, which described the same
aim on top of another checker.

## What it is

[confirmed] Charlie Cheever, 2026-12-22: Laser R becomes the main line.
K isn't retired. Its name is Laser S. It stays a language "for now", up to [the test](#the-test).

[inferred] **Laser S is R, rebuilt on what the panel and two attacks on it have shown:** a faster version of a loop is a
block, and a small checker decides if it ships. It is a small systems language for code that agents write and
machines check. **Today it is good for parts of a system**, beside Rust and
TypeScript: kernels, parsers, codecs, a storage engine. [confirmed] The aim is to
rewrite Exact3, Ibex, Exposé and Snapback in it (Charlie Cheever, 2026-12-23). [inferred] It becomes a
replacement for Rust only if it passes [the test](#the-test).

**You write the plain program. Everything else is added beside
it and can be taken away again without changing an answer:** a law that says
what should hold, or a faster body.

```text
record Row:
	id, price, qty: u32
	active: bool

pub fn total(rows: Row[]) -> u64:                   // the plain body says what it means
	var sum: u64 = 0
	for i in 0..<rows.len:
		if rows[i].active: sum += u64(rows[i].price) * rows[i].qty
	return sum

law more_rows_never_cost_less(rows: Row[], k: u32):   // may be given anything at all
	if k > rows.len: return
	assert total(rows[0..<k]) <= total(rows)
```

Three questions can be asked of such a program, and none needs a proof from
its author: can this `assert` fail (`ask`), can any check stop this function
(`stops`), and is this faster body the same (`same`)?

[observed] I wrote this example for this page, and it was wrong. `ask` needed 8 runs:

```text
more_rows_never_cost_less: the result does not fit, a.lsrr:9 (8 runs, 0.000 s)
  rows = [Row(id: 0, price: 5, qty: 0xcccccccc, active: true), Row(id: 0, price: 0xfffffffe, qty: 0xfffffffe, active: true)]
```

With `qty: u16` it finds nothing in 477,203 runs. `stops` still says that the sum may not
fit, and that is right: it takes 65,537 rows.

## Four rules

1. **Nothing is refused for want of a proof.** What isn't shown is checked while
   the program runs, or the plain body ships.
2. **No mistake in a proof may change an answer.** It may cost speed or a stop. This doesn't hold yet,
   see [what you trust](#what-you-trust).
3. **The tool says how well something is known**, in one of four words: *proved*,
   *all cases up to a size*, *not found in N runs*, or *not looked at*.
4. **A loan can't be kept.** It ends with the call or block that it is for. So
   there are no lifetimes to write and no collector.

## From the top to the bottom

| Floor | You write | Without it | Today |
|---|---|---|---|
| Plain code | functions, records, sums, [lists that grow](0068.002-memory-that-grows.rfc.md), [floats](0068.003-floats.rfc.md), [one text for many types](0068.008-one-text-for-many-types.rfc.md) and a small library | | built |
| Laws and models | `law`, and a model of the disk or clock in ordinary code | nothing is claimed | built, and some laws are [proved for every length](0068.009-laws-for-all-lengths.rfc.md) |
| Many turns at once | nothing | Clang | [built](0068.007-plain-code-is-fast.rfc.md): the compiler does it for every loop that fits, by a step that is proved in Lean |
| Vectors, jumps | `fast NAME 16:`, a block that does 16 turns of the plain loop at once. [Lanes and single instructions](0068.004-control.rfc.md) also in plain code | the floor above | [built](0068.000-small-checker.rfc.md#what-came-of-stage-a) |
| Several cores | `at once`, `shared` | one core | [built](0068.011-shared-words-and-x86.rfc.md) |
| Instructions, registers | a block in Arm64 | Clang chooses | [built](0068.010-instructions.rfc.md) for loops that fit a block |
| JavaScript | an `import`, and the same function works on objects | records | [built](0068.012-one-program-with-javascript.rfc.md) for Node and Ibex, with more kinds of values than before |

Each lower floor has to give the plain body's answers. That is what makes it
safe to hand the lowest floors to an agent.

## Why a language, and not Rust with better tools?

This is the strongest objection, and our own records support it.

- [observed] R was built to replace Rust for our SQL database and
  missed the bar that was set before (LLP 0065.001, on the branch
  `research/laser-r`). On average it takes 0.90 of Rust's time, but two kinds of
  statement are 13% slower, and 5% was allowed. **The database stays with P.** That was decided on 2026-12-22 by the rules
  of a last trial (LLP 0065.001, on the branch `research/laser-r`): two agents that knew neither engine added the same two features. In R that cost
  $4.86 and in P $9.67, but an independent reader found two serious mistakes in R's version and one in P's. So the
  database is no reason for this language. What is left are the trial with the decoder and the four reasons below.
- [observed] What found the most defects was a model of a bad disk, laws in
  ordinary code, and planting mistakes to see which ones no law notices. The
  report on R says that this "needs no new language".
- [observed] In the trial against K the speed came from an idea. The same
  idea in Rust was level.

[inferred] So a language has to earn its place with things that Rust and a library can't give. I see four.

| Reason | Evidence | What speaks against it |
|---|---|---|
| Every tool covers all of the language, because it is small | `stops` answered for all 144 functions of that engine, and the author wrote no harness. [observed] On the same engine in Rust, Kani writes harnesses by itself for 101 functions, skips 118, and finds 64 without a mistake | nobody has tuned the Rust version for Kani. I gave each function 20 s and 5 turns of each loop |
| Less to write and read | 17,837 tokens for that engine, 23,035 in Rust | One program. Models know Rust and have to read our README first |
| Speed without tuning, and no wrong answer from it | with blocks, plain loops over long inputs take 0.02 to 0.42 of the time that they take without | nothing for the database. For plain loops [the proof is in `build`](0068.007-plain-code-is-fast.rfc.md) since 2026-12-23, and it is on for everybody. Loops of 16 to 40 turns can get a little slower |
| A faster block that is known to be right | [proved for six small functions](0068.000-small-checker.rfc.md#what-came-of-stage-a), and a wrong block doesn't ship | none of them clearly beats the best Rust, and large sums stay slow. A checker could serve Rust too |

**If they fail the test, the honest result is Rust, with our laws, models and
planted mistakes as a library.** That library is worth having in any case, and the test needs it.

## What you trust

"Proved" is only as good as what is under it. These can give a wrong answer today:

| | Today | What takes its place |
|---|---|---|
| That the compiler's blocks are right | the step is proved in Lean. What reads the loop for it, `own.py`, is only tested. [observed] Three wrong programs were found there on 2026-12-23, and are repaired | [one typed core](0068.013-getting-better.rfc.md#6-zooming-out) that every part reads, if the first stock-take is for it |
| That a block that you write is the same | a checker that is proved in Lean, and what instructions do, which is written by hand and held against this processor. `lower.py` leads there, and nobody checks it | the same core |
| A law that is *proved* | the prover, and the rules that we wrote for it. [observed] Six false ones were found on 2026-12-23, and are repaired | a small checker that judges what the prover found |
| From source to C | our compiler, tests | the meaning of S in Lean |
| Clang | | the same |

`stops` isn't in this list. All checks stay in what ships, so its mistakes cost a stop. What C hands
to a `pub` function is looked at, except how long it lives.

[inferred] The goal is verification as strong as Rattle's, with less effort. **On strength we aren't there, and blocks don't
change that.** Rattle's theorems are about whatever its author wants to show, down to the bytes of the executable. Here
laws are searched, or shown for small sizes. So proofs of laws get a step of their own below. LLP 0067.000 matched
single functions with their Arm64 instructions, so the way to the other end is known too.

## What it doesn't have

Traits, functions that bring values along, waiting for files or the network, programs without an operating system, a debugger, a header for C
and a package manager. [LLP 0068.013](0068.013-getting-better.rfc.md#where-this-leads) says which of these stand in the way of Exact3, Ibex, Exposé and Snapback.

[observed] Until 2026-12-22 floats and memory that grows were on this list, and either could have ended the case for this language. Neither needed lifetimes, and `stops` still answers.

## What comes next

1. **Two measurements that can end a plan. Done on 2026-12-22.** [observed] Loops that fit a block take 6.8% of one turn of Ibex3's coding agent benchmark, and nothing worth
   naming in Exact3 or our SQL database. The line was 5%, so [blocks and their checker](0068.000-small-checker.rfc.md) went on, for a gain of 2.6 to 5% of that turn.
   For [JavaScript objects](0068.001-javascript-objects.rfc.md) no list in Exact3 is long enough to notice a difference. [confirmed] Charlie Cheever keeps reading them in place
   as a part of the language all the same (2026-12-22).
2. **Blocks and their checker, stage A. [Done on 2026-12-22](0068.000-small-checker.rfc.md#what-came-of-stage-a)**, with two misses in speed.
3. **[Memory that grows](0068.002-memory-that-grows.rfc.md) and [floats](0068.003-floats.rfc.md).** Built.
4. **[JavaScript values in place](0068.012-one-program-with-javascript.rfc.md).** Built on 2026-12-23.
5. **[A law for all lengths](0068.009-laws-for-all-lengths.rfc.md#what-came-of-it).** [observed] The gate, as it was written for that work, was **missed**: 5 of 9 laws are proved, but only 4 of them with three more lines or fewer. A table's laws can be proved for any length, a parser's
   can't yet. So the goal "as strong as Rattle" isn't reached. Whether to give it up belongs to the first stock-take.
6. **The test.** Until 2026-12-23 this said that nothing else is added before it. Now [LLP 0068.013](0068.013-getting-better.rfc.md) has the goals, and the rules by which something is added.

## The test

[inferred] The plan before was two authors a side and one component. By pure luck both Laser authors beat both Rust authors one
time in six, so that would have shown little.

- **Three components**, [confirmed] one each of Ibex3, Exact3 and our SQL database (Charlie Cheever, 2026-12-22). Which part of each is
  theirs to say, and on 2026-12-23 they left the last two to me. At least one needs memory that grows, and one floats.
- **From Ibex it is the regular expression engine.** I proposed it, and [confirmed] Charlie Cheever agreed on 2026-12-22: "ok thats a reasonable test I guess". The other two are [a flex container from Exact3, and a sort that is larger than memory for the database](0068.013-getting-better.rfc.md#8-for-charlie-cheever-to-decide).
  So that it stays a fair test, the language isn't tuned on any of the three, and whoever works on the language doesn't read their code before the test. [observed] Of the engine I have seen the names and sizes of its files, at least 8,400 lines
  in `ibex` at `59ad00ab32`, and nothing in them.
- **Since 2026-12-28 the regular expressions are no longer kept back:** [confirmed] "you can spoil it" (Charlie Cheever), so that [Ibex 6S PL](0068.026-ibex-6s-pure-laser.rfc.md) can port them. A test of the language
  after that day needs another component from Ibex. What agents wrote before it stays valid. The other two are still kept back.
- **Four fresh agents a side** for each, all of the same model. Rust gets what can be had for Rust: our laws,
  models and planted mistakes as a library, Kani with the harnesses that it writes itself, and the
  same way into JavaScript's heap.
- **Then a change** to each finished program that nobody was told about, made by another agent.
- **The bar is set before.** For each component somebody tunes a Rust version first. Its time, and the ideas
  behind it, are in both briefs. In the trial of R against K the idea decided and not the language, and that must not happen
  again.
- **So is what has to be shown:** no input may stop the component, and one law about its answers, for all lengths if step 5 has
  worked. The proof may be made with anything, and what it trusts is written next to it.
- **A command says yes or no** to an agent that thinks it is done: right, fast enough, shown.

One number decides: **the tokens that an agent uses until that command says yes**, the change included. Whoever doesn't get
there within the limit counts as the worst.

**Laser passes** if it needs fewer over all three components, at the 5% level when the agents of each component are shuffled, and at least a quarter
less in the middle. Defects that a later attack finds, time, and memory are reported too, and Laser must not be clearly
worse on any of them. **Otherwise keep the methods and use Rust.** To fail then means "no large gain" and not "no gain": with so
few agents a true gain of a quarter is easily missed. And to pass says something about these three
components, not about every program.

## What the panel said

[observed] [Neon](reviews/0068-laser-s.neon.md), [Astra 6.3](reviews/0068-laser-s.astra.md) and [Opus 5.6](reviews/0068-laser-s.opus.md) read these three
drafts twice on 2026-12-22, each for itself. All three found the wrong claims about rule 2, the hole in the JavaScript rules, and gaps in what the checker was
to prove. Those are repaired. What I took over from single seats: blocks (Opus), unpacking and the one proof for blocks of 64 (Neon), what has to be
shown as part of the test (Astra).

**They don't agree on two things.** [confirmed] Charlie Cheever decided both on 2026-12-22: go on with a language for now, and memory that grows and floats come first.

| | Go on with a language? | First |
|---|---|---|
| Neon | No, build the tools for Rust, unless this is openly a language for kernels (80 of 100). A quarter fewer tokens wouldn't pay for a language | Memory that grows and floats, because they can end it. Then the checker |
| Astra | Yes, as a bounded experiment, with Rust in production (84) | The checker, once its theorems are written down |
| Opus | Good enough for a test (72) | Measure who needs the checker |

[inferred] I side with Astra on the first: the claim at the top is the smaller one until the test. On the second I follow Opus, because measuring takes
hours. The measurement found almost no need for blocks, so from here on Neon's order is the right one.

## Names

[confirmed] It is called Laser S (Charlie Cheever, 2026-12-22). It is no longer R, whose name stays with the
language of the trials. Our SQL database is written in P. Files end in `.lsrs`, like `.lsrk` and `.lsrr`. The command `laser` and
the ending `.lsr` belong to K today. If S passes the test, it can drop the letter.
