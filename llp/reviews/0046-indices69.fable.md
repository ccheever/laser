# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indices69.txt, SHA-256 4be869e9ac5cca428900b0441fea15e3fdcf8820b57395370c43e62825d63b0c

**Position (not ratification):** make invariants the evidence and inference an untrusted proposer.

**Check.** Verify inductive facts at loop-head cutpoints, one straight-line path at a time, in the closed bit-vector/range/address language. Bounded forward inference fills them in on unmodified listings. An author or K's lowering pins them where inference misses; pinned facts are checked, never trusted. Prefix induction is one schema proved once in Lean: `∀j<i. P(view[j])`, with P closed over the record's fields and immutable extents.

**Soundness.**
- `inductive()` re-runs `edge`, so it validates the worklist, not the transfers.
- `premises()` leaves length registers' upper bits unspecified, yet `edge` assumes the count fits u32. It wildcards a `Test::Zero` field, and `Sub`/`Cmp` show no width. If X-width forms reach it (isa not shown), `subs x5`/`b.ne` on an unextended count is accepted.
- `guarded` depends on `edges[]` order and duplicated predecessors. It also fails at joins, which is why cycle's first two loads are missed.
- `evidence` checks write scope, not permission, and views match by name.

**Simplify.**
- `counted` and `guarded` both fall out of the path checker.
- Solve's bounds need only per-row `start ≤ end ≤ ext(edges)`, both even. Start's evenness is a scalar invariant on w10.
- Contiguity and the final-end test are equivalence facts; keep them out of bounds evidence.
- The scratch-zero scan is a content fact about edits; leave it open.

**Rust.** "Loses after preparation" confounds layout with checking. A fair comparison needs:
- safe Rust only;
- identical layout, validation and limit semantics;
- end-to-end timing;
- cycles attributed to the removed checks.

Well-predicted bounds checks rarely explain a loss, so this RFC alone probably won't close it.

**Beating it.** Safe Rust cannot carry a validation result into later traversals. K can, across every `pass`. The next step is to bind the witness to the read-only loan instead of restarting at each entry.

**Control.**
- Loan premises are the only axioms.
- The checker, fact language and certificate are K's.
- No external solver decides admission.
- A pinned check-free requirement fails the build instead of silently regressing.
