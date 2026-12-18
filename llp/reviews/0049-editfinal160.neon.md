# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editfinal160.txt, SHA-256 4ef88f9156175055a9ed2808bc16373381af47cbec7aaac62596aff21d6dda1f

**No remaining actionable blockers** for this opt-in source-model experiment.

The four updates close the prior gaps:
- **Store bound:** `.store` now enforces `checked` (`< 2^32`) on stored values, with a direct `.stuck` regression test for out-of-range `u64` payloads.
- **Code separation:** `Batch` requires disjointness from the 540-byte search image and result slot, and `Committed.preservesCode` proves no write touches `[origin, origin + 540)`.
- **Bad-case inputs:** `compose` covers `¬ i.ok` via `invalid`, and `Trials.lean`/`replay.rs` exercise rejection, decreased limits, misplaced stores, and trap-time writeback differences.
- **Wide arithmetic:** `Math.apply` handles 64-bit checked, wrapping, and shift operations, cross-checked against Pilot across edge cases in `companion_wide_arithmetic_matches_pilot`; `Bridge.lean` guards read-only `u32` entries via `sourceSignature`.

One minor non-blocking note: `Batch.lean` hardcodes `540` rather than tying it to `words.length * 4`.
