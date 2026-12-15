# LLP 0036.005 writer results, first trial — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.005.
**Input:** Laser-Writer.58xiNM/panel/results.txt, SHA-256 5c10df97fcf773a7cec12cf6e295e70cee0344ad88424b0d106ea515d875848b

**Verdict:** run it as a narrowed diagnostic trial. It cannot produce adoption evidence.

**Unsoundness risks** (the big-M arithmetic itself is exact over ℤ for u32 atoms)
- `contract_goals` also serves `requires`. Adding `Or` there admits the disjunctive preconditions the RFC forbids, so use an ensures-only entry.
- An unsupported clause leaves an empty range in `diag_table.postconditions`. "All goals proved" over it is vacuously true, so record Unsupported explicitly.
- `emit_output_prefix` is public and takes no verdict, and the `native` and Lean-less branches skip the mask. Make the proof a required argument.
- Ordinary builds accept the false `ensures result==0`. Label such clauses unchecked.

**Traps**
- Both writers return after a `while`. Empty-input facts survive the cut only through an invariant like `n ≤ M·text.len`, which one-variable chained cuts will not find. Expect Unproved unless empty text gets an explicit early return.
- `restricted_fast` and `restricted_wrong` fail identically, so the harness cannot yet tell true from false.
- The clauses are vacuous for nonempty text. They catch one of the 30 mutants, which tests already catch.

**Simpler**
- Drop `result>0` as a guard. All three clauses are implications from immutable input lengths; the third is `text.len==0 and offsets.len>0` ⇒ `result≥1`.
- These can be checked by case-splitting entry hypotheses, with no new coefficients.
- Keep the host's positive-count check regardless.

**Required tests**
- True and false pairs per clause on both writers and `count`.
- Guard sums at M and 2M, with coefficient overflow failing closed.
- Disjunction rejected in `requires` and under `not`.
- Native or Lean-less builds with `ensures` refused, and stale masks refused.
- Emitted bytes identical with and without clauses.

**Writing K and Rust**
- Direct fill proves `result==dst.len` and the cursor does not, so the shorter form is also the provable one.
- These proofs are compile-time and leave the 2.804 ns versus 1.813 ns gap untouched. I suspect that gap is call-boundary cost.
- K wins where calls amortize or the kernel inlines into the host. It must never win by deleting host checks on the strength of a proved count.
