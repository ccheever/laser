# LLP 0049.017.011, restoring room after a pop, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results after revisions to Rust, timing order and linked eligibility proofs. Before separate layout follow-up.
**Input:** Laser-Ibex3.M7rKdG/panel/reopen214.txt, SHA-256 728a9ee54ae82453dd9de908a909f57baa88b116edc177b2d72734b3ea4517c1

**Verdict:** No remaining soundness or completion blockers for this scoped development trial. Prior feedback is addressed: `renew.rs` now enforces `n <= trail.len()`, `vector/paired.py` counterbalances mode and placement order, and all four linked placements (`front`/`back` × `x6`/`x7`) pass `Eligible.lean`, `Recovery.lean`, and paired timings.

**What we can claim**
- **Proof reuse:** Under a frozen kit, a fresh author changed the termination rank (remaining input) and schedule (reopening the fast path after pops/cancellations), transferred `feed` to `refill` via `Region.transfer` (`align_blocks 16`), and reused the unchanged reader, callers, and proof library across all four linked images using standard axioms only.
- **Runtime tradeoffs:** `reopen` is a workload-dependent tradeoff, not a uniform win. Against `previous` (`batch`), it improves medium/large recovery (`refill`, `retrace`, `walk` at 257/4096: 0.81–0.97×), but regresses on original workloads (1.01–1.36×) and tight `cycle` (1.24–1.33×) from recomputing `w11` on every restart.

**Worthwhile correction**
- Keep `Eligible.lean` framed as a conditional machine theorem at `batch` (assuming the exact window invariant), not an unconditional reachability theorem.

**Rust comparison challenge**
- **No shipping Rust** exists here; no production claim applies.
- **Tuned Rust (`gale.rs`)** is not contract-matched: it uses 4-input NEON, inlines `feed`+`fare`, and elides the first store on double cancellation, violating K's exact write-log guarantee. `retained` adds `write_volatile` barriers, confounding ordered-store cost.
- **Matched Rust (`renew.rs`)** matches the reopening policy, but still allows inlining and store combining without machine-level write-log proofs. K beats `renew` on `pairs` (0.71–0.84×) and large `tight` `retrace`/`refill`, while trailing on `append`/`capacity`/`cycle`.

**How K could beat Rust with the same guarantees**
1. **Incremental window updates:** Update `limit = min(len, limit + 2)` on pop/cancel (keeping `limit` on scalar push) instead of recomputing at `test`.
2. **Cache live top in a register** across `batch` iterations to drop repeated `ldur [x9,#-4]`.
3. **Widen to 4-input batching** (preserving all cancellation stores) or test **fused `feed`+`fare`** with a prefix-sum invariant.

No ratification.
