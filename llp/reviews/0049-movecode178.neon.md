# LLP 0049.017.010.003, Moving machine control flow — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/movecode178.txt, SHA-256 a2666c93283d20dd1b5fa476a98e570efbe2f55f87e6d78d70b1d8a1e5488081

**Material defects**
1. **Unchecked axiom set (`tests.rs`):** `paired_willow_route_preserves_clear_and_rejects_inclusive_limit` only asserts `check.contains("'Willow.rescheduled' depends on axioms")`. Unlike `Plans.lean`, it never checks the axiom list against the allowed set; `sorryAx` would pass silently.
2. **Negative-control conflation (`refusals.py`):** Mutant checks assert only `Route.check ... = false`, which cannot distinguish semantic bugs from checker incompleteness (as shown by `Route.check flags baseImage = false` from `alternate` asymmetry and `fuel=1`/`splits=1` budget refusals). Only Willow’s `Change.lean` proves an actual semantic counterexample.
3. **Fixed-size placement envelope (`Willow/Change.lean`):** `transfer` requires `target.length = words.length`, so any control relayout that changes code length cannot inherit `Placed` without a separate placement proof.

**Soundness, ABI, and binding**
- `Route`, `FlagsLink`, `MatchOps`, `Routes`, `Move`, `MoveEdit`, and `MoveBytes` are sound: control-only `Lead` cannot drop reads or stores, `frame.check` is re-verified on the target, and `cursor` binds linked binary bytes via `--require-linked-entries`. No ABI drift or automatic selection is introduced.

**Rust comparison challenge**
- Across all four batches, `{capacity,flags,moved}_walk / matched_walk` bootstrap CIs straddle `1.000` (medians `0.971–1.022`). The ~8–12% gain is only over `k000_walk` on two batches, not over the ABI-matched Rust control; `moved_walk` slightly regresses against `capacity_walk`.

**Next real barrier**
- `Route` still requires identical data/memory instructions and register assignments (beyond `sub`→`subs32`) plus a pre-existing proof of one machine image. The next barrier is transferring proofs across data/memory rescheduling and register reallocation—or proving each image against a shared abstract CFG—without fixed-size placement limits.
