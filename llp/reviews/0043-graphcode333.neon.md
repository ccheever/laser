# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode333.txt, SHA-256 445c9258278ba0226d0329baf1fd08e4f29efaa724ea33bba507407de6b62028

**Correctness & Fallback**
- The `mod 2^64` signature is sound on `[-i128::MAX/3, i128::MAX/3]`: three-term `i128` sums cannot overflow, truncation is additive, and `verify_farkas_cert` still gates every witness.
- Fallback is overly coarse: an extreme coefficient in `rel[64..128]` disables triple screening unnecessarily, and `goal` exceeding `LIMIT` forces fallback even when summands fit.
- On fallback, `LazyCell` forces `ij` at `c == b`, matching eager behavior; however, `Option<LinIneq>` avoids Rust 1.80 `LazyCell` MSRV and cell overhead.

**Tests & Integration Risks**
- Tests omit empty-`rel` return, triple collisions, `LazyCell` reuse across multiple `c` hits, and `rel3` fallback.
- Only 15.5% combined CPU across seven pairs is reported; per-pair consistency, `engine_core_eval`, RSS, and 10-pair full-sweep gates remain unverified.

**Further Speedups (Preserving Guarantees)**
- Replace the `O(n^3)` `keys[c] == need` scan with a sorted `(key, idx)` lookup for `c >= b`, preserving search order.
- Replace `LinIneq`'s `BTreeMap` with a sorted `Vec<(usize, i128)>` to cut heap allocations in `add_ineq` and `verify_farkas_cert` while preserving canonical order and Lean replay.
