# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indicescode69.txt, SHA-256 1798037b4291a80aeccffbcbdc580bce3e7821d3e5d9c50a5b8dc46a490a35cd

### Compiler Review: Conditional Bound Candidates

**1. Stale-operand false positive (`State::test`, `Test::Bit`)**
`State::test` queries `before = spans::previous(p.g, pc)` and applies `Cmp(a, b)`, `Cmn(a, 1)`, or `Sub(d, _, _, true)` directly to `a`, `b`, `d` at `pc` without verifying those registers were unmodified since `before`.
- *Counterexample:* `cmp w2, w1; mov x2, #9999; b.lo use`. `mov` preserves NZCV. If `previous` resolves the actual flag producer (per RFC), `b.lo` falsely proves `w2 < w1` for the new `w2`, admitting an out-of-bounds `add x5, x0, x2, lsl #2; ldr w3, [x5]`. (If `previous` only checks `pc - 1`, it violates the RFC's actual-producer requirement.)

**2. Missing bottom state and `Bits` corruption**
`Numbers::limit` silently ignores contradictions (`bound(b, a) < -k`), and `Numbers::equal` ORs `zero`/`one` masks. On a dead branch equating even and odd values, `zero & one != 0`; `Bits::plus(k)` then recomputes `zero = mask & !one`, silently fabricating a residue. Vacuous only while truly unreachable, this prevents pruning infeasible edges.

**3. Width, publication, replay, and evidence gaps**
- Width discipline (`whole`, `headroom` before `AddImm`, `min >= k` before `Sub`, `m.bytes <= 4` zero-extension) is sound. `Validation::walk` properly restricts to immutable 4-byte views, single-entry forward-only bodies, unmodified loaded fields, and exact end (`left == 0` or `r == cap`), avoiding missed-edge publication.
- In `replay.rs`, `SpanCheck::Elements` checks `extent - p >= width * remaining` without `p >= 0`; if `p` is signed `i128`, a negative offset passes.
- Evidence gap: `admits()` re-runs the same `edge()` transfer functions (verifying fixpoint, not soundness); `producers()` dumps all predecessors; replay leaves untaken paths unchecked.

### Rust Comparisons & How K Can Beat Safe Rust
The hand-written solver losing to compact Rust underscores that raw AArch64 alone does not beat shipping Rust, which already hoists simple loop bounds via `chunks_exact` and LLVM vectorization. Fair comparisons require matched algorithms, layouts, and target flags.

K can legitimately beat safe Rust with identical safety guarantees on **data-dependent indirect indexing** (`solver.lsrm`, `swaps`, `chain`). Safe Rust cannot carry quantified cross-slice facts (`∀i. field[i] < len(other) ∧ field[i] % 4 == 0`) from a validation pass to elide inner-loop bounds checks without `unsafe`. Proving immutable-view invariants once—then compiling zero-check SIMD gathers—yields a principled advantage safe Rust cannot match.
