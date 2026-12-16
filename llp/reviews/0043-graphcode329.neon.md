# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode329.txt, SHA-256 a7147f1f1ab17b4b3732e326b64a36b7c24316b65aa94dcf722216b810a199c7

**Wrong-code regressions:** None reproducible. `record_conflicts` keeps the place vs. computed-value split for whole-record edits (preserving `grid`/`plan` callers while rejecting direct fields and nested edits of a reserved root with `LSR1003`) and rejects every peer use for direct field edits. `must_sequence` and `indexed_write` preserve evaluation and trap order.

**Rust comparison:** Comparing K's staged copy-back against idiomatic Rust `&mut` field borrows conflates trap-atomicity with language overhead. Staged Rust controls are also skewed unless they match K's checked arithmetic, bounds traps, and lack of `noalias` on exported C pointers.

**Faster K, same guarantees:**
- Elide the duplicate bounds check in `indexed_write` using the dominating `.at(index)` check.
- Lower certified `no_trap` internal field edits to direct in-place pointers, avoiding copy-back on large Copy records.
- Emit `noalias` on non-exported `edit` parameters to avoid redundant `must_sequence` snapshots.
