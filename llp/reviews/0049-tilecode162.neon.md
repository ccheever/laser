# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/tilecode162.txt, SHA-256 a5e5423eddb1638a6e9df369831ba3b408f65d114af01862190c32e7f17f820d

### Soundness: Continuations & Store Model
- **Continuations (`Nested.lean`, `Names.lean`)**: `Scope.inside?` and `Scope.arm?` are sound because `walk` and `transfer` require real `tick` derivations from entry; wrong `k`/`stop` values fail to match.
- **Stores (`ArmEdit.lean`, `Effects.lean`)**: `ArmBlock.next` rejects `.pairStore`, isolating read-only `ArmBlock.Runs` from `Edit.Runs.store`. `Edit.pair`, `Edit.replay`, and `returns_of_run` soundly bridge ordered `u32` writes to `Returns`.
- **Gap**: `ArmBlock.exec` (`.store`) omits `e.output % 4 = 0` and `e.output + 4 ≤ 2^64`, relying on `Placed` (`ClearMachine.lean`). `Edit.Runs.store` also permits writes overlapping `e.output` (ruled out only post-hoc by `Placed.storage`).

### ABI Slot, Alignment & Tests
- `Placed` (`ClearMachine.lean`) checks `e.origin % 32 = 0`, non-wrapping extents, and disjointness; `advance` cleanly permits final-iteration pointer wrap (`X (p+128)`).
- `Checks.lean` and `overwrite_and_break_match_pilot` cover high-half garbage (`2^63+n`), captured-bound mutation, and `Bridge.lean` rejection.
- **Actionable gaps**: Test `Scope.arm?` (`taken = false`) and `leave` from a nested `counted` loop; enforce `output` alignment/bounds directly in `ArmBlock.exec` (`.store`).

### Rust Comparison & Speedups
- `tuned_clear` writes 64B/iter (`vst1q_u32`), unlike `local_clear` (128B/iter); `natural_clear` (`words.fill(0)`) may lower to `bzero`/`dc zva`, beating `stp` at 256KiB.
- **Faster with same guarantees**: In `clear.lsrm`, replace `mov/and/cbnz` with `tst w1, #31; b.ne`, and evaluate `stnp q0, q0` (non-temporal) or 256B unrolling—both fit `Edit.pair` without weakening `ArmEdit.lean`.
