# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/induction78.txt, SHA-256 2e9943435e3101e2720294abcdabc1c863f9c7b03a1730ca8ac6f52df5eeb26f

**Review & Critical Gap**
LLP 0046.044.003 aligns well with the existing `Visit`/`Budget` proof: projecting zero-based ascending loops (`validate_rows`, `scan`, `pass`) onto remaining steps preserves the abstract fuel theorem, and `pass`→`row` reset matches `add x8, x8, #1` immediately preceding `lsr w9, w7, #0`.

However, **the proposal cannot reach the unchanged solver**: `handler` (`x13`→`w14` by 2) is neither zero-based nor reset immediately after `row`'s debit (`sub x9, x9, #4`). Its bounds are loaded from `graph` each row. Covering `handler` without altering the solver requires two minimal extensions:
1. **Bounded-interval clocks:** Allow `rem = (end - idx) / stride` for any aligned `idx ≤ end ≤ cap` (here `w8`), not just zero-based `idx`.
2. **Scoped child reset:** Replace debit-adjacency with a one-shot reset token on the parent `Clock` (armed on parent debit, consumed at most once per iteration), charging `parent_limit * (cap / stride)` in widened entry arithmetic.

**Minimal Implementation (Resource vs. Functional Evidence)**
- **Resource layer (`Visit`, `Budget`):** Keep `Visit` purely abstract. Add a paid `reset(parent, child)` transition so `Budget` never depends on addresses or data values.
- **Decoding layer (`Clock`, `targets`):** Add an `ascending` mode to `Clock` (debit on `ADD`, grant on width-matched `cmp`/`b.ne` or `eor`/`cbz` with invariant operands).
- **Functional layer (`Index`):** Keep alignment, view lengths, and table invariants (`w13 ≤ w14 ≤ w8`, `w11`/`w12 < w7`) strictly in `Index` and adapter preconditions. Never feed aggregate fuel products into memory bounds.

**Challenging the Rust Comparison & Faster K Route**
The 2.2–2.4% gap reflects a prior integrated K with construction facts; this adapter has no timing yet and re-runs `validate_rows`, `validate_edges`, and `scan` every call. Comparing re-validating K against Rust conflates boundary checks with kernel speed; even against equally specialized Rust, repeated address math and `handler` branches leave performance on the table.

A faster K route preserving all guarantees:
1. **Validate once at construction** into an immutable K-verified graph handle, eliminating per-call graph and edge validation.
2. **Eliminate `scan`** via ownership-guaranteed zeroed scratch, folding initial `uses` seeding into pass 1.
3. **Optimize kernel hot paths** within `Index`: use pointer-strided cursors (removing repeated `add base, x9, lsl #3`) and replace `handler`'s 4-way branch (`cbz`/`subs`/`b.eq`) with branchless SIMD bitmasking.
