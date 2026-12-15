# LLP 0035 constraint-space ownership — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-12
**Method:** Independent read-only design review, one pass. The same packet went to every reviewer for this stage. Review predates the final revision.
**Input:** Laser-Spaces.3epLLs/panel/spaces.txt, SHA-256 `cebc36e92e6775cd1b1e6d66bbaa7f3c371c7ff3c10db18837c36e341d2fc750`
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation:** Keep Exact3 on Rust. Retain the nested-record compiler change as a narrow experiment, revise the port once, and proceed to the next experimental section after validating ownership and baseline measurements. Defer adoption and integrated optimization.

### 1. Ownership across the host boundary remains unproven

`edges` commits the space count before Rust acquires or schedules both dependent edges. An interruption between those operations can leave the graph inconsistent. The lifecycle test establishes normal per-hold behavior but does not establish terminal failure containment.

Inject traps during reindexing, between the two unlinks, after K returns and between the two host edge operations. Catch unwinding through another arena alias. Require either unchanged state before publication or retirement of the entire affected graph. Record exact edge identities and order across nonfinal releases, cancellation, recursive drains and slot reuse.

### 2. The timing harness needs reconciliation

`bench.py` supplies an iteration count. The supplied `burst.rs` ignores it and times one execution. `retain.rs` interprets any argument as dump mode and omits elapsed time. These sources cannot reproduce the stated protocol without additional transformations.

Archive the actual generated drivers alongside binary hashes. Verify iteration counts, warmups and elapsed-time scaling at three batch sizes before interpreting the reserved long run. The proposed order-statistic ranks appear conservative for the stated families.

Instrument space operations per workload. Burst creates default fragments without explicitly interning spaces. If it exercises no table operations, classify its regression as an integration or initialization cost and investigate the unusually variable footprint separately.

### 3. Nested-record admission needs a stronger layout boundary

The memoized recursive walk is reasonable. However, `size > 0` and `align <= 8` alone cannot establish valid native layout. Identify the upstream invariant guaranteeing valid alignment, offsets, containment and checked size arithmetic, or enforce it here.

Test malformed zero alignment, overlapping fields, undersized parents, deep nesting, shared subrecords, sibling handles and mixed-width padding. Include an otherwise valid paged owner to isolate the intended rejection. Preserve flat-row compatibility. Report the offending field path instead of a generated local name. No new syntax is warranted.

### 4. Separate algorithm, representation and boundary costs

Matched Rust wins both direct jobs substantially, but enjoys direct mutation, inlining and cheaper borrowing. Add an out-of-line Rust control with equivalent checked statuses, output buffers and borrowing. Retain optimized Rust and shipping Rust as adoption controls.

Test sparse surviving IDs sharing low bits, adversarial hashes, cache eviction and equal predecessors in both chains. Establish behavior under fuel exhaustion and maximum reference counts.

To beat Rust, first eliminate redundant edge lookup after successful interning wherever normalized input already supplies the edges. Then benchmark compact hot metadata with cold payload storage and checked scalar field updates in both languages. Preserve exact equality, full edge domains, allocation guarantees and coordinated growth. Measure retained allocation bytes after drain alongside elapsed time.

**Confidence:** High on withholding adoption and the harness discrepancy. Moderate on compiler hardening requirements and proposed speedups, pending upstream invariants and profiling. No tests executed.
