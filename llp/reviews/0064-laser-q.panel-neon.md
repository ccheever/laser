# LLP 0064 panel review — Neon

> **Changed on 2026-12-29, before publication:** the name of a private project is replaced by [our SQL database]. Nothing else is changed.

**Reviewer:** Neon (`google/gemini-4-neon` through OpenRouter), xhigh reasoning effort, a new session in an empty folder
**Date:** 2026-12-21, 21:34 to 21:41 local time
**Redactions:** None in the review. In what it was sent, personal names, link targets to local files, the "Related" lines and LLP 0064's own Review section were removed.
**Method:** One pass. Every seat got the same message and saw no other seat's answer. It had the two documents, ten example programs and the saved results, and no access to the repository.
**Outcome:** It chose **F**, a variant of D, 75 out of 100. LLP 0064's [Review](../0064-laser-q.rfc.md#review) section says what changed. This review does not accept the Draft.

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

### Fundamental issues

#### 1. Document 2’s evidence supports differential testing, not an equivalence prover—and stronger, simpler alternatives are dismissed unfairly

- **The issue:** Nearly every failure Document 2 cites was caught by running two versions (or an executable model) on inputs, not by inductive proof. Yet Document 1 centers Q on a SAT/SMT equivalence prover (`same`) while dismissing differential testing ("cannot say `same`") and bounded model checking like Kani ("needs a harness") in one line each.
- **Why it is fundamental:** The prover accounts for almost all of Q’s complexity, soundness risk (40+ wrong `same`s), latency (up to 473 s), reach limits (2.25% of Laser’s workspace), and scope-fence exceptions (SMT solver + nightly `rustc_public`). If compiled, coverage-guided differential testing already captures almost all of the bug-finding value—plus works on 100% of Rust and P, measures timing/allocation regressions (preventing O4’s 54× slowdown), and enables two-agent spec diffing and merge checking—then building a bespoke prover solves the wrong layer of the problem.
- **Concrete cases:** In Document 2, guided random runs caught **68 of 68** line-break mutations in seconds of compiled code; in October (LLP 0006.003), ordinary tests plus random comparison caught **24 of 24** seeded regressions ("no separate interface earned its place"); [our SQL database]’s SQL rewrite was validated by a 230-line differential harness against SQLite; and all four concrete bug examples in Document 3 (`in_place.rs`, `locked_fast.rs`, `value_wrong.rs`, and the author’s accidental subtraction bug at `a = 0, b = 1`) fail immediately on tiny inputs. Even in `replay.txt`’s `shapes` test where differing runs were deliberately hidden, the prover still left 29 of 64 differing mutants `open`. Meanwhile, Kani’s "needs a harness" objection disappears once wrapped in Q’s own `src`/`plain`/`laws` conventions, and Kani already uses an externally maintained `rustc` MIR frontend that handles real Rust types (`&str`, `Option`, traits) and settles cases Q leaves `open` (like `locked_bits.rs` and multiplication) up to a bound.
- **What to do instead:** Build the strong version of Option D first—compiled, coverage-guided and boundary-seeded differential fuzzing with input shrinking, `plain/` and `laws/` conventions, runtime/allocation diffing, and executable crash models. Only build or integrate a prover if real production failures escape it, and test auto-harnessed Kani on Rust before writing a bespoke Rust MIR prover.

#### 2. Stage 1 is structurally rigged in favor of proofs and too confounded and underpowered to end Q if Q deserves to end

- **The issue:** Stage 1 cannot cleanly separate its five groups or serve as a reliable kill-gate.
- **Why it is fundamental:** The whole decision rests on Stage 1 being "a trial that could end the idea cheaply" and choosing both whether proofs earn their place and whether Rust replaces P. Four design flaws break both inferences:
  1. **Task selection hides Q’s biggest risk and rigs *Judge it*:** Restricting tasks to ones *"the prototype can read, with at least one right answer that it can prove"* gives Q artificial 100% reach instead of its real 2.25% workspace reach. Worse, *Judge it* makes half the submissions wrong *"on inputs that the runs seldom meet"* while handing groups B and D **precomputed proofs from the start** against a crippled baseline (the prototype’s ~600 interpreted runs, not compiled coverage-guided fuzzing). That hands B and D an answer key; and because Rule 3 doesn’t prevent *Judge it* alone from counting as a win, Q can advance to Stage 2 even if it fails completely on *Write it*.
  2. **Throwaway code and prototype latency confound *Write it*:** Extending the fragile 7,500-line Python prototype to read typed P just for Stage 1 handicaps Group D with an unhardened reader (risking a stage-halting wrong `same` on throwaway code). Simultaneously, the prototype takes seconds to 8 minutes (`473 s` on [our SQL database]’s 118-line parser) on tasks that AI authors in Document 2 finish in 20–75 s—penalizing B/D on time for prototype speed if run live, or detaching the trial from reality if precomputed.
  3. **Severe statistical underpowering and brittle rules:** With $n = 12$ authors per arm (doubled once at most), halving wrong decisions with a CI excluding zero is nearly impossible unless baseline error rates exceed ~35–40% (in Document 2, accepted drafts had 0% error once tested). Conversely, Rule 1 (*"a group with more wrong decisions than another cannot beat it on time"*) uses a raw count rather than a significant difference, so a single noise error (1 vs. 0) disqualifies a legitimately faster group. Testing two languages × two task types with optional doubling also inflates false-positive rate.
- **What to do instead:** Cancel Stage 1. Before spending 60 AI authors, run zero-author empirical gates (commit reach audit + real agent bug audit + compiled fuzzing baseline). If an author trial is still warranted later, test *Write it* and unrigged *Judge it* drawn from real commits and real agent-generated diffs (including ones Q marks `open`), against compiled coverage-guided fuzzing, with proofs run under real latency caps and without conflating the language choice.

#### 3. The load-bearing bet on "ordinary safe Rust + black boxes" fails on reach, soundness, and the `open` trap

- **The issue:** Q’s plan depends on Rust MIR extraction plus black-box calls raising reach from 2.25% to Stage 2’s thresholds (≥40% of *all* sampled edits settled in <100 ms; ≥50% of refactorings proved `same`) while making `same` trustworthy enough to skip reading diffs. Neither assumption is supported by the evidence.
- **Why it is fundamental:** Rust is among the hardest possible targets for annotation-free automated proving:
  - **The commit scan does not support black-box reach:** Document 1 cites that 26–37% of commits *where a function kept its header* touched only "plain lines." That excludes signature/struct/API changes, includes intentional behavior changes (not refactorings), and ignores that "plain lines" inside real Rust methods still manipulate `&mut Struct`, `Vec`, `String`, iterators, and helpers. Any refactoring that changes *how* opaque calls are used (e.g., replacing two `Vec::push` calls with `extend`, or caching a lookup) immediately breaks uninterpreted black-box alignment and yields `open`. Even on tiny readable functions, the prototype solved only 12/23 hand-crafted refactorings on the first run and took 10,092 solver queries (473 s) on a 118-line parser—nowhere near 100 ms.
  - **Soundness cannot support diff-free review on Rust:** Over 40 wrong `same`s have already been found (~25 from Rust MIR/name semantics, two more during RFC review—$2^{32}$ slice lengths and panicking laws—and all five Astra 6.3 attacks were cut short). Relying on nightly-only `rustc_public` reopens the reader on every compiler upgrade; stdlib `unsafe` requires a trusted purity list; and Laser’s C embedding catches panics at every export, directly violating the prototype’s panic-aborts assumption (making panicking mutations unsound).
  - **`open` recreates refusals under a softer name:** In Document 3’s own showcase tour, the only non-trivial fast version (`tour/locked_bits.rs`) returns `open`. Under Document 1’s suggested policy (ship `plain` until someone signs for an `open` fast version), authors either fall back to manual code review or rewrite working code to fit Q’s recipes—reintroducing the exact "evading an incomplete verifier" tax Document 2 ruled out.
- **What to do instead:** Take a random sample of 100 real commits from Laser, Ibex, and Exact3 right now and compute the *theoretical ceiling* of Q’s black-box rules (what fraction are signature-preserving pure refactorings that do not alter opaque calls or hit known `open` patterns like early exits, loop fusion, bitmasks, or multiplication?). If that ceiling is below Stage 2’s thresholds—as the existing data strongly implies—do not build a general Rust equivalence prover; limit unbounded equivalence proving to a small kernel language or subset (like P or isolated pure kernels like Exact3’s line-break rules) where high reach and a small, checked TCB are achievable.

#### 4. Q conflates the verification mechanism with abandoning P for Rust, discarding Laser’s core goals before typed P has been tested

- **The issue:** Q is a verification tool, not a language—yet Document 1 uses Stage 1 to pit Rust against typed P while quietly dropping four of Laser’s six stated goals and replacing P’s working systems features with unbuilt or broken Rust sketches.
- **Why it is fundamental:**
  - **Typed P has never had an author trial:** Every P vs. Rust author trial in Document 2 used old, untyped, refusing P—and even then, removing refusals erased the entire blind-trial time gap (45.0 s vs. 44.8 s). Typed P (`struct`, `enum`, `match`, `&`, `i64`, inferred bounds) just cut [our SQL database]’s hand-written subscripts by 45%, explicit proof hints by 73% (22 to 6), and rebuilds from 75.0 s to 2.4 s. Stage 1 would judge brand-new typed P using fresh AI authors (who have massive Rust pretraining and zero typed-P pretraining) on tiny pure functions that omit all of P’s advantages (100% verifier reach, 1–3 ms hot-patching, instruction control, order contracts) while concealing Rust’s 2.25% reach.
  - **Q’s Rust substitutes for P’s strengths do not work as sketched:** First, replicating P/O2’s 1–3 ms hot-patch edit loop for full safe Rust (lifetimes, traits, monomorphization, macros) while matching `rustc` semantics means building and validating a second Rust compiler. Second, Document 1 admits Q’s Rust effect story is "the least tested" and likely weaker than P’s order contracts (which caught 26/26 commit faults and 9/9 call faults). Concretely, in `tour/save.rs`, `Space<'a, D>` holds `&'a mut Log<D>` from `log.reserve(&mut self, ...)`; Rust’s exclusive borrow rule makes it **impossible to hold multiple `Space` tickets at once**, breaking the batched/async I/O requirement ([our SQL database] priority #7) unless you give up the exact exclusive borrow that prevented `save_anew`. Meanwhile Rust silently drops unused tickets (requiring yet another custom lint) and allocates implicitly in stdlib without a `Space` port.
- **What to do instead:** Separate the language strategy from the verification tool. Either (a) keep developing typed P for Laser’s systems goals, immediately turn P’s hard refusals into non-blocking remarks/warnings (the single best-supported finding in Document 2), and evaluate typed P on real [our SQL database]-scale tasks including I/O and edit latency; or (b) if Document 2’s convergence of P toward Rust syntax convinces the owner to abandon a custom language altogether, make that strategic call explicitly rather than via a biased 5-arm micro-trial.

#### 5. `same` only works annotation-free on pure refactorings, and the draft has zero data on what edits AI agents actually get wrong

- **The issue:** Q’s headline question (*"does every caller still get the same answer?"*) applies directly only when old and new behavior should be identical—yet Document 1 admits *"Which edits do our agents get wrong today? I have no data from real work."*
- **Why it is fundamental:** Most real engineering work is either **new code** (no old version exists) or **intentional behavior changes / bug fixes** (old and new are supposed to differ).
  - For new code, an author must write `plain/x.rs` or `laws/x.rs`. If the same AI agent writes both `src` and `plain`/`laws`, a misunderstanding gets copied into both, and `same` certifies a bug (as Document 1 acknowledges under "a wrong first version").
  - For intentional changes (such as adding the zero-lock rule in `tour/locked.rs`), `same` is false. Document 1 proposes a `changed(..) -> bool` predicate (unimplemented), which forces authors back into writing formal specifications for the boundary of every change—and still never checks whether the *new* behavior inside `changed` is right.
  - Because Stage 1 uses pre-selected synthetic tasks rather than real agent sessions, Stage 1 will not even collect the missing failure data Document 1 says it needs.
- **What to do instead:** Before designing any prover workflow, sample 50–100 real agent-authored commits and bugs across Laser, Ibex, Exact3, and [our SQL database] and classify them: new code vs. behavior change vs. refactoring/optimization, and whether an executable differential check (vs. `main`, `plain`, a second agent, or a device model) would have caught them.

---

### Three short answers

1. **Choice and confidence:** **F** — confidence **75/100**. Specifically: do not run Stage 1. Instead, (a) build a production-grade version of **Option D**—compiled, coverage-guided and boundary-seeded differential testing with shrinking, `plain/` and `laws/` conventions, performance/allocation diffing, executable crash models, and two-agent spec diffing—for both Rust and typed P; (b) demote typed P’s checker refusals to non-blocking warnings/remarks so typed P can be judged on real [our SQL database]-scale work without refusal drag; and (c) run a cheap zero-author audit of 50–100 real commits and real agent mistakes (plus test auto-harnessed Kani on Rust) before spending any more effort on an inductive equivalence prover. *(Uncertainty: I am unsure how often real Laser/[our SQL database] agent bugs evade strong compiled differential fuzzing, and how much typed P’s new syntax actually closes the productivity gap once refusals are removed.)*

2. **What would change my mind:** Two concrete results would move me toward building a prover (most likely in typed P or isolated pure Rust kernels, i.e., **C** or a narrow prover track, rather than general Rust): (a) an audit of real commits and agent mistakes showing both that >10–15% of real regressions escape **compiled, coverage-guided differential fuzzing** (running seconds per edit) and that ≥30–40% of real semantics-preserving edits remain provable under realistic black-box rules without Kani already settling them; or (b) a clean trial on optimization kernels (like Exact3’s line-break rules) showing that an independently checked `same` certificate with zero wrong `same`s on an external hidden suite lets agents ship measurably faster code unattended without human diff review.

3. **Most valuable thing the draft undersells:** **Two independent agents reading the brief and surfacing their shortest concrete disagreement input** (buried as item 1 of "What combining these makes possible"). Unlike `same`, it directly attacks the hardest unsolved failure mode in AI-authored software—wrong first versions and ambiguous specs—works on new code and behavior changes as well as refactorings, requires **zero proofs**, works on 100% of any language, turns fuzzy requirements into minimal yes/no questions for humans (operationalizing "people review tests and reports, never code"), and permanently captures each answer as a test. (Close second: P’s `steps`/`state` executable crash models replacing 2,700 lines of C simulators with 102 lines and catching 10/11 protocol bugs.)
