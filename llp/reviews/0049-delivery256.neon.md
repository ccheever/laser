# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/delivery256.txt, SHA-256 e616c5dffb2c14c723caa8bfda528c87748bc123fb1db32f4946cad821a55ba2

**Blockers & Residual Risks**
No Lean kernel soundness blockers appear in `Transport`, `Journal`, `Stamp`, or the new `Route` decoders (`STR`/`STUR W`, `TBZ`/`TBNZ`, `MOVI` are bit-accurate). Three scope/semantic risks remain:
1. **D-half `MOVI` projection**: `Route.extended` decodes 128-bit `MOVI Vd.16B` into a 64-bit D-register write (`32 + dst w`), silently discarding the upper 64 bits. Safe only while no modeled consumer reads Q registers.
2. **Unproven `Frame` and callee reads**: `VMStamp.delivery` assumes `Frame r` at both call sites rather than deriving it from `parse_value`'s prologue, and `Journal.Within` only bounds declared callee writes, not hidden callee reads.
3. **Narrow `VMStamp` coverage**: `handoff.py` only verifies the `out32` ABI (`k_*`, `matched_*`), leaving `mixed`, `expert`, `tuned`, `delegate`, and `shipping` outside the new execution claim.

**Controls & Concrete Tests**
The new negative controls (`overlap` unaligned write, `skipped` initializer, `check_pins`, `EffectChecks` boundary tests) are solid. Add three concrete tests:
- A `VMStamp` control where `Frame r` is violated (e.g., `r 29 ≠ r 31 + 752`) showing `slot` and `saved` alias on `site .second`.
- A `Route` control confirming `STR WZR, [SP, #imm]` writes `0` while `SP` is nonzero (currently only `STUR WZR` is tested).
- A `Journal.Within` control with a 64-bit store straddling the end of `Region` (`a = start + bytes - 4`, `wide = true`).

**More General Solution**
`Stamp.lean` bridges `Journal` to `Slot`/`Stack.visit` via ad-hoc `ws.foldl` equations. Refactoring `Slot.writePolicy` and `Stack.visit` as `Route.Policy` instances connected via `Transport` would eliminate duplicate memory/cell-list proofs.

**Challenging the Rust Comparison**
Comparing `k` only to `matched` Rust is artificial: both pay for the C-ABI `out32` stack round-trip (`STUR`/`BL`/`STR`/`CBNZ`/`LDUR`), whereas `expert`/`tuned`/shipping Rust return in `x0` (`.reg 0`) and use NEON (`LDR Q`). To beat optimized Rust with the same guarantees, K should: (1) pack `(len, ascii)` into `x0` to eliminate the stack slot and status branch; (2) emit 128-bit NEON scanning and extend `Route.State` to full Q registers; and (3) verify the scanner body directly to drop the `Call` contract boundary.
