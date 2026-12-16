# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode327.txt, SHA-256 aa0c99a2ad09058df2bf0909222196a389f95113a0fe2cc774602e2b39d065d5

**Blocker — aliasing bypass on sequenced compound reads (`field_edits.rs`)**
`runtime_args` populates `snapshots` via `expr_root_path(value)`, which only extracts place roots, not compound `PureExpr`s (`Binary`, `Unary`, `Cast`, `RecordLit`). Because `must_sequence` hoists checked integer arithmetic before any later statement, the read becomes a temp hidden from `laws_audit`; `field_overlap` also skips whole-root `edit c:` (`field_edit` only matches `Expr::Field`).

Minimal case (passes instead of `LSR1003`):
```text
fn f(x:u32, y:u32, edit c:Counts) -> u32:
  c.total=x
  return y
pub fn bad(edit c:Counts, edit n:u32) -> u32:
  return f(x:c.total+1, y:bump(edit n:), edit c:)
```
(Same bypass with `f(x:c.total+1, edit y:d.total, edit c:)`.) Fix: walk `value` to record all referenced `Local` ids in `snapshots`.

**Rust comparisons & K speedups**
Comparing against "staged Rust" handicaps idiomatic Rust (`&mut rows[i].f`, `&mut c.total`), which mutates in place with one bounds check. K can match or beat that while preserving guarantees:
1. In `rows[i].f=rhs`, `rhs` is call-free and cannot resize `rows`; emit one bounds check plus an in-place field store after `rhs` evaluates (same trap semantics, no 96B row copy).
2. Pass direct field pointers to `certify no_trap` callees, and emit `noalias` on non-exported K functions where `LSR1003` enforces exclusivity.
