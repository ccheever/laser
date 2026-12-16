# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode407.txt, SHA-256 98bd1e15b6d10026f605d4fdfb40f036d69b3f7c1a76aab4d92505c914946cf6

**Correctness.** No remaining material compiler blocker demonstrated. The public-entry test implements the stated minimum. Compact translation checks parse errors before declaration collection. Caller classification uses the function header, avoiding synthetic argument spans. Rejecting sibling field edits matches K ownership. The independent-root test verifies both commits despite an ignored false result.

**Verification.** The reported differential replay addresses the previous semantic gap. Strengthen the mutant assertion: `invalid == wrong` permits one false negative to cancel one missed false positive. Assert that every mutant result is true and every disagreement corresponds to an invalid range or encoding. Inspect native archive symbols directly. Header absence alone cannot establish internal linkage.

**Performance.** Separate matched timings support comparison, but the packet lacks paired measurements, uncertainty and memory costs needed to establish parity. Match target features, range guards and ABI boundaries. Report fuel overhead separately. K could reuse the four loaded vectors after a failed 64-byte ASCII test to locate the first non-ASCII lane, avoiding redundant loads. Preserve bounds proofs and observable fuel behavior, then rerun certification and differential replay.
