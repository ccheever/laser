# LLP 0035 continuing a child list — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent assessment of the trace, proposed changes, controls and measurement design before timing. See LLP 0035 for changes after review.
**Input:** Laser-Drain.tOXsOH/panel/cursor.txt, SHA-256 154829ceabcab7d824e6766ebb448d066b420b9d2fb7c13204ff604c1820b4ba

**Recommendation:** Test A alone, applied identically to both ports, after a decomposition run. Defer B unless profiling shows the body of `complete` exceeds the noise floor.

## Concerns

1. **B's ceiling is small.**
   - [observed] K is +1.73% over matched Rust, and `plan_tickets` already short-circuits two distinct rows.
   - [inferred] B removes about a dozen predicted branches and a six-word zero-fill, likely unmeasurable, like the hold-acquisition attempt.
2. **The cost appears to be elsewhere.**
   - [observed] The port does 1.8–1.9 locates per completion; the original does none yet writes 21–35% more. `check` runs 8.7–14 times per completion.
   - [inferred] Locates and liveness checks dominate, not planning. The columns are undefined, so confirm this.
3. **The Rust comparison is confounded.**
   - [observed] Matched Rust lacks session and poison checks, the original lacks tickets, and no intervals are given.
   - [inferred] The +1.73% mixes checks, boundary and language. Add equivalent checks to the Rust control.
4. **The evidence design is weak.**
   - [observed] Four workloads have zero qualifying events; retained and grid share 6,408/6,837/249.
   - [inferred] Those four are noise controls only, and grid is not independent of retained. Per-workload parity across five arms needs a prespecified multiplicity rule, and isolated continuation runs will overstate gains.

## Memory

- [observed] Only page create/destroy parity is shown.
- [inferred] That says nothing about K ring capacity, the per-row ticket word or peak RSS. Shrinking a stack buffer from 18 to 6 words is not a memory result.

## K correctness and ergonomics

- **Status order:** [observed] The two-row order is head 0, successor 0, then 4. [inferred] B must match it and fall through, not return 0, when count is 1.
- **Redundant apply:** [observed] `apply_tickets` re-validates what planning proved, adding a status 5 after publication. [inferred] B should write rows directly after the enqueue.
- **Host panic:** [observed] The host folds 0 (nothing written) and 5 (half-committed) into one "invalid completion" panic.
- **Ergonomics:** [observed] `complete` has no `certify`, the sentinel and flag masks are bare literals, and rows are untyped triples. A single `grow_ring` is not rechecked against `need`.
- **Truncation:** [observed] The paste cuts off `apply_tickets` and the host tail, so duplicate handling is unassessed.

## Beating Rust with guarantees intact

All [inferred]; only the last is K-specific.

- **Same-page successors** (99.5% on large, about 53% on retained and grid): resolve and revalidate the page once, then do two checked slot updates.
- **Liveness:** Hoist to one check per commit, justified by exclusive page ownership. This needs a proof, and checks stay enabled.
- **Plan return:** Return the plan as a struct in registers instead of `edit FixedArray`, making apply infallible by construction.
