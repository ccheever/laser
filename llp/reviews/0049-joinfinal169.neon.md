# LLP 0049.019.006, Linked handoffs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joinfinal169.txt, SHA-256 210596dbb41e7fbd92e21e3dee3d32b505d3e703442c7d41b48b4201267e99eb

**Verdict: Approve (no substantive blockers or incorrect claims).**

- **Arbitrary execution → handoff:** `Joint.join` is genuinely parametric over any matching producer `Witness` (`b`, `slot`, `s`, `w`, `x`), deriving `Connected` for every search position `q : Fin 4294967296` and every compatible consumer state `Args j t`. `Lines.lean` supplies four concrete machine witnesses (`exact`, `large`, `retry`, `invalid`), while the RFC accurately notes this does not prove arbitrary machine producer correctness.
- **Register transfer:** `Wide.finishWith` evaluates `forwarded x` (`X (u.r 8) = x`) at `RET` after epilogue execution. `Joint.forward` connects that post-return register value to `Called j slot (relay j u)` for all `q`, with `relay` clearly scoped as an adapter state specification rather than verified caller code. The Rust test confirms a post-store `mov x8, #0` preserves the slot proof while failing the `x8` postcondition.
- **Second placement:** Inserting `.space 64` before `_gold_fit:` preserves emitted words, shifts both `mainEntry.origin` and `peer0.origin`, and replays the full Lean proof suite cleanly.

Controls in `HandoffChecks.lean` and `linked_pair_*` tests match the RFC's claims.
