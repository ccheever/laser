# LLP 0049.019.007, Linked callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callproof171.txt, SHA-256 325b47d47ef25eb2e9711298907eee1520ce3aa3d7bd87569c548bd95622a09d

**Verdict:** No critical soundness issue. `CallOp.check` encodings and signed PC-relative relocation checks are exact; `balanced` + `Run` close the previous frame/continuation objection; `Inputs.Mask` genuinely leaves `x7`, spare registers, vectors, flags, and W-argument high halves arbitrary.

**Actionable Findings**

1. **Callee-saved ABI gap in `Run` (High):** `Run` (`Calls.lean`) proves preservation of `sp`, `x29`, `x30`, and `x0`, but omits AAPCS64 callee-saved `x19`–`x28`, `d8`–`d15`, and platform `x18`. `Caller::parse` checks `clobber`, yet `Caller.checked` and `Run` do not (`abi.S` only tests nonvolatiles dynamically).
   - *Action:* Add callee-saved preservation to `Run` (derivable from `CallOp.check`'s `< 18` register bound plus each leaf's `frame.kept`), or carry and verify `clobber` in `Caller.checked`.

2. **Implicit trust in leaf stack isolation (Medium):** `Cpu.back` preserves `sp` and `saved` across `Leaf` by construction. This relies on `ArmBlock` decoding no SP/stack instructions, which is not re-checked in `Calls.lean`.
   - *Action:* Document this explicitly in the RFC's trusted base alongside Mach-O symbol/word extraction (`image::symbols`) and Lean instruction semantics.

3. **Proof scope & memory bounds (Low):** `Checked.checked` quantifies over all `q : Fin 2^32`, `mark`, and arbitrary non-live register state, but remains specialized to the four fixed producer cases and `base = 16384` (while `Through.through` is parametric in `base`). Keep claims bounded to these four cases until the unrelated pair lands.

4. **Negative linked-image control (Low):** `Controls.lean` checks `(reload=false, clear=true)` via `segment`, not as a rejected linked image. Adding one harness check for that linked variant would tighten the RFC's named-failure bar.

5. **Rust & ABI harness (Pass):** `compare.c` and `_dirty` (`abi.S`) properly exercise nonzero high halves, 16-byte canary preservation, and `x19`–`x28`/`d8`–`d15`. Separate `neon.o` compilation is consistent with the RFC's no-speed-claim scope.
