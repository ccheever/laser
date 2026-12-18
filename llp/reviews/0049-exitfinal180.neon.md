# LLP 0049.017.010.002, Passing exits to machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exitfinal180.txt, SHA-256 868c1cedbe3fb92e0b8ce827a0379fb0faa3e81ddf917ea079cea4736d6245d5

**Verdict: no material authority bypass found; one control-asymmetry caveat remains.**

**Verified resolutions**
- **Branch identity:** `exit.rs::check_exit` now verifies predicate/polarity, W/X width, and tested register (`0xff00001f` / `0xfc000000` masks against `exit.fixed`) alongside the decoder-supplied target and conditionality in both `entry.rs` and `inspect/flow.rs`.
- **Scalar flags claim refuted:** `entry.rs` rejects any `site.entering()` (`flags != Flags::Preserve`) before `FrameCheck::step`; public scalar `sets nzcv` cannot reach `FrameCheck`, while `inspect/flow.rs` enforces `site.exports(escape)` on every taken edge.
- **Tests and placement:** Public rejection tests now assert both proof refusal and linked `word 0` mismatch; interior-entry rejection is tested; links are separate and Rust/K loop-offset combinations are checked, including `twice_u32`'s loop header and both iterations.

**Material caveat**
- **Rust `twice_u32` control asymmetry:** `twice.o` retains two extra range checks—`code.get` on step 1 (`0x28: cmp x8, x14; b.ls`) and `pcs.get_mut` on step 2 (`0x70: ccmp x12, x9, #0x2, hs; b.hs`)—relative to K (`twice_walk`/`pair_walk`) and `recover_u32`/`recover_usize`. Treat `twice_u32` as a safe-Rust reference with extra bounds checks, not an instruction-equivalent control. Differential checks on malformed widths and odd capacities are not shown in this packet.

No new production selection or loop authority is established.
