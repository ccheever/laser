# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/aliendraft66.txt, SHA-256 e32c75a3551978261673976bee01a8756005ab796b9896d63dd50d7eabb22aa9

### Fundamental Flaws & Dangerous Assumptions
1. **Overfitted range rules:** Separate forward, backward, and "previously consumed footprint" rules are tailored to `join.lsrm` (`ldp [x3, #-32]!` then `stp [x3]`). On unseen code (unrolled loops, mixed strides), this breaks; `available = offset` alone mismodels a forward write at a decremented pointer.
2. **Trusted entry axioms:** Replay skips out-of-domain inputs, treating `bind x5 = groups(lo,hi,4)` and `bind w3 = len(uses)` as axioms. Silent narrowing into 32-bit `w3`/`w7` and unverified caller preconditions can mark an unsound boundary "proved."
3. **Misplaced cost focus:** The capacity check is 2,080 of 285,356 interpreted instructions (~0.7%); the 1,095 call boundaries and caller work dominate. Embedding rich cost telemetry in the verifier before native fusion risks optimizing noise.

### Simpler Cost & Evidence
Use one uniform **two-sided byte-span invariant** (`0 <= off`, `off + width <= extent` in mathematical integers) per `(loan, cursor)`, exporting `bind` assumptions as caller obligations. Keep the verifier pure: emit `(insn -> proved | guarded(branch) | open, obligations)` and join externally with plain branch counts.

### Challenging Rust & How K Can Beat It
The 17–20% gap vs. Rust calling trusted assembly is confounded by different callers; beating shipping Rust proves little if layouts or target flags differ. Against *matched, fused, safe optimized Rust*, cutting 1,040 bounds checks won't win—LLVM already fuses loops and hoists many checks.

K can beat optimized safe Rust with identical guarantees via two things LLVM lacks safely: **(1) explicit caller-region fusion** keeping SIMD accumulators (`q0–q3`) and cursors live in author-chosen registers across passes (eliminating 1,095 call boundaries and spills), and **(2) cross-pass borrowed evidence** discharging data-dependent index guards (`cmp w9, w7`) safe Rust must re-check.

### Keep / Revise / Withdraw
- **Keep:** Read-only query, no new K annotations, replay/mutation tests, blind holdout, matched fused safe Rust control.
- **Revise:** Unify spans two-sidedly; export entry `bind` obligations; decouple profiling from verification.
- **Withdraw:** The "consumed footprint" special case and heavy interpreter cost accounting. Test native caller fusion next.
