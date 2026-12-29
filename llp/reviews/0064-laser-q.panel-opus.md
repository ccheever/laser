# LLP 0064 panel review — Opus 5.6

> **Changed on 2026-12-29, before publication:** the name of a private project is replaced by [our SQL database]. Nothing else is changed.

**Reviewer:** Claude Opus 5.6 (`claude-opus-5-6`), Claude CLI, xhigh reasoning effort, a new session with no tools in an empty folder. **The same model wrote the design**, so this seat is the least independent of the three
**Date:** 2026-12-21, 21:34 to 21:36 local time
**Redactions:** None in the review. In what it was sent, personal names, link targets to local files, the "Related" lines and LLP 0064's own Review section were removed.
**Method:** One pass. Every seat got the same message and saw no other seat's answer. It had the two documents, ten example programs and the saved results, and no access to the repository.
**Outcome:** It chose **F**, a variant of D, 72 out of 100. LLP 0064's [Review](../0064-laser-q.rfc.md#review) section says what changed. This review does not accept the Draft.

What every seat was sent, SHA-256

- LLP 0064 as sent · `136950bbb639e2f06cb9761e7689c794983a9b98f50aed188f1657d4c8cea5bc`
- LLP 0063 as sent · `5ee031253ae897330eb2f90f8d240144c610a6e17e461f57772706fc03ccec34`
- The programs and results as sent · `2c85b4798d0eb496a8df913bb49cf6181df166ff497fa219598e9777f3871986`
- The request · `2a3ff2f2d283699a23eb0354f8c83c017a40e0e53bde9efbbe81a5d2558eeb41`
- All of it, as one message · `1f3a39b18d70188fde1898f557169128a836486c8648edd18d8612a33936ed5c`

The programs were `apply.rs`, `in_place.rs`, `apply_fast.rs`, `law.rs`,
`locked.rs`, `locked_fast.rs`, `locked_bits.rs` and `save.rs` from
`examples/q/tour/`, `value.rs` and `value_wrong.rs` from `examples/q/typed/`,
and `examples/q/replay.txt`.

The request, in full

> You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
> commands, or edit files. Read only. Everything you need is in this message, so do
> not look for other files.
>
> The project is an experimental systems language and its tools. The people who
> write code in it are mostly AI agents. Earlier versions are called K, O and P.
> Document 1 is a draft design for a different direction, called Q. Document 2 is
> the evidence it builds on. Document 3 holds the example programs and the saved
> results that the other two refer to. Links to local files were removed, and so
> was a section of document 1 about earlier reviews, so that you judge for
> yourself. The design was written by an AI, Claude Opus 5.6. The other reviewers
> get exactly this message and you will not see their answers.
>
> The decision is whether to run stage 1, which would use sixty AI authors. The
> options are:
>
> - A. Run stage 1 as written.
> - B. Run stage 1 with a change. Say what the smallest worthwhile change is.
> - C. Do not run it. Put the two questions into typed P, without its refusals.
> - D. Do not run it. Build only the random comparison of two versions.
> - E. Do not run it. Keep developing P as it is.
> - F. Something else. Say what.
>
> <document number="1" title="LLP 0064, Laser Q, draft RFC">
> (LLP 0064)
> </document>
>
> <document number="2" title="LLP 0063, what Laser O and Laser P taught us, research">
> (LLP 0063)
> </document>
>
> <document number="3" title="Example programs and saved results">
> (the files listed above)
> </document>
>
> Report only fundamental issues: wrong problem, wrong approach, a load-bearing
> assumption that does not hold, a materially simpler design, a constraint that
> breaks it. At most five, most serious first. For each: the issue, why it is
> fundamental, and what you would do instead. Give a concrete case where you can.
>
> Look hard at three things. Does the evidence in document 2 support the choices
> in document 1? Can stage 1 tell its five groups apart, and would it end the idea
> if the idea deserves to end? Is a stronger alternative missing, or treated
> unfairly?
>
> Do not report nitpicks, naming, edge cases, or details that implementation will
> surface. If you have no fundamental concerns, say so. That is a useful answer.
>
> Finish with three short answers:
>
> 1. Which option would you choose, A to F, and with what confidence from 0 to 100?
> 2. What result would change your mind?
> 3. What is the most valuable thing here that the draft undersells?
>
> Skip praise, wording and formatting. If you are unsure of something, say so.

The unabridged review follows.

---

The draft's own evidence supports the random comparison and dropping P's refusals. It does not yet support the prover or the move to Rust, and stage 1 as designed would not settle either.

## Fundamental issues

### 1. Task selection largely decides the test of proofs

**Issue.** Tasks must be readable by the prototype and have a right answer it can prove. The two kinds of task then lean in opposite directions:

- **Judge it.** The wrong rewrites are chosen because random runs seldom expose them, and the proof is computed beforehand. Group B will mostly see `same` on right rewrites and `open` on wrong ones, which is close to an answer key. Group A sees "runs agree" on both.
- **Write it.** Runs answer in under a second, while proofs often take seconds and sometimes minutes. Past tasks took 20 to 80 s, so a proof will often arrive too late to help. Document 2 also says aimed random runs caught all 68 real changes.

**Why it is fundamental.** I expect a yes on the first kind and a null on the second. The draft reports them apart but never says which one triggers "stop". An idea that deserves to end could survive on the engineered half.

**Instead.** Use real agent edits in their natural mix, including ones the tool cannot read. Let that mix alone decide.

### 2. Reach is the binding constraint, and the draft's numbers predict failure at stage 2

**Issue.** Stage 2 stops if under 20% of edits meant to change nothing are proved `same`. A rough estimate from the draft's own figures:

| Input | Value |
| --- | ---: |
| Edits touching only plain lines | 26–37% |
| Ordinary refactorings settled on the first run, the only fair test | 12 of 23 (52%) |
| Product | **about 14–19%** |

This already assumes that black boxes, which are mostly unbuilt, handle everything around the edit. It also leaves out edits that changed a function's header. Using the tuned rate of 19 of 23 gives 21–31%, still well short of the 50% needed to go on.

The estimate could be too low if black boxes also cover edits that touch strings or generics. It also assumes behavior-preserving edits are as plain as edits in general.

**Why it is fundamental.** Stage 1 asks whether proofs help where they exist. The likelier failure is that they rarely exist, and stage 1 hides this by choosing readable tasks.

**Instead.** Do the sampling half of stage 2 first. Take real edits from Laser, Ibex, Exact3 and [our SQL database], and classify what an ideal reader could settle. That needs no authors and no new engine.

### 3. The strongest rival is in every group, so it is never measured

**Issue.** All five groups get the random runs and shortest inputs. If proofs fail, the plan is to keep the random comparison, but no group shows that it beats ordinary tests.

The draft also says nobody has tested claim 2. That is true of `same` verdicts, but October tested the neighboring claim. Tests plus random comparison caught 24 of 24 regressions, and "no separate interface earned its place".

**Why it is fundamental.** The value of a proof is whatever random comparison leaves behind. The only natural example offered is the 2^32-element slice. The draft admits it has no data on which edits agents get wrong, and synthetic tasks cannot supply it.

It is also unclear who benefits from `same`. The goals say people never review code, so "nobody has to read the diff" saves an agent's effort, and nobody has measured that.

**Instead.** Build the comparison, run it over real history, and count the wrong changes that escape it. That escape rate is the most a proof could add in catching errors.

### 4. Two separate decisions are bundled, and stage 1 cannot settle the language one

**Issue.** Comparing two versions is a tool. Replacing P with Rust is a language decision. The draft says the two questions do not depend on Rust.

- **The result is predictable.** Past trials show ties once refusals are removed, and a tie goes to P.
- **The test misses Rust's real case.** That case is existing code, libraries and rich data types, which are what the prototype cannot read.
- **The main technical lesson favors P.** "Take the meaning from the compiler" is easier with a compiler you own than with a pinned, nightly-only rustc interface.
- **The simplification is partly borrowed.** Q would reuse P's machine-code checker and possibly its order contracts, while P is charged for keeping its verifiers.

The support for refusal-free P is also thinner than it sounds. The "tie" comes from subtracting time after the first refusal for three authors, and no trial was run that way. The draft also does not say what an unproved bound becomes. If it is a run-time check, P's speed must be measured again. If it is nothing, P loses memory safety.

**Why it is fundamental.** The trial could change the project's direction without testing the reason for changing it.

**Instead.** Decide the tool first, working on compiled code from either language. Choose its home later, based on where the real edits are.

### 5. The design cannot reliably separate five groups

- **Too few decisions.** Halving a 10% error rate needs roughly 430 independent decisions per group for 80% power. The draft gives no task count.
- **The wrong unit.** Twelve runs of similar models on the same task are not twelve independent samples. Most of the useful variation is between tasks.
- **A noisy veto.** A group with more wrong decisions cannot win on time. If two equally accurate groups each expect about four errors, chance alone gives the faster one more errors about 43% of the time.
- **A fragile prerequisite.** Groups C and D need a new reader for typed P. Moving the Rust reader to rustc's form was followed by about 25 wrong `same`s, and one is enough to halt the stage.

**Why it is fundamental.** A null would be uninformative, yet after one doubling it counts as a no.

**Instead.** If a trial is still wanted, run two groups, with and without proofs, in one language. Use many tasks with few authors on each, pair the analysis by task, and set a margin for "no worse" on correctness.

## Short answers

**1. Which option?** **F, a variant of D. Confidence: 72.**

- Build the random comparison for Rust and P, with shortest inputs.
- Make P's refusals non-blocking, with a run-time check wherever a bound is unproved.
- Run the comparison over real edit history and record both the escape rate and the reach.
- Fund the prover only if those two numbers justify it.

If F is not available, I would choose D. If stage 1 must run, the smallest worthwhile change is to replace the hand-picked tasks with sampled real edits and let that mix decide.

**2. What would change my mind?** Two results together, using thresholds that are my own judgment:

- More than about 5% of wrong real edits survive aimed random comparison.
- An ideal reader with black boxes could settle at least half of all sampled edits meant to change nothing.

I would then support a two-group trial. If the reach held for [our SQL database]'s P history but not for Rust, I would move to C.

**3. What is undersold?** Having two agents implement the same brief independently and turning their shortest disagreement into a question for the customer. It needs no proof, and it targets wrong first versions, which `same` would preserve. The merge check, where 174 of 511 inputs did something neither branch did, uses the same mechanism. The main uncertainty is that similar models may misread a brief in the same way, so test it with different ones.
