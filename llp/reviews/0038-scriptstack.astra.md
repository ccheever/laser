# LLP 0038, Script bracket stack — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-ScriptStack.rmoz4g/panel/scriptstack.txt, SHA-256 4484ac9d168bb33ba6ab97e2a27273bf96b2751c02ea43abd74f93fb6ea5077e

**Recommendation — Revise LLP 0038 and retain the experimental port.** The design merits further measurement. The supplied evidence leaves several correctness and performance questions open.

### Correctness and ownership

The selector appears faithful to Exact3. Intersections preserve earlier preference order. Neutral cells retain choices. Inherited closers preserve their own primary commitment. The strictly greater end comparison correctly handles openers on run boundaries, including runs beginning before the current window. Unsettled openers cannot override closers.

Partial pops restore each actual key’s previous head and leave the closer unconsumed until its target is removed. Growth, previous-page recovery and charged disposal appear consistent with `Parts`, including an empty retained last page. Add differential tests combining repeated keys, page crossings, history retries, multiple emitted ends and cancellation during disposal. The synthetic wide-history test exercises K’s request protocol but bypasses Rust’s actual history slicing.

The future owns all mutable storage and loans end before suspension. Document that cancelling a deeply nested job can synchronously free arbitrarily many pages. Likewise, publishing a long settled run or filling the final suffix remains unbounded within one poll. Credit equivalence alone establishes no latency bound.

Malformed scalars and several corrupt frames are rejected. Plausible stale heads, historical bytes and mismatched table revisions remain trusted. Keep continuations private and inseparable from their originating job. Lean’s 805 approvals establish limited safety properties. They leave ordering, progress, Unicode generation, ABI correctness and executable behavior unproved.

### Performance and evidence

**Investigate the fused control before final measurement.** On overflow, the pilot implies approximately 71 µs for fused selection alone against 24 µs for fused public itemization. Inspect specialization, inlining, generated assembly and benchmark observability. Verify which selector each executable actually calls. The control generator also depends on different source templates across arms. Record their hashes.

Add optimized safe Rust combining dense heads, fixed choices, direct cell access, an ASCII fast path and batched credits. Aligned retains adapter costs, fused charges each cell, and direct retains tree lookup. None combines all advantages. Include deep nesting, repeated mismatches and long unresolved runs alongside the twelve workloads.

The pilot’s 63% ASCII regression, 22% CJK deficit against aligned Rust, 440-byte bracket peak increase and roughly tripled object text deserve explicit tracking. Preserve raw paired observations across both link orders. Trace ranges and poll numbers omit style, language and complete request identity. Record those too.

### Language and compiler

Try verified ASCII specialization, hoisted table checks, compact shared constants and cheaper scalar borrowing. Preserve ordered intersections and charging. Explore a small sub-RFC for immutable loop-bound snapshots and compiler-proven checked indexing if repeated examples justify it.

Measure clean and incremental builds, table generation, verification, linking and compiler peak memory separately. Measure authoring through comparable changes and debugging effort. Neither authoring nor compilation speed follows from this port. Final timing remains pending.
