# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrytest61.txt, SHA-256 1df8c02d571aedd4730add087f19b252279881f78cde7a1934ab3afbb607c437

**Independent review — findings**

1. **High — The broad comparison changes multiple variables.** With `broad` enabled, both Rust controls carry through joins. `rows_rust` measures accumulator structure, and `rows_broad` changes carry coverage, handler traversal and accumulation together. `rows_exact` compares four K chains against one Rust chain. Add a checked Rust four-chain versus exact K pair and independently toggle adjacency reuse, handler traversal and chain count. Keep the prior narrow schedule as a historical control.

2. **High — Exception semantics need stronger differential tests.** The shown traversal reads self-edges before mutation and applies definitions before exception unions correctly. However, synthetic join/handler and randomized cases check final closure and pass count without intermediate snapshots. Add original-traversal snapshots for adjacent joins with self-handlers, duplicate handlers masking different registers, and exception-only successors. Exercise register boundaries 63/64 and 255/256. The closure oracle shares graph preparation, so independently compare prepared edges against original successor construction.

3. **Medium — Compact Rust fallback needs coverage.** `check_fallback` exercises flat preparation failures only. Compact Rust converts normal successors with unchecked `as u32` and assumes valid targets. Enforce target bounds before conversion and force both compact fallback paths with reduced limits. Drop partially built buffers before invoking original liveness on edge overflow to avoid overlapping allocations.

4. **Medium — Measurement attribution is incomplete.** Report direct checked, compact optimized and shipping Rust comparisons separately. Compact Rust folds first-use accumulation into preparation and avoids conversion, making it a valuable integrated competitor. Record actual conversion costs, peak memory and paired process-level uncertainty. Preserve raw batch durations before integer division, particularly for three-row runs.

**Isolated placement probes**

The authored assembly’s counter, pointer updates, declared register clobbers and empty-input guard appear consistent. Native vector `memcpy` avoids stronger alignment assumptions. Add independently shortened output slices, offset outputs and surrounding canaries. Verify generated K assembly declares v4/v5 and memory effects correctly. The pinned contiguous symbol supports inspection of direct vector reuse. Solver word matching alone cannot establish persistence through merges.

**Opportunity for K**

Use validated compact row indices, accumulate first-use during preparation, retain native scratch representation, and lower proven four-word views to paired accesses with vector change chains. Preserve exclusive outputs, checked boundaries and exception ordering. Measure each change against equally optimized Rust and shipping Rust independently.
