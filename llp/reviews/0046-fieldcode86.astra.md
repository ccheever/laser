# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fieldcode86.txt, SHA-256 60e341755e74f88f82a6e7f59421c691903cddaca26b2ffaf1ee385a6fd2934a

## Findings

**High — Exact execution remains conditional.** The existing block, clock, cap-stability, disjointness and replay obligations appear preserved. However, the packet shows guard generation without showing its placement in every exact and direct invocation. `laser_inner` also ignores any return value from `invoke`. Verify that rejection propagates before entering either body, including repeated calls with changed contents. Require a negative test that observes zero exact-body executions on rejection.

**High — Lean transfer assumes the critical address relationship.** `Run.group` and `Run.wordLoad` supply grouped position and exact loaded-word identity. `coverAt` establishes extent alone. Derive these premises from decoded address formation, block provenance, immutable frame correspondence and load semantics, or explicitly retain them as unverified assumptions. The sentinel transfer itself looks consistent with W-width CMN and distinct B.EQ fallthrough.

**Medium — Source projection needs a freshness invariant.** `project` accepts `SliceLoad` destinations without excluding the induction variable or recorded length locals. If permitted by upstream IR, loading into `i` before its final increment can skip records. Reject such destinations or establish destination freshness independently. The runtime scan limits the consequence but does not establish faithful source projection.

**Medium — Pair identity needs explicit rejection coverage.** Rust determines the second offset by destination equality. Reject duplicate pair destinations and verify that Lean independently decodes both destinations, width, offset and addressing mode.

## Most discriminating negatives

- Valid first lane, invalid second lane in the final row. Repeat with reversed destinations and a two-word layout.
- Smaller address shift, wrong root with identical length, shifted loan, stale cap, and writeback.
- Sentinel on the taken edge, intervening NZCV write, overwritten W/X alias, coincident branch successors, and a first-iteration predecessor lacking evidence.
- Valid first invocation followed by an invalid second invocation over the same storage.

## Performance

Measure old, old+scan and new+scan on identical callers and both layouts. Give optimized safe Rust equivalent validation and opportunities for fixed-row indexing, successor reuse and vectorization. Rebuild shipping Rust separately. Report paired uncertainty, pass counts, integrated costs, memory and code size. K could win by fusing validation into a checked producer traversal and retaining the reverse-walk successor reuse, with equivalent ownership guarantees.

## Limitations

Packet-only review. Two passing cases establish neither negative coverage nor performance parity. No ratification.
