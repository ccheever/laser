# LLP 0038, Itemization job — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Itemizer.lDFldV/panel/itemjob.txt, SHA-256 4924af43f9ececa07a575442ef434bc086b57a4778045edbfaf276cd46b57ed6

**Recommendation: revise.** Keep shipping Rust and keep the experiment, but do not land the LLP 0038 text as worded. Nothing here is near parity.

**What we own.** Less than claimed. K owns sequencing, window arithmetic, the accept/reject table, the stitch decision and the mask. Rust still computes every fact K "validates" (char boundary, grapheme membership, same font, cut `left/right/width`, byte→cell) and holds replies, bounds and font across suspension. K checks three host-computed bits, so "run-loop control" is the accurate claim.

**Correctness.** I traced the range, split, tail-resume, stitch, unavailable and zero-reply paths against the original, and they agree. Index bases are consistent: rows are window-relative then absolute, reply endpoints request-relative, the rest span-relative. Terminal phases are sticky, and cancellation is sound because K holds no loans or allocations between steps. Issues:
- **Eager queries:** `ITEM_CUT` evaluates `table[index]` and scalar width on every cut, where the original did so only for an oversize grapheme. `ITEM_REPLY` binary-searches every reply where the original short-circuited.
- **Panic class:** `before_fault` indexes `bidi.levels[at]`. With truncated levels and an open run that looks like an out-of-bounds panic, not "missing directional level"; check against ship.
- **Missing evidence:** the drop-at-every-poll allocation balance is in the method, but no result is reported. Poll placement is matched to prior only, not ship.

**Performance and controls.**
- **Cost model:** the penalty fits about 5 ns per step: short section ~24 ns over 5 steps, early section ~2.3 µs over ~390, brackets public ~3.7 µs over 823 extra calls.
- **Against Rust:** K loses to aligned, the strongest control, on nearly every section, public and scheduled row. The wins over ship come from the scan inherited from prior.
- **Noise:** the duplicate-K column misses zero (early section +5.7 [+1.8, +11.1]), so anything under ~10% is unresolved.
- **Inherited regression:** brackets full at +21.9% against ship belongs to prior (−0.8% against prior).
- **Memory:** the future grows 120 bytes over prior and 256 over ship; the heap table cannot show this because it excludes caller storage.
- **Fairness:** the controls are fair as whole-design comparisons, but two are missing: the same state machine in Rust, and a best Rust with no K at all. `fused.rs`, `direct.rs` and `shape.rs` are not in the packet, so I could not audit them.

**Consolidation.** Right direction, too small.
- **Reach:** merging count with first reply and skipping the final MAP takes single-reply spans from 5 steps to 3. Brackets drops from 1,041 to ~630, still twice prior's 322. Early (one span, 119 replies × 3 steps) is untouched.
- **Constraint:** K must keep deciding BOUNDS, so pass a bounds-known bit and let K decline the reply. Charge before the merged step, never on an empty reply.
- **Beating Rust:** K needs one call per request or poll credit. Lend text, bounds and cell offsets for the call, batch replies, and write masks to a caller slice. Loans still end at return, and validation becomes real.

**Ergonomics.** Replace `event,a,b,c` with per-service exports taking named arguments and returning records. That removes the redundant tag, the dummy slices, the if-chain with EMIT last, and `mask`/`used` parked in job state. Flags and phases share one untyped word space.

**Tests.**
- Golden test for the wire words.
- Wrong-event and stale-rows rejection per phase.
- Malformed replies on integrated multi-span, multi-style, boxed inputs.
- A run ending mid-grapheme with a borrowed table and a tail cut.
- Truncated levels.
- 63/64/65 and 4,096 cells at credit 0 and 1.
- Drop at every poll.
- Step-count ceilings per input.
- Pre-registered deciding comparisons: ship for adoption, aligned for the job's cost.
