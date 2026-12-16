# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode302.txt, SHA-256 795c528d0ebd600a4af6cdf314c0c684986864dfdf129fbc48c9c04bd6e3371f

- **High — `native::rows` can panic.** Signature validation accepts `ty.representation()`, but row validation matches the original `test.ty`. A non-scalar type with an accepted scalar representation reaches `unreachable!()`, losing subsequent entries and JSON. Match the representation consistently and add a regression case.
- **High — `execute` can falsely report expiry.** A child that exits successfully before its deadline is invalidated if the parent observes completion afterward. The 2 ms polling interval makes short overrides particularly vulnerable. Prioritize observed completion and test a fast executable under a short deadline.
- **Coverage — timeout continuation remains unproved.** The next operand is missing. Append a valid passing entry and assert its completed comparison, exact totals and empty stderr.
- **Rust comparison — evidence missing.** The packet contains neither the independent checked prefix-sum oracle nor its wrong-expectation control. Benchmark overlapping independent native builds separately, preserving fresh objects and checked instrumentation. Harness savings establish no K application speedup.
