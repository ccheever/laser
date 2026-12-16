# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46a.txt, SHA-256 bc3aa83b344ec271896707f6da3b956897741eb15b46160d786fb2163c59fdad

## LLP 0046 — Independent review

**Blocking issues** include an inverted implementation dependency, ambiguous failure semantics, and insufficient evidence connecting machine validation to the executable being timed. The packet establishes opportunities for investigation. It establishes neither instruction-level causes nor Rust parity.

### Implementation plan

Split P0 into two independent experiments. First, measure direct full-row writes and consumer-specific decoding in portable K. Second, implement a scalar fixed leaf with register validation, linked-word checking and differential execution. Move the necessary parts of .007 and .009 ahead of .002, then add .005 and .006 together. Defer broader storage abstractions until measurements justify them.

### Sub-RFC findings

- **.000 Layout.** Explicit offsets leave padding initialization unspecified. Define whether padding is observable, copied or excluded from equality. Distinguish record size from custom array stride. Test overflow, nested placement and cross-language arrays.
- **.001 Scratch.** Zero committed rows conflicts with observable prefix writes unless commitment and initialization are independently defined. Specify initialized length, reusable contents and error precedence when malformed input coincides with exhaustion. Test the native byte-span limit.
- **.002 Machine body.** Existing validation excludes slices and certified modules. Define a separate validation path and explicit certification boundary. Audit shift and cast totality across K and emitted C. Require exactly one decoded instruction per accepted form.
- **.003 Inspection.** Bind reports to source, target features, build options and executable identity. Distinguish requested instructions from selected and executed implementations. Include fallback reasons and bridge costs.
- **.004 Comparison.** Alternation alone leaves drift and workload-order effects. Randomize paired blocks, report sample counts and paired confidence intervals, and predeclare parity criteria. Validate the actual trusted executable before timing.
- **.005 Lanes.** Population count is permutation-invariant. Even exhaustive single-bit tests cannot establish lane ordering. Add a position-sensitive witness and independently verify scalar reduction semantics.
- **.006 Footprint.** Separate permitted reads from actual reads. Require the trusted bridge to preserve both portable failure paths, including error identity, before entering the leaf. Track pointer provenance through every allowed operand.
- **.007 Registers.** Specify architectural aliases, partial writes, implicit effects and the incoming link explicitly. Test generated callers with live values across the call and verify platform ABI compatibility.
- **.008 Storage.** Width lookup alone may omit operand validation. Establish identical acceptance, failing PC, wire and prefix behavior. Compare a fused boundary consumer that eliminates even the PC column.
- **.009 Words.** Checking a differential binary leaves trusted code unexamined. Verify the exact timed artifact offline, including entry resolution and extent. Perturb linked bytes independently of expected words.

### Beating Rust

Give optimized Rust identical opportunities for direct destination writes, fusion, batching, allocation reuse, target features and inlining. Retain shipping Rust as a separate integrated baseline. Exploit K’s exclusive loans to hoist capacity checks and eliminate intermediate copies with verified bounds. Measure short, malformed, burst and sustained workloads, including retained memory and downstream consumption. Keep Rust wherever parity remains unresolved.
