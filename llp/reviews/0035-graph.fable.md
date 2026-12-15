# LLP 0035 layout graph review — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only review. The first packet ended at the binding regression heading because of a packaging error. This review covers the research and proposals only.
**Input:** Laser-Graph.nE1EHG/panel/graph.txt, SHA-256 305126ef32b7ac4416307a1b81b8d910bf08378e469cc2d00ac5dc379ce31d95
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Verdict (advisory; no review ratifies shipping).** Keep Rust. Run the second pass as a bounded experiment, gated on objection 1's measurement. I reviewed prose only: the binding-regression attachment arrived empty and `layout_graph.lsrk` wasn't included.

**1. Prefix processing targets an unmeasured cost, with controls that can't isolate it (high).**
- This section dropped the out-of-line Rust control from the spaces study, where forced calls still left K 20–24% behind.
- Burst uses one default space, so internal runs between host jobs are probably short and its +21.4% may not move.
- Shipping Rust is a weak referent: matched Rust beats it by roughly a third on 64-key, and K and matched (same structures) both give up its bounded chunk movement.

*Test:* first log internal-run-length histograms per workload, and crossings × the cost of a no-op owner call. If that explains under half the gap, skip prefixing. Otherwise give the same loop, one borrow per prefix, to matched and out-of-line Rust against frozen binaries.

**2. The step/result protocol is underspecified (medium-high).**
"Prefix length *or* one host job", read literally, costs two crossings per alternating pair. One call must return units spent, outcome (empty, budget, host job, refusal) and tag/ID. That revives 0035.001's packed-result hazard and the unsynchronised tags.

*Test:* use the existing scalar output slice. Sweep budgets 0, 1, n, n+1 around each prefix; units spent must match the one-step model, and a refusal at job k+1 must report k done. Change one tag on one side only; the build must fail.

**3. Parent credit must be transient, and step-time reservation still lets drain fail (medium).**
Even with credit, a space release can net +1 cell, so drain can grow, move every cell and reach the fatal path.

*Test:* at zero spare with a queued two-child parent, refuse growth, then enqueue an unrelated job. It must refuse, the parent stays at head, and retry yields exclusion then break. A direct release at one spare gets no credit. Compare against reserving fan-out at enqueue; if drain then makes zero allocation attempts, prefer it and report the high-water cost.

**4. The oracle was loosened and marker/payload pairing is untested under interruption (medium).**
The 100,000-op comparison now runs after the full batch, and the reason isn't stated.

*Test:* rerun at budget 1 with an alias reading counts inside every callback, against original Rust. Inject a panic between marker enqueue and payload push in both orders, and cancel mid-drain; every payload drops exactly once.

**Minimum to proceed:** the histogram, the out-of-line control, the per-step oracle and a tag-equality test.

**Adoption gates:**
- Pre-registered parity with matched Rust, isolated and integrated, with a reserved confirmation run.
- Per-step movement no worse than shipping's 4,096-cell chunks.
- Idle backing returned, or bounded by live size.
- Bounded chain traversal per step.
- A failure policy covering callbacks and partial insertion.

**K changes:** none for this pass. Generated tag export is the likeliest first need; reopen owner results only if the slice protocol proves error-prone. Inlining can at best reach parity. The K-only speed lever is proof-backed check elision (105 of 227 sites still checked), so bound it with an unchecked-Rust ceiling arm before investing.
