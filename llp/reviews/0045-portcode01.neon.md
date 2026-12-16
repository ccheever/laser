# LLP 0045, Ibex3 in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/portcode01.txt, SHA-256 69da0e5215d86f148ff92859c1bccd8c8fadb5e2782d42cce3891667741e4209

### Compiler Review (Actionable Issues)

1. **`:=` omitted from `begins_after` (`predicates.rs`)** — `expressions.rs` recognizes `:=`, but `begins_after` omits it, breaking both predicates in local bindings:
   ```k
   fn f(x, hi: u32) -> bool:
     a := x in (1, 2)
     b := 0 <= x < hi
     return a and b
   ```
   `a` passes unexpanded and lowers `in(1, 2)` as a call; `b` fails with `"chained comparisons need and"`. Add `":="` to `begins_after`.

2. **Unchecked `lex(s)[0]` in `variable`/`atom` (`predicates.rs`)** — Indexing `[0]` without checking `len() == 1` risks misclassifying any K token that Beam's lexer splits with a leading `Ident`/`IntLit` (or panicking on empty). Use `matches!(lex(s).as_slice(), [t] if t.kind == ...)`.

3. **Raw Beam errors on complex LHS (`predicates.rs`)** — `f(x) in (1, 2)` and `s[i] in (1, 2)` fail `begins_after`, bypassing `membership` and leaking a raw Beam parse error (`in(1, 2)`) instead of an actionable K diagnostic.

No regressions found in `for` loops, `edit` call-site checks, guard-slot budgets, or multi-line byte-table escaping and source mapping.

### Challenging Rust Comparisons & Beating Rust

Comparing K's expanded `(x==A or ...)` and `(b>=lo and b<=hi)` against optimized/shipping Rust `match` is misleading if LLVM lowers Rust's `match` to bitmask tests (`(1 << x) & mask`) or single unsigned range checks (`b.wrapping_sub(65) <= 25`), while K's 16-way disjunction expands into chained comparisons and consumes guard slots.

To beat Rust with identical guarantees: preserve the frontend proof/guard semantics, then lower dense constant `in (...)` sets to a single bitmask test and constant `lo <= x <= hi` intervals to one unsigned-wrap range check in the backend. Combining branchless membership/range lowering with K's proof-eliminated slice bounds and single-ROM byte tables removes Rust's residual bounds checks and branch pressure.
