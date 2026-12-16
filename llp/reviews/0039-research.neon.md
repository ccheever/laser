# LLP 0039, verification research — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter (google/gemini-4-neon), text only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Outer whitespace normalized.
**Method:** Independent single-response review of identical material, no tools or other reviewers’ replies. Author responses are in the research document. Reviewers had no repository access.

## 2026-12-13, pass 1

**Input:** Laser-K-Verification.u2NM6v/panel/research/input.txt, SHA-256 a3708b02b16250bcc924aa64c0f349bc6dd00a19281ec79f820245f16ccba60b

### Portfolio Assessment
The diagnosis is sharp—`roots` proves that locked weak contracts and 0/0 check sites create false confidence—but the portfolio is too broad before RFCs. Only 3 of 40 example files have `ensures` clauses, yet the proposal spans seven verification traditions.

### Five Most Significant Issues (Most Serious First)

1. **Silent ABI emission on failed proofs (correctness boundary):** `laser build --lean --release --emit-abi` emitted runnable C for the unproved `return 0` variant, yet this is treated as an aside. Richer contracts are hollow if release builds bypass verification.
   *Resolution:* Gate ABI emission on proof status (or emit mandatory unverified taint) before adding contract features.

2. **Overclaiming across unclosed trust boundaries:** The Lean theorem covers only the checker IR, excluding source lowering, effect checking, the C/native boundary, the line-breaking extractor, and host invariants (Exact3 tickets). Proving queue or loop models atop an unverified extractor risks certifying models disconnected from executed code.
   *Resolution:* Require an explicit TCB delta per experiment and pair functional proofs with replayable differential checks against emitted C before native proofs.

3. **Unbounded proof cost and author effort:** Verus-style linear ghost resources (13.3 proof lines per code line) and offline certificate search threaten ergonomics before basic loop postconditions are cheap. The 50 ms warm budget lacks kill thresholds.
   *Resolution:* Precommit falsification gates: withdraw if proof lines exceed 1:1 on `roots`-class functions, if irrelevant renamings break proofs, or if tests plus runtime assertions catch the same injected bugs faster.

4. **Scattered portfolio diluting attribution:** Mixing SPARK accounting, Flux inference, Verus queues, Dafny perturbation, offline search, native proofs, and Exposé ownership adds too many variables to attribute results.
   *Resolution:* Serialize strictly; defer model-level and concurrent proofs until local array postconditions succeed on real K consumers.

5. **Unchallenged Rust comparison and missed speed upside:** Deferring to “existing Rust replacement rules” treats verification purely as overhead. Safe Rust pays for runtime bounds checks LLVM cannot always hoist, forces index indirection in graph/layout code under borrow rules, and cannot elide branches from domain postconditions.
   *Resolution:* Benchmark K against idiomatic safe Rust where verified contracts can *run faster* without weakening guarantees: eliding bounds/overflow checks in `roots` and line-breaking, proving slice disjointness for vectorization, and using verified Exact3 LayoutGraph index/ticket invariants to remove checks safe Rust must keep.

### Implement, Simplify, Defer, Withdraw
- **Implement:** (1) Proof-gated ABI emission; (2) SPARK-style claim accounting separating proved clauses, check sites (exposing 0/0), trusted effects, and omitted behaviors; (3) element-wise loop/slice postconditions on `roots` and a second producer.
- **Simplify:** Replace broad perturbation with a fixed bug-mutation suite (like the `roots` variants) plus one renaming/reordering check.
- **Defer:** Flux slice inference, line-breaking loop lifting, offline search, Ibex3 bytecode proofs, and native proofs until local contracts prove cheap.
- **Withdraw:** Verus-style linear ghost queues and Exposé concurrent ownership; at ~13:1 proof overhead, they will fail the second-programmer ergonomics test.

### First Proof Target and Falsification
The first implementation should prove `roots` writes `dst[j] == as_u64(j)` for all `j`, reject the zero-store and omitted-loop mutations, block unproved ABI emission, and elide bounds checks in emitted C. It is falsified if a second engineer needs proof-machinery expertise to edit the loop, if warm verification exceeds 50 ms, or if tests plus runtime assertions match its bug detection and speed at lower effort.

## 2026-12-13, pass 2

**Input:** Laser-K-Verification.u2NM6v/panel/refocus/input.txt, SHA-256 667d3ad648707b2f721779fac2bfe37111b18af6f0b87f20dea2efc2b1f38869

**Verdict:** A **staged pilot is justified only for Experiments 1 and 2**, not yet for Experiment 3’s `CheckIr` extension. The research clearly reproduces the verification gap and keeps scope narrow, but five blockers remain before RFCs.

### Five Significant Issues (Most Serious First)

1. **Unclosed Correctness Boundaries Between Source, `CheckIr`, and Emitted C.**
   `ModuleSoundness.lean` covers only `CheckIr`, omitting the serializer (`witness_stmt.rs`), effect checker, and C codegen—and `--emit-abi` succeeds even when verification fails. Extending `CheckIr` with memory updates while leaving these boundaries unguarded risks overclaiming; differential C tests add evidence, not soundness.
   *Resolution:* Block or taint unverified `--emit-abi` outputs first, and emit a machine-readable trust-boundary report of unproved translations before extending `CheckIr`.

2. **Proof Cost and Author-Effort Fragility in Array/Termination Modeling.**
   Bundling element values, store-trace coverage, frame preservation, and fuel-based termination into the first `CheckIr` extension jumps from scalar checks to quantified memory reasoning. Requiring at most one loop invariant, zero call-site lemmas, and renaming/reordering stability will likely break on the grapheme subrange writer.
   *Resolution:* Decouple value postconditions from termination and store-trace proofs; test a minimal syntactic fill/map pattern first.

3. **No Demonstrated Caller Need (Value Overclaiming).**
   Only three of 40 example files use `ensures`, all constraining counts. Proving full postconditions for `roots` when no caller consumes that guarantee inflates proof and maintenance cost over direct tests without demonstrated return.
   *Resolution:* Require a concrete consumer (e.g., a caller relying on proved grapheme offsets or Exact3 invariants) before starting Experiment 3.

4. **Disproportionate Experimental Overhead.**
   Requiring 30 independent changed inputs per class, 95% confidence bounds on medians, child-process memory tracking, and blind second-author trials for two small loops will consume more effort than the prototype and risk noisy results on 16–322 ms baselines.
   *Resolution:* Use deterministic cold/warm benchmarks plus a lightweight two-author edit check (one refactor, one spec change) for early gating; reserve 30-sample trials for RFCs.

5. **Misframed Rust Comparison and Missed Safe Speedups.**
   Comparing isolated `roots` against safe Rust `iter_mut().enumerate()` tests a case where Rust already elides bounds checks, while forbidding initialization elision or alias hints obscures where verified K could beat Rust *without weakening guarantees*. K can safely outperform Rust via: (a) cross-boundary check elision when a proved producer postcondition discharges consumer validation (e.g., grapheme offset bounds/monotonicity), (b) eliding redundant zero-initialization when write-coverage proves every element is written before read, and (c) removing runtime fuel checks using proved fuel bounds.
   *Resolution:* Benchmark K against Rust on a producer-consumer pair where proved contracts eliminate downstream checks, not isolated `roots`.

### Scope Decisions

* **Implement:** Experiment 1 (build-path characterization, gating/tainting unverified `--emit-abi`, trust-boundary reporting) and Experiment 2 (missing-output hint plus mutation/direct-test baseline) for immediate, low-cost safety gains.
* **Simplify:** The evaluation protocol—drop 30-input statistical trials until a multi-function workload exists.
* **Defer:** Experiment 3 (`CheckIr` array/frame contracts and the grapheme writer) until Experiment 2 proves insufficient and a caller needs the guarantee.
* **Withdraw:** Bundling fuel/termination proofs with the first array-value theorem, and proving write coverage without initialization-elision or caller use (keeping the proposal’s existing withdrawals of ghost state, new solvers, proof agents, and machine-code proofs).
