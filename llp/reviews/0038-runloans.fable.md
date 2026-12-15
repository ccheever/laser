# LLP 0038, Dense run widths — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same dense run draft, code, proof model and first timings. See LLP 0038 for revisions, additional tests and final results.
**Input:** Laser-RunLoans.vM67tq/panel/runloans.txt, SHA-256 4317ba990636cdd6cfede3a7d76d97ced3132ae52402d68e714882a901ccedc6

**Verdict:** I agree with keeping this experimental and retaining shipping Rust, with no adoption and no RFC. I found no soundness defect in the excerpt, but the draft is not yet an accurate record.

## Blockers (draft and evidence)

1. **Gate status is understated.** "Integrated primaries remain open" omits that the section scope fails. `segments_captures` is slower vs ship (+8.45) and plain (+9.92); `segments_spaced` is slower vs matched (+6.89) and plain (+8.45). Dense never fires in either primary, so this change cannot move the gate.
2. **The matched arm is unaudited.** There are no counter rows for the Rust arms. K beats matched by 20–38% on few/many64/many128 with zero dense calls, while on many32 matched ≈ initial K. Either Rust's per-glyph sum is slower or its delay differs; publish counters before citing 19.57%.
3. **The reentrancy test proves little about dense.** The excerpt shows no `#[test]`, and nothing asserts dense was reached, so it passes identically on the general path. Add counter assertions, and explain the 312 vs 313 test counts.
4. **The delay's cost is measured, not hypothetical.** Eager beats K by 42% on many32/many64, 18% on large and 16% on ASCII segments. many64 never validates (97 requests = delay). Only `few` favors waiting (about 1.7µs).

## Correctness and ownership

- **Safety:** K rechecks bounds and absent mask words read false, so a false density claim yields a wrong width, not a trap.
- **Ownership:** identity rests on a live `&'a CachedRun`, so rustc rules out ABA and mutation; the reentrant shaper gets a fresh cursor.
- **Proof gap:** `dense_offsets ⇒ offsetOK` is test-only, and `charged` is accounting, not benefit.

## Beating Rust

The host arm locates the loss. On `many`, host ≈ matched (73.83 vs 74.30), so the gap is the call boundary; on ASCII segments the boundary is 10.7 of 19.6 points. K already wins where per-glyph work dominates.

- **Batch:** make one K call per run that takes the break list and returns at the first refusal with a resume index. This keeps one loan, no callbacks and no retained addresses.
- **Hoist:** establish density when `CachedRun` is built, behind a private field. That deletes warmup, eviction and per-query revalidation without weakening the check.
- **Inlining:** inlining the Rust wrapper will not inline the K body. Test cross-language LTO instead.

## Follow-ups

- **Ergonomics:** bundle `fit/origin/letter/word` and `mask/all_safe` into records, as `CacheEdges` already does across the ABI.
- **Result shape:** `valid`/`measured` encode three states plus one illegal one, and `next` is meaningless on paint.
- **Precondition:** `intrinsic_dense` relies on a comment. Inside a batch call, an opaque witness record could carry it.
- **Error handling:** `.expect` on `intrinsic_run` is inconsistent with `.ok()?` on the dense path.
- **Coverage:** add a workload with two interleaved large runs.

## RFC

Not justified. The only candidate is an exported tri-state return type, if the ABI cannot already carry one; the packet does not show that.
