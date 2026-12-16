# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrydraft61.txt, SHA-256 d37a01d5b8cbc10cedd613e9d3122d08dbcd3747e282617d45249afa068050d5

1. **The decisive comparison is missing.** Take the fastest correct native loop, including its load order, difference reduction, stores and back edge, and reproduce it in K. Compare against the same authored sequence in native assembly and against freely optimized Rust. If native assembly loses, reconsider the schedule. If K cannot express the winning sequence, document the missing control. If K expresses it but emits extra work, isolate lowering or placement. The unbranched Clang prototype settles none of these.

2. **.038 needs an independent binding check.** Lean can prove arithmetic for the intended input map while C constructs a different vector. Derive symbolic offsets in parameter order, including intervening views, before grouping lanes. Require one tied operand per overwritten physical vector, even for discarded writes. Test mutations swapping only C initializers, dropping the tie, or retaining a killed upper lane. Distinguish which failures the proof catches from those requiring compiler or linked-code checks.

3. **.039 controls endpoints but cannot require continuity.** Trace each carried value through the actual merge, including slow-path refresh, pass reset and the next consumer. Count transfers and reloads by dynamic transition class. Median run lengths obscure how much work occurs in long runs. Compare identical bodies with scalar records, continuous vector values and an authored counted loop. A typed carrier alone cannot guarantee placement.

4. **Rust still has a scheduling advantage.** K serializes four XOR reductions into one accumulator. Tuned Rust maintains four independent chains. Try independent K accumulators reduced once per pass, alongside single-scan handlers and validated immutable offsets. Measure each change separately against compact, equally checked Rust. Then compare integrated costs against optimized native and shipping Rust, charging preparation, conversion and preflight where incurred. Shipping gains cannot establish parity with the strongest Rust implementation. Preserve rejection before scratch mutation, self-edge snapshots and budget behavior throughout.
