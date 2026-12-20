# LLP 0049.017.014, Machine control across Laser languages — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/delivery256.txt, SHA-256 e616c5dffb2c14c723caa8bfda528c87748bc123fb1db32f4946cad821a55ba2

**No blocker found for the narrowly stated modeled transport theorem.** Three issues remain before strengthening the execution claims.

1. **Caller execution does not establish scanner correctness.** `VMStamp.Delivered` requires `Frame` but permits arbitrary cursors, lengths and returned counts. With length 9, cursor 3 and successful count 7, the first caller passes with cursor 10. Add a separate corollary requiring a valid slice, nonwrapping address arithmetic, the `< 2³¹` entry guard and a bounded provider result. Test oversized counts, cursor underflow and wraparound. Failure destinations are conditional observations. The matched Rust provider always returns zero.

2. **The overlap control is mislabeled.** `0xb818d3a0` stores at 1661, overlapping three bytes of the result at 1660–1663. Use `0xb818f3a0` for an actual one-byte overlap at 1663. Retain both controls. The skipped-initialization witness also uses SP 80, outside `Wrapper.Room`. Repeat with SP 96 and observe address 24.

3. **Capture validation admits vacuous evidence.** An empty leaf hex string passes `capture`, and an empty prior interval passes `validate`. Require nonempty expected leaf bytes, exact prior interval lengths and exactly two declared calls. Add truncation controls.

The new STR/STUR, TBZ/TBNZ and projected MOVI decoders look correct. Rejecting register 31 for bit tests is conservative. `Stamp.Installed` now shares the output witness, although callback compatibility still requires the exact declared write sequence. A general post-memory equivalence lemma would permit equivalent summaries across languages.

**Rust comparison:** Identical caller windows isolate ABI effects. They establish no advantage over optimized or shipping Rust. Experiment separately with register-returning packed results and bounded SIMD classification using first-stop masks and prefix-only ASCII reduction. Give optimized Rust identical opportunities. Measure paired leaf and integrated workloads, uncertainty and memory costs against shipping Rust.

Packet-only review. No execution or ratification.
