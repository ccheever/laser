# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer249.txt, SHA-256 8fa9b438cae02839e71bee5cfeb2b96b658f7689b3d661c833efa372b956e883

**Blockers & Incorrect Semantics**
1. **Framing and faults:** The inclusion rule `executions(x, F) ⊆ {(b, F) | ...}` assumes `F` is untouched and omits host faults (e.g., Ultra’s broken pipes). Unless `b` models divergence, traps, and partial I/O, providers vacuously pass.
2. **Broken cost composition:** Per-call bounds (`p + w`) miss quadratic retries; O5’s counterexample shows separate work/write maxima miss joint breaches. Use one additive resource ledger plus a caller-side retry rank.
3. **Missing Rust controls:** Comparing against shipping Rust conflates algorithmic, error-path, and flag differences. Lock target-CPU, allocator, and error/cursor parity, separating safe vs. `unsafe` Rust. The planned nonblind VM comparison cannot grant independent credit and risks overfitting to finished artifacts.

**How K Can Beat Rust (Same Guarantees)**
Rust loses on complex schedules (e.g., 4,096–1M widths) because LLVM cannot exploit domain-specific invariants across calls, forcing conservative peels, reloads, and bounds checks. K can beat tuned Rust by verifying whole-schedule machine code directly—authorizing aligned-down pointers, overlapping tails, and delayed writes via static extent proofs—eliminating runtime checks without `unsafe` trust gaps.

**K/O Allocation & Integration**
The 60/25/15 split overinvests in shared semantics (25%) before either language proves end-to-end viability. **Do not move now, and do not attempt shared semantics.** Instead, K should supply a **minimal, syntax-agnostic checker library** (verifying linked words, cut relations, ranks, and resource ledgers)—a more general solution than a shared IR.

**Concrete Tests**
1. *Retry DoS:* Reject a caller looping on zero-length returns.
2. *Mid-I/O fault:* Verify state and resource accounting on broken-pipe traps.
3. *Rust parity:* Match tuned safe/`unsafe` Rust on identical JSON/liveness inputs.

**Decisive Failure & Reversal**
Decisive failure: two independent authors require a new trusted rule for a new algorithm/caller. I would reverse toward shared semantics only if a library-only boundary forces duplicating >50% of the trusted checker to bind K callees into O callers.
