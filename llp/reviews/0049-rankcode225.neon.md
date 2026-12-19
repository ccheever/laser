# LLP 0049.017.012, Composition through a loop — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rankcode225.txt, SHA-256 009516292708c0283a2558ab16db428a28eb741035c069f18a8c4a6439bb4713

**Compiler Review (Checked Public Leaf)**

The `counted-u32-trace` path is structurally sound: `induct.lean` separates logical slots from physical registers, quantifies arbitrary high halves at every reentry (`widen`), preserves exact ordered read/write effects (`Trip.run`), proves full 64-bit zero status (`Trip.status`), rejects cycles avoiding the cut (`check_paths`), and proves `i < len` bounds by natural induction on `i + n = len`.

**Concrete Issues**
1. **Completeness — loop-invariant scalars (`iterate.lean`):** `counted` resolves `p.body` and `p.result` only against `cut.carried` and `p.iv`. Unmodified scalar parameters or preheader bindings used in the body or return must be redundantly carried through `cut`.
2. **Maintainability — split validation (`iterate.rs`, `iterate.lean`):** Register `< 16` limits and `Nodup` aliasing checks live only in Lean; `Iteration::parse` accepts `w16..w30` and overlapping ABI slots only for Lean to reject them opaquely.
3. **Source extraction — IV shadowing (`source.rs`, `iterate.lean`):** `sourceTrip` permits `body` to rebind `p.iv`. Soundness holds because `Trip.progress` rejects `i ≠ .arg 0`, but failure diagnostics are obscured.
4. **Trust assumptions vs. proved claims:** `order.lean`'s `address` theorem is standalone and unconnected to `Trip.run`'s abstract `Nat → Word` memory (`Cells`). Alignment, `4 * len` allocation extent, disjointness of `out` from `cells`, and native ABI/caller wiring (`runtime_binding_verified:false`) remain explicit trust assumptions—not proved by the leaf.

**Rust Comparison & How K Can Beat Rust**
Comparing K's scalar, two-counter (`index` + `remaining`) leaf against auto-vectorized or hand-fused Rust conflates *guarantee strength* with *code-gen expressiveness*. Shipping safe Rust checks source bounds/borrows without proving linked machine equivalence; LLVM leverages that freedom to vectorize, strength-reduce, and fuse.

**Ranked Advice**
1. **Drop the second counter:** Prove single-counter (`i < len` or pointer-bump) induction to remove one ALU op and register per trip.
2. **Add stride-$k$ / NEON trips:** Generalize `Trip.progress` to stride-$k$ with a proved tail. Because K's ABI already assumes disjoint `out` and alignment, K can omit LLVM's runtime alias-check prologues and beat Rust on short/medium slices under the same machine-code guarantees.
3. **Tighten front-end checks:** Mirror Lean's `< 16` and `Nodup` checks in `iterate.rs`, and pass read-only invariant scalars into `sourceTrip` without carrying them.
