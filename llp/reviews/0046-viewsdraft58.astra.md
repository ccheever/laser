# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewsdraft58.txt, SHA-256 04c68e103da9f78c1ec179a716e0e809902fce165d49416f2fe0be03cbb1ff34

**Revise before implementation.** The equations preserve exception semantics. The main gaps are in verification and the cost of returning two sets.

- **0046.031 — Input identity.** Require every decoded load to fit its own view *before* shifting its coverage mask. Otherwise a paired vector load can cross into the next view’s mask region. Derive symbolic offsets and counterexample lengths from validated descriptors, including interleaved scalars. Require guards to dominate every machine load and output assignment on every path. Counting guarded sites cannot establish dominance or correct pointer-length pairing. Test swapped lengths, equal pointers with unequal lengths, and destruction of another view’s base.

- **0046.032 — Vector proof.** Specify little-endian lane projection recursively for both OR and BIC, and prove agreement with the existing byte-vector semantics. Reject unsupported projections consistently across both proof paths. Distinguish machine acceptance from certification. Test destination aliasing either source and preservation of live flags.

- **0046.033 — Placement.** Extend the Lean arity check explicitly and audit every six-element limit independently. Verify the mapping from named fields through register constraints to exported record offsets. Exercise eight results alongside six live inputs, discarded tied writes and caller values live across the block. Measure stack frames, spills, reloads and result copies. Rust allocator counts miss these costs.

**Performance study.** The previous traversal measurements establish no liveness baseline. Record actual successor multiplicities, exception frequency, changed-set rates and iteration counts first. Compare shipping Cargo Rust and equivalently optimized inline Rust separately, including an explicit Rust vector implementation and identical successor-borrowing optimizations. Keep matched calls diagnostic. Bootstrap paired process ratios within link order and report control drift.

K’s strongest opportunity is avoiding materialization. Test a borrowed single normal successor and an exception-free path selected from actual edge metadata. Compare portable K with direct vector result placement under a separately checked output contract. Eight UMOVs may erase the vector advantage. Preserve snapshot semantics on self-edges and both change tests. Keep Rust until integrated parity is demonstrated.
