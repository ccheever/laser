# LLP 0038, Refitting a shaped line — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the refit port and Rust comparison. LLP 0038 records the outcomes.
**Input:** Laser-Refit.nYLaVh/panel/refit.txt, SHA-256 587384e1f694c105e7fb2a3a02bf1882458cd2eedf0241e00f8d3326c7eb7013

**Keep the experimental port. Revise the LLP. Retain shipping Rust.** I see no correctness blocker to continuing the experiment and insufficient evidence for a distinct language experiment.

### Correctness and ownership

The transition logic appears equivalent to shipping Rust on reachable states. A failed last choice is excluded, successful probes advance the saved lower bound, and an exhausted interval either consumes the winner or paints zero. This preserves Rust’s search policy even with non-monotone fits. Neither implementation guarantees the largest fitting break.

The adapter correctly preserves the subtle cursor distinction. `WIN` and `REUSE` advance even under `wrap_newline`, while direct `EMIT` remains conditional. Rust retains all owners across suspension, replaces cached lines on `SAVE`, and consumes them once on `REUSE`.

The principal weakness is an unchecked relationship between `Attempt.index`, the midpoint K reconstructs, and the cached owner. K never receives the actual painted index. Add debug assertions at paint entry for index consistency, cache identity and bounds. Test cancellation on subsequent lines, after cache replacement and after emergency switching. The 401 first-line cancellations are encouraging but narrower than the ownership claim. Integrated hyphen and tabs workloads exercise only direct emission.

Lean establishes freshness, shrinking intervals and saved-index consistency for a single natural-number model. It assumes a fresh emergency list and does not establish actual line ownership, machine arithmetic, adapter correspondence or cancellation safety. The 259,842 fit tables provide complementary empirical evidence.

### Ergonomics and syntax

Keep named records and forwarding shorthand. Give the sentinel states named constructors and centralize midpoint arithmetic in a validated helper. The six positional scalars, numeric action tags and repeated modular operators obscure invariants that Rust’s enum expresses more directly. Try library-level improvements before proposing syntax.

### Performance and adoption

The shipping section control is a scalar reconstruction. Its deterministic threshold fits and constant offer permit substantial optimizer simplification. Aligned Rust is the stronger equivalent comparison, and K still loses all twelve sections by roughly 54–120% on default-layout medians. Open no-inline comparisons suggest call overhead without isolating its cause.

Prioritize cross-language inlining, scalar replacement of the result record, and specialization of the common first-fit path. Inspect generated code, eliminate redundant midpoint computation where justified, and retain checked entry points. Benchmark identical optimizations in Rust and replay recorded non-monotone decisions.

All 36 integrated comparisons remain open against each principal control. Memory matches prior K, with eight extra peak requested bytes versus shipping during full operations. Define an affirmative paired non-inferiority criterion before retesting. Require positive parity on every primary workload before replacement.
