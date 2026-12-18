# LLP 0049.019.005, Inline machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/inlinefinal164.txt, SHA-256 2db40787164af7bb467493bb490abf8f999dede89d173974d4e44576ee433aa8

**Fixes confirmed (both public and inspected paths):**
- **Labels/layout & frames:** `Helpers::define` rejects `:` in helper rows, `Body::parse` blocks label/align rows with non-empty `calls`, and `FrameCheck::step`/`finish` enforce depth, call-site pairing, and empty-stack exit on both `Entry::parse` and `Plan::obligations`.
- **Budgets:** Unconditional 256 KiB source cap in `Body::parse`, 256-byte iteration-name cap in `Builder::repeat`, and emission-time instruction/byte/work/call/depth caps in `Output::push` and `Expansion::call` (instruction limit may trip first).
- **Flags, nested `out`, dormant arms, closed args:** `Entry::parse` rejects `entering()` flag helpers; `FrameCheck` tracks outer `out` across nested calls; `Helpers::finish` rejects uninstantiated arms; `Helper::bind` blocks `stride(` and uses `expr::constant` with empty labels.

**Blockers:** None.

**Limitations:** `PrefixCall`/`Carry` remain local to PCs 40/47 with an assumed input bound, stale `prior` is caught only by `Carry`, `fit` has no production selection, and zero word changes retain prior Rust losses.
