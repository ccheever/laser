# LLP 0049.017.011, moving data across branches, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results after the split replay and revised labels, controls and diagnostics. Before the reachable reader test.
**Input:** Laser-Ibex3.M7rKdG/panel/motion212.txt, SHA-256 545110e9fe7d547fe3df1ab5056ce49ec484fd09616effc6cd9a2b1b0df7acd7

### Soundness & Revisions
No soundness blockers remain in this narrow scope. Prior review findings are resolved:
- `Region.Valid` now requires `(ps.map Prod.fst).Nodup`, verified negatively by `Motion.duplicate`.
- `ReaderSchedule` uses K labels (`combine16`, `combine4`) on both readers, removing hardcoded offsets.
- `BlockReport.issues` is separated from proof authority and distinguishes budget exhaustion, decode failures, unsupported ops, and first diverging words.
- `ReaderTests.guards` proves `¬ subgraph` for both threshold-comparison bugs and clobbered flags on exact-length (16 and 4) inputs with no readable suffix.
- `early.log` confirms the full four-link replay (`front`/`back` × `x6`/`x7`), `audit.py`, `ReaderControls`, `Boundaries`, sanitizer runs, and placement checks with standard axioms only.

Withdrawing `early.lsrm` as a runtime change is justified: the 257-element reader still regresses ~0.8–1.3% across placements. Remaining adoption risks are manual port/fuel selection, potential exponential branching in `BlockTree`, and pending cold-build cost measurements.

### Challenging Rust Comparisons
No shipping Rust exists for Trail. Neither Rust comparator is apples-to-apples with K’s exact-ordered-write (`Edit.Runs`) contract:
- `tuned_settle` (`gale.rs`) uses `unsafe` 4-wide NEON, inlines `feed`+`fare`, and elides intermediate writes on cancelling pairs (`*base.add(used)=q2` skips `q0`).
- `matched_settle` (`matched.rs`) also inlines `feed`+`fare` (eliminating `Receipt` and ABI call overhead) and explicitly permits store combining, even though current codegen still emits `str w16` before `cmp w16, w15`.

### How K Could Beat Rust (Same Guarantees)
1. **Fuse `feed` + `fare`:** Maintain a running `total` in a register during `feed` (`+(x&255)+1` on push, `-` on pop). This preserves exact ordered writes while eliminating the second pass over `trail` and cross-function call overhead.
2. **4-wide NEON append & window reopening:** Use 4-wide NEON stores on non-cancelling runs and reopen the capacity window after cancellations recover slack, closing the ~1.31× `append`/`capacity` gap without weakening write-log guarantees.
