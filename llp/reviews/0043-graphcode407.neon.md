# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode407.txt, SHA-256 98bd1e15b6d10026f605d4fdfb40f036d69b3f7c1a76aab4d92505c914946cf6

**Review of 0043.039**

Prior panel blockers are challenged or resolved:
- **Scope & entries:** `entry |= f.is_pub` and internalizing fragment bodies match the flat-scope, ≥1 public K function design.
- **Spans & parsing:** `lower_join_input` already fails on `parsed.errors.first()`; `elaborate.rs` sets `joined_k_caller` from `f.header_span.start < end`, so `0..0` fragment spans cannot misfire.
- **Ownership:** `joins.rs` asserts `LSR1003` on whole-record aliasing (`p.left`/`p.right`) and verifies writeback on `p.left`/`q.right`.

**Remaining gaps:** Committed `joins.rs` `replay()` runs 150 native/Wasm cases without Pilot or the always-true mutant (exercised only in the external 70,369-input harness); `load` omits line numbers on rejected `Item::Use` imports lacking `SourceMap` origins.

**Rust comparison & K speedups:** Comparing `std/utf8.lsr` (64B `v128`, `bool`, `u32`, `fuel`) to Rust’s SWAR `str::from_utf8` (`Utf8Error`, no fuel) is apples-to-oranges; benchmark `simdutf8::basic::from_utf8` under matched target features and ABI costs. Preserving `no_trap`/`bounds_eliminated`, K can hoist 64B/16B `v128` loops before scalar `b0`, reuse `v0..v3` via movemask on mixed blocks, use `v256_load_u`/shuffle intrinsics, and batch `fuel` per vector chunk.
