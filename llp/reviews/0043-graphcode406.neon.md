# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode406.txt, SHA-256 619fe6bbdb7c669b4d1eda06da761ffa06764ca149dbeb99c74815caf1b57dbf

**Blockers**
1. **Verification:** Lean 46/46 proves `no_alloc`/`bounds_eliminated`/`no_trap`, not RFC 3629 semantics; differential Rust replay (including an always-true bounds-safe provider) is still missing.
2. **Namespace leakage:** `internalize` strips `pub` from all fragment items before joining, letting K call private Beam helpers (`test_std_utf8_range`) and forcing Lean/codegen to verify and emit dead private code.
3. **Diagnostics:** `join::checked` reports only the first error; `load` omits line numbers on rejected K items (`TypeAlias`/generic `Fn`) and ignores `parse(&k)` errors before name collection.
4. **Call checking:** `operations.rs` gates `explicit_edits` on `span.start < joined_k_end`, risking false triggers on synthetic `0..0` fragment spans and diverging from standalone K-to-K checks.

**Rust comparison & safe K speedups**
Comparing `std/utf8.lsr` (64B-unrolled `v128`, `u32` indices, `bool`, `fuel`) to Rust's scalar SWAR `str::from_utf8` (`Utf8Error`, `usize`, no fuel) is apples-to-oranges; also benchmark `simdutf8::basic::from_utf8`.

Proof-preserving K speedups:
- Hoist the 64B ASCII loop ahead of scalar `b0` dispatch and use reserved `v256_load_u` to avoid misaligned loads and nested-loop re-entry.
- Add `v128` byte-shuffle intrinsics for SIMD multibyte validation.
- Batch `fuel` accounting per vector chunk instead of per scalar step.
