# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode380.txt, SHA-256 2908afcebed121901c7bbd0aa1c49596fbf6eaf2636fe91a4e6115b376f34969

**Independent Review (No Ratification)**

**Bugs & Repros**
- **Syntax (`choices.rs`):** `Choices::collect` only indexes `depth == 1` and silently merges duplicate `sum S:` blocks in `variants`. Repro: two `sum S:` declarations with distinct variants combine rather than erroring.
- **IR (`constructors.rs`):** `labelled_constructor` runs on in-order grouped sums, emitting misleading `"reordered fields..."` (`LSR0109`) instead of `"pass the payload by value"` (`LSR0105`), and short-circuits on the first label error, hiding later type errors. Repro: `Scan.Parsed(stop: move a, value: b)`.
- **Verification:** `exec_stmts_flow` initializes match `exit` to `bottom`, while the Lean serializer starts `joined_oct` at `oct.clone()` whenever any arm binds payloads. Repro: `match s: S.A(x): r=0; S.B: r=0`—abstract interpreter proves `r==0`, Lean witness loses it.
- **Codegen & Observability:** `labelled_constructor` unconditionally calls `capture_bound` per field, emitting extra locals that bloat C/IR and pressure the 32-variable verifier budget even for pure literals. Repro: `S.V(a: 1, b: 2)`.

**Parity & Safe Speedups**
Comparing K's declaration-order C unions to Rust is asymmetric: Rust reorders variant fields and packs `bool` niches. Because these sums are private, K can safely exceed parity by: (1) alignment-sorting variant fields with `u8` tags; (2) reusing `sequence_before` instead of unconditional `capture_bound` for pure args; (3) eliding checks via verified octagon bounds that LLVM retains.
