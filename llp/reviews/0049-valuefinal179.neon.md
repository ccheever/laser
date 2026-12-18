# LLP 0049.017.010.003, Following values across register choices — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuefinal179.txt, SHA-256 47b6d98c2d08086851cd1758473bbfcf94092407448fba3c75ad0120b8a50f1e

**Proof & Semantics**
- `ValueEdit.replace` and `Willow.Correct` still accept any `allowed : Frame`; `Willow.scratchLimit` is a standalone check, not a precondition of `Correct` or `replace`, so the theorem interfaces themselves do not enforce caller-saved ABI bounds.
- `Certifies` and `Values.published` still prove only existential forward simulation for terminating runs; target determinism and non-termination behavior remain unproved.
- `Reorder.lean`'s stride refutation (`¬ Values.start ... 40`) only refutes that specific cut and fuel bound rather than `¬ Certifies words shortStride`, though the differing second-tile write trace is now proved.

**Harness & Stale-Import Guard**
- `proof_inputs` hashes only `w/"proof"` (excluding `Plans.*`) plus `lean-toolchain`. It does not hash external `.olean` dependencies on `LEAN_PATH` or verify clean upstream builds during `replay()`; it only detects in-run local mutations after `value_proofs`.
- Willow's `compare.py` links all variants in one fixed order with `.p2align 5` and no 64-byte placement balancing or linked-address audit.

**Rust Fairness**
- Native `recover_u32` and `recover_usize` are now independently built and loop-aligned (24/56 mod 64), but `recover_u32` still mixes a `usize` loop index with `u32` `pc`/`limit` (`code[pc as usize]`), retaining potential slice bounds checks absent from the K schedules.
