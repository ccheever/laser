# LLP 0049.014.002, Schedule proofs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedulescode135.txt, SHA-256 4ac45ed78eff4e81a6c1c07851340feb8651b01de3739ee436c0eee38b9ffa4e

**Proof Integrity**
`EditBlock.lean` is sound: `check` enforces fetched-PC stepping, memory permissions, and no interior branches; `follows`/`block` lift it to `Arm.run` with no extra axioms. Both candidate logs are clean: `SlideProof.log` (`delta.lsrm`, 12 words, 3.086 s) and `ScanProof.log` (`early.lsrm`, 41 words, 17.407 s) depend only on `[propext]` for `matchedImage`/`decoded` and `[propext, Classical.choice, Quot.sound]` for the theorems. Both `Direct.trial.words` lists match their `.lsrm` sources, and preserved registers (`x19`, `v8`) remain outside `decodeAt`.

**Scope & Hidden Per-Schedule Work**
Zero proof edits were needed for `delta.lsrm` (reordered loads, renamed scratch, reassociated arithmetic) or `early.lsrm` (moved countdown, rematerialized loop zero, renamed registers, interleaved loads/stores). However, reuse is narrower than general schedule freedom:
- `ScanArm.lean` hardcodes GPRs `0..4` (unlike `SlideProof.lean`, which uses `Arm.argument`).
- `accumulator` assumes the *first* `.clear` in `code.ops` is the running sum; clearing a zero-temp first breaks it.
- `liveZero` hardcodes `v1` specifically; a pre-loop zero in another register fails.
- Both proofs hardcode the exact CFG cut count and a 2-instruction epilogue (`refine ⟨2, ?_⟩`).
- `ScanArm` remains tied to the `uaddl`/`uaddw` tree decomposition.

**Evidence Driver**
`run.py` binds replay JSON, value-input units, and `Direct.trial.words` via BLAKE3 and `matchedImage`. `controls.py` and `driver_tests.py` cover query refusals, stale digests/images, and semantic mutations, though `controls.py` only mutates `slide.lsrm`/`tree.lsrm` and omits an unsupported-opcode control.

**Feasibility**
`Arm.block` removes hand-stepping cleanly for fixed-CFG schedules, but `ScanProof` (17.407 s, `maxHeartbeats 2400000`) shows `simp`-based symbolic execution is already heavy on a 41-word body.

**Blockers**
1. **No soundness blockers** in the reviewed proofs.
2. **Evidence gap (review blocker):** logs for `controls.py`, `driver_tests.py`, and baseline `slide.lsrm`/`tree.lsrm` runs are absent from this bundle, leaving negative controls and regression checks unverified here.

**Next Steps**
- *To complete review:* provide `controls.py`, `driver_tests.py`, and baseline logs from `ff5253f`.
- *To broaden reuse:* use `Arm.argument` in `ScanArm.lean`, generalize `liveZero`/`accumulator` beyond `v1`/first-clear, and derive epilogue fuel from `code.ops.length - code.pc k`.
- *To scale:* test rebound-register schedules and profile `ScanArm` `simp` cost before larger unrolls.
