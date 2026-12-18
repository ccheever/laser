# LLP 0049.014.002, Schedule proofs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedulecheck135.txt, SHA-256 6fa93c86675245508349e598ec01d4c406ffa84b211bda760aa790d32be0e785

**Frozen evidence (`ff5253f` / compiler `61571ceb3`)**
The attached logs supply the baseline, control, and stale-evidence checks missing from the first packet. Baselines proved cleanly (`SlideProof` 2.86 s, `ScanProof` 12.117 s) using only standard axioms (`propext`, `Classical.choice`, `Quot.sound`), well under the 60 s ceiling. `driver.log` confirms all six stale-evidence and link-tampering refusals on both workloads. `tests.log` confirms five equivalent edits proved and 21 negative cases refused without executing changed images (`high` at query time; 20 in Lean at the expected theorem and error class). After the `ff5253f` freeze, the independent `delta.lsrm` proved with zero application-proof edits (3.086 s), alongside local `early.lsrm` (17.407 s) and `placed.lsrm` (2.713 s).

**Revision soundness and scope**
The subsequent diff is sound and does not expand the original claim:
- **Core semantics untouched:** `EditBlock.check`/`follows`/`block`, `EditOutcome`, and the proved theorem interfaces (`Direct.AllEdits`, `Direct.ConnectedTo`) are unchanged.
- **Untrusted hints only:** `Arm.cleared` (using `RegionCredits.vectorWrites`) and `Arm.argument` in `ScanArm.lean` only propose register indices for `At`/`liveZero`. Misidentification can cause brittle refusal, never unsoundness, because `Arm.block` still verifies the exact decoded image.
- **Epilogue fuel:** Replacing hardcoded `2` with `code.span` in `SlideProof`/`ScanArm` only generalizes the existential fuel witness for `Arm.run` (allowing epilogue instructions such as `movi v31.16b, #0` in `rebound.lsrm`).
- **New negative probes:** `newguard.log` verifies refusal of wrong branch target (`target`, 6.81 s) and direct Lean `partialW` rejection independent of the compiler (`opaque`, 4.267 s).

Keep `rebound.lsrm` and the `ScanArm`/`EditBlock` generalization strictly separated from the `ff5253f` freeze evidence. Full revised regressions and `crossed` digest checks remain underway; no ratification or performance claim is made.
