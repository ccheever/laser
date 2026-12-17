# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/extentcode85.txt, SHA-256 043be4c7514cb74d59bc8982b911233e8f724f754268d911791612751bad303f

## Independent review

**Tail proofs — sound construction, incomplete coverage.** Premises 57, 89 and 93 sum to `-old.len <= -4`, sufficient for all four indices. Both path orientations are correct. Checked arithmetic, original premise multiplicities and certificate replay preserve the existing trust boundary, assuming Lean independently reconstructs the same hypotheses and controls omission.

- The first eight triples can all be irrelevant. Premise ordering can therefore determine optimization success. Prioritize triples reachable from the target.
- Worst-case search performs 18,432 edge visits per eligible miss, plus path copying, allocations and certificate verification. Cache paths within an identical hypothesis set. Skip upper-bound recovery when the lower proof already failed.
- Investigate premise 44. The displayed `p` has a 32-bit bound despite the solver’s 64-bit accumulator. Establish whether this is merely shadowed naming.
- Test ninth-candidate and 257th-premise misses, eight versus nine edges, cycles, repeated indices, arithmetic overflow, stale copies and mutated certificates. Verify checked fallback after rejection.

**Inlining — enforcement remains conditional.** The eligibility split preserves the visible shape restrictions and ordinary pre-call guard. The packet does not establish that `requires_unchecked` requires every obligation to succeed, or that forced mode overrides it. Test each requirement failing independently, mixed proved/unproved callers, argument evaluation exactly once, cleanup, committed writes and Pilot/native agreement. Verify rejected imported, machine, public and mutable-input cases. Inspect linked code for actual inlining.

**Performance — comparison unresolved.** The reported deficit predates these changes. Only `solve` executes in timed integrations. Benchmark `run` separately. Cross contracts, placement and witness search against shipping Rust and optimized safe Rust using fixed-size rows, equivalent validation, pass limits, aliasing guarantees and reset costs. Randomize paired runs across both link orders. Report confidence intervals, memory, code size, build cost and integrated results per workload.

**Opportunity for K.** Prove four-word row extents once at loop entry, propagate them through borrowed views, and lower the transfer and change detection to vector operations while preserving successor-read ordering. Independently certify validator-derived indirect bounds before removing their guards. Give optimized Rust the same algorithm.

Keep shipping Rust pending evidence. No ratification.
