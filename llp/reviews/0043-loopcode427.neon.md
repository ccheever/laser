# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode427.txt, SHA-256 06808fbda2e5612e3d4f22e3d15ba2d0d8640744e63bc9d06abc10e13f190aa3

No blocking findings.

- **Live locals:** `transfer` exhaustively matches the 3-statement body, restricts written bindings to distinct `U32_TY` compiler temporaries (`is_temp`, non-param, non-project, `!= iv`), and excludes both via `transfer_writes`. Non-parameter `U32_TY` outer locals are only admitted in this plan, are zero-initialized at function entry, and are unmodified by the body. Fast-path exit values for `iv`, `saved`, and `word` match the fallback.
- **Expression substitution:** `g.access` rejects duplicate `site_id`s, validates both widened endpoints, and replaces the store's index entry with `l_{saved}` while returning the checked `uint64_t` expression for the leading `(uint32_t)` assignment. `guarded_indices` is cleared before the fallback.
- **Order:** Guard failure or zero trip count enters the original loop from iteration 0, preserving trap and partial-write order; child checks short-circuit before parent operations.
- **Output gates:** Disabled under `prefix_output`, `guard_ranges`, `force_all_checks`, and `audit_deleted_checks`.
- **Differential coverage:** Covers partial writes, competing/isolated overflow under zero-multiply, descending indices, both overlap directions, and `-O3`/sanitized `-O1`.
