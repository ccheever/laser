# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/produce84.txt, SHA-256 70736fdbbb6d5eed3782e41a9a7e1c75a74e0a46e417b504f50bcd1d56361e5a

### Challenging the Rust Comparisons & How K Can Beat Rust
The current comparisons conflate validation cost, FFI boundary overhead, and solver codegen. Shipping Rust (`walk_graph.rs`) builds a `BTreeMap` and explicitly retains array bounds checks inside `solve` even after validation. Meanwhile, on integrated single-use runs, reusable validation saves <1% (0.3–0.5%), yet hinted K still trails the *validating* Rust view by 4.0–4.3% integrated and 13.5–14.2% on replay. Eliminating a post-hoc scan cannot close a 4–14% gap that lives inside the solver and boundary.

To beat Rust with **identical safety guarantees**, K should exploit what Rust’s safe `solve` leaves on the table: use the validated view’s invariants (alignment, range, exact extents) to **elide interior bounds checks inside K’s solver** via verified proofs, while removing cross-language call/LTO barriers. Winning on the hot solver loop beats shaving <1% off construction.

### Draft Review & Sound, Cheap Checked Construction
Deriving a streaming writer from the canonical K validator is a sound instinct: it preserves a single source of truth without caller promises. To make fused construction nearly free in Rust:
- Emit `#[inline(always)]` Rust `push` methods over `&mut Vec<T>` (or `spare_capacity_mut`) that check the record, update private scalar state, then write.
- Because `prepare()` already constructs aligned, in-range offsets and monotonic `edges.len()` bounds, LLVM can fold most inlined K checks directly against Rust’s producer arithmetic—achieving zero-overhead fusion *without* weakening soundness.
- Separate reservation from unchecked-capacity append so failure leaves no partial record or mutated state.

### Better General Solution
Reverse-engineering arbitrary K `while` loops into Rust predicates is fragile—already evident in `valid` needing manual edits (`next > edges.len`) and handling `while end-k>=2` / `+%`. A cleaner general design is a **structured streaming validator** in K (per-record step function + cross-column finalizer) that compiles *both* to the batch scanner and the Rust writer. No heuristic loop recognition, no source contortions, and trivial generalization to other algorithms.

### Top Risks, Controls & Recommendation
- **Risks:** (1) Semantic mismatch between K arithmetic/wrapping (`+%`) and lowered Rust expanding the trusted generator; (2) engineering complexity chasing a <1% integrated ceiling; (3) spec drift from hand-editing K predicates to fit the recognizer.
- **Controls:** Machine-check equivalence between the generated step/finalizer and batch `valid`; isolate solver vs. construction overhead in benchmarks against validating Rust; require a second non-graph workload before keeping.
- **Decision:** **Revise (no ratification).** First close K’s 4–14% solver/replay deficit via verified bounds-check elimination; if fused construction still matters, base it on an explicit step/finalizer abstraction rather than loop pattern-matching.
