# LLP 0035 layout graph review — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-12
**Method:** Independent read-only review. The first packet ended at the binding regression heading because of a packaging error. This review covers the research and proposals only.
**Input:** Laser-Graph.nE1EHG/panel/graph.txt, SHA-256 305126ef32b7ac4416307a1b81b8d910bf08378e469cc2d00ac5dc379ce31d95
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation — Run one bounded second pass.** The combined owner addresses the earlier split-acquisition problem and merits further experimentation. Keep Rust in production. The packet ends at the binding regression heading, so implementation details remain unverified.

### 1. Host ownership remains incompletely specified — High confidence

Graph-local preflight closes an important failure window. The separate Rust payload FIFO introduces another. A committed marker without its payload, or a removed marker followed by interruption before dispatch, can lose ownership or misdirect a later callback.

Specify publication, transfer and terminal retirement for both FIFOs. Inject interruption immediately before and after each publication and removal, including callback panic after recursive enqueue and drain. Check surviving aliases, exact destructor counts, FIFO correspondence and cancellation. A trap must invalidate every alias and retire outstanding payloads exactly once.

For experimental progress, establish these invariants within the declared failure model. Adoption requires a complete host failure policy, including partial fragment insertion.

### 2. Prefix processing needs an explicit stop protocol — High confidence

Implement bounded prefixes in both languages. Return committed progress and a distinct stopping reason for exhaustion, empty queue, refusal or host work. Dispatch exactly one host job when it reaches the head, charge it once and release the borrow before callback execution. A refusal after successful steps must remain observable without an implicit retry. Traps yield no usable result.

Preflight checked capacity for `live − 1 + children` on queued parents and `live + children` on direct releases. Credit the parent without removing it prematurely. Append children behind existing work.

Test budgets zero, one and exact boundaries, wrapped full queues, zero through two children, refusal after a nonempty prefix, and recursive callbacks. Compare every observable transition against the scalar model.

### 3. Neither Rust comparison establishes competitiveness — High confidence

The 64-key shipping win reverses to a 21.1% loss against matched Rust. Mixed and burst lose against both. Shipping measures replacement value. Matched Rust shares storage disadvantages while retaining legitimate optimization advantages. Neither isolates boundary cost.

Freeze both baselines. Cross scalar versus prefix processing with parent credit enabled and disabled in both languages. Measure internal run lengths, crossings, allocations and linked code. Add an out-of-line Rust diagnostic control. K could exploit verified contiguous queue bounds to amortize routing and redundant checks while preserving every transition. Give optimized Rust equivalent opportunities.

Require independent confirmation of parity per primary workload, isolated and integrated, against both controls.

### 4. Bounded movement and retention remain adoption blockers — High confidence

The 180,160 retained bytes survive drain. Zero residual bytes after teardown do not establish acceptable idle storage. Test segmented backing with bounded movement, repeated deep-to-shallow waves, sparse survivors, refill and failed growth. Record maximum bytes moved per operation, idle bytes and tail latency in both languages.

**K changes:** Keep existing syntax and private nested records. Centralize tag definitions and validate stale bindings. Reconsider named owner results only if the prefix protocol demonstrates independent need. Defer paged borrowing, compiler layout policy and mandatory inlining.

Proceed experimentally after ownership checks and baseline measurements, carrying unresolved performance and storage gaps forward. This review grants no shipping authorization.
