# LLP 0049.019.002, Authored register widths — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/widthcode154.txt, SHA-256 177bae6c60098d833cfa4101c210ae54be2cc4104143932c7cfa95069cc85088

**Verdict:** No false acceptance found in `decode`, `machine`, or `E.narrow`; `sf`-bit decoding, `ORR` register-move aliasing (`rn=31`), pointer non-forgery, and `W`-write clobbering are tight. Remaining gaps are ABI proof coverage, parser asymmetry, and harness regressions.

**Findings & Counterexamples**
1. **P1 — Status (`x0`) omitted from `equivalent`:** `machine` checks `let .lit 0 ← datum regs 0` on `.ret`, but `Trace`/`runWide` omit `x0`; a 64-bit status bug is unproved. `equivalent` also hardcodes `samples` to `0`.
2. **P1 — No dirty-high-bits ABI test:** `transfer.rs` invokes safe Rust (`u32`), never passing dirty upper halves (e.g., `x2=0xdeadbeef_00000001`, `x1=0x1_00000000`) into `combine`’s `W→X→W` chain.
3. **P2 — Harness regression (`run`):** `style=words` hits `exit 0` before `transfer`; `combine` (`#[cfg(combine)]`) is never built or run in either mode.
4. **P2 — Parser asymmetry (`entry.rs`):** `split_once(' ')` misses tab-separated mnemonics (`mov\tw0, #0`), and `word==false` skips `reg(arg)` width checks, relying implicitly on `isa::parse` to reject `add x0, x1, w2`.

**Prioritized Fixes**
1. Model 64-bit `x0` status in `Trace.done`/`runWide` (proving `status=0`) and quantify `samples` in `equivalent`.
2. Add a C/asm ABI probe injecting dirty upper halves into `direct`, `hoist`, and `combine`.
3. Remove the early `exit 0` in `run` and execute both `merge` and `combine`.
4. Split on whitespace and run `reg(arg)` checks for both `W` and `X` destinations.
