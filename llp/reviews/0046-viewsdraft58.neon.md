# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewsdraft58.txt, SHA-256 04c68e103da9f78c1ec179a716e0e809902fce165d49416f2fe0be03cbb1ff34

**Independent Review: Study & Draft RFCs 0046.031–033**

**Material Revisions Needed Before Implementation**
1. **0046.031 (Several inputs):** Clarify that views are `block`-only; leaves use the scalar ABI and cannot accept raw pointers without bypassing bounds guards. Generalize `File.base` to a per-register map so *any* X/W write kills a matching view base, and update `disagrees` to sum per-parameter word counts. State explicitly that Lean's `Equivalent` proves only post-guard equivalence; guard emission, element-count matching, and untouched outputs on failure remain unproved compiler invariants.
2. **0046.032 (BIC/UMOV):** Define `VectorValue` lane-projection rules so `bic.16b` and `orr.16b` compose into `umov x, v.d[0|1]`, and ensure `umov` to Xd clears any aliased view base. Confirm `v0..v7` suffices when interleaving 128-bit halves of four 256-bit sets.
3. **0046.033 (Eight outputs):** Returning a 64-byte `Transfer` across `@export_abi` triggers an AAPCS64 indirect memory return (`x8`), adding stack store/reload traffic and spill pressure under `"memory"` clobbers despite zero heap allocation.

**Comparisons, Allocation & Alternatives**
- Shipping Rust inlines `RegSet([u64; 4])` into `compute_liveness` with zero call overhead, zero per-iteration slice guards, LLVM-emitted `bic`, and register-resident change tests.
- Calling `@export_abi` `transfer` per instruction pays 4 runtime bounds checks, an uninlined boundary (without cross-language LTO), 8 `umov`s, and a 64-byte struct round-trip. A "matched checked boundary" handicaps Rust artificially and cannot justify adoption.
- Measure `exc_targets` frequency first: if rare, an unconditional 4-view kernel wastes loads. Also report `compute_liveness` allocation separately from total emitter allocations.

**How K Can Beat Shipping Rust (Same Guarantees)**
Lift the boundary to the backward fixpoint loop over flat borrowed slices:
- Replace Rust's pointer-chasing `Vec<Vec<(usize, u16)>>` `exc_targets` and per-iteration `Option` scans with flat CSR slices checked once per pass.
- Fuse `after`/`live_in` updates with NEON change detection (`eor`/`orr`/`umaxv`) and conditional stores, eliminating 8 `umov`s and the 64-byte return buffer while preserving exact update order and bounds safety.
