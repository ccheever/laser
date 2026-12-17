# LLP 0049.002, Linked values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuecode108.txt, SHA-256 5f25057c2d92933aa3c10193994a95724f41ba1e0d05e382360d8dca76521936

**Review of `--value-input` (No Ratification)**

The prototype is cleanly scoped and mostly fails closed (`decodeAt` rejects unknown words, `meets` requires outer `ret`, and `Heap.writes` enforces exact write order). However, it is not ready to ratify: counterexamples and the `braid` transfer are unfinished, and several soundness gaps remain.

**Semantic Bug That Could Falsely Pass & Soundness Risks**
1. **Extra/speculative reads falsely pass:** In the full loop, `ldr x5, [x0]` executes before `cbz x3, done`, reading `left[right.len]` when `right.len < left.len`—a load portable K never performs. Because `Heap` is modeled as a total, initialized map and `allowed` permits any in-bounds read, a machine body with speculative reads of uninitialized, poisoned, or racy words passes `AllInputs`.
2. **Unchecked `EqualLengths` caller boundary:** `value_input()` emits `EqualLengths` for the shortened loop, but nothing ties that premise to `clipped`'s `take_mut(n)`. Pairing that proof with an unclipped caller causes OOB access on `right`.
3. **Emitter/CLI gaps:** `commands()` uses `..` wildcards on `ForCounted`, `Call`, and slice statements, risking silent miscompilation if IR fields (e.g., loop step/inclusivity) are non-default or added later. `value_input()` does not reject duplicate register bindings or `reg >= 16`, and `test_cmd` silently drops `value_input_blake3` when `value_input()` returns `Err`.

**Unmodeled Assumptions**
K-to-IR lowering is trusted. `ValueModel` assumes 8-byte aligned word-only memory, sequential consistency, no stack/FP/callee-saved effects beyond `d < 16`, and a hard-coded `budget` (`16*len + 32`) that may reject valid denser loops. No mechanism yet binds the emitted digest to a verified Lean proof artifact.

**Evidence Quality & Tests Needed**
Four passing replays show feasibility, not refutation power. Needed tests:
- Negative counterexamples (mutated producer, store, branch, initial value, or portable K alone) confirmed unprovable/refuted in Lean.
- A read-footprint test distinguishing K's exact loads from speculative machine loads.
- Completed `braid` transfer without compiler special-casing, stressing `decodeAt` and `budget`.
- End-to-end check verifying the Lean theorem's axioms and matching its input against `value_input_blake3`.

**Challenging Rust Comparisons & How K Can Beat Rust**
Comparing a scalar loop with a per-iteration `bl` against shipping Rust is unconvincing unless benchmarked against `rustc -O -C target-cpu=native` across input sizes and early-exit rates: Rust auto-inlines, leverages `noalias`, avoids speculative reads, and guarantees safety for all callers without per-loop proofs.

K can beat Rust with the same guarantees by:
- Mechanically discharging `EqualLengths` from callers like `clipped` into the region proof, eliminating redundant loop checks where LLVM cannot prove length equality across boundaries.
- Extending `ValueModel` to NEON/SVE and verified frame-free, register-pinned schedules, eliminating spills and heuristic fragility while retaining machine-checked equivalence.
