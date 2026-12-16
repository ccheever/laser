# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode342.txt, SHA-256 3c7080558a3a0d5f800c4b74b74d01439432101af8c164645d6a7be814de35a3

**Syntax lowering:** `let read = if indexed(t) { indexed } else { byte_window }` has a mixed-expression hole: `a[0]==1 and b.len>=4 and b.eq_at(0,b"w")` picks `indexed`, sees no scalar before `[`, and falls back to sequential lowering—losing `eq_at`'s guard. Lexical `[".","eq_at","("]` matching is also type-blind, restructuring non-byte methods before type checking.

**Branching & proof exposure:** Restricting `byte_window` to `value()` collapses `if` headers and early-exit `or` guards into a temporary `bool`, erasing `s.len==4` for the body or fallthrough (e.g., subsequent `s[0]`).

**Integration & Rust checks:** The 6650-case Rust harness only tests trap/value parity on six small functions—why both versions pass—missing mixed index/`eq_at` orderings and `or`-chain side effects. Comparing against Rust's runtime-checked `get`/`starts_with` also conflates runtime checks with K's static elimination.

**Performance:** Move short-circuit guard propagation from token rewriting into typed CFG/IR lowering to remove temporary booleans, preserve branch facts, and lift the 32-guard cap. With `bounds_eliminated`, K can outperform Rust's slice checks by lowering fixed-literal `eq_at` to unaligned word loads (`u32`/`u64` compares) without bounds checks.
