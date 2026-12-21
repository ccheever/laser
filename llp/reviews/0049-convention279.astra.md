# LLP 0049.017.014, Machine control across Laser languages — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-20
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/convention279.txt, SHA-256 f082cf64af920f64abd88da35de5ed58cbf0c06a9bcabb59a0ffe244c4ddb9b3

**Blockers**

1. `Plan::obligations` requires module identity only for record placements. A private plan parsed against module A can be analyzed against module B with the same function name and register widths but different view permissions. Extend the identity check to private conventions. Test immutable-to-writable substitution through the library API.

2. The build rejection test accepts any failure. This oversized signature already fails public ABI validation, so the test cannot establish that private selection is explicitly prohibited. Use a public-compatible signature, demonstrate successful public construction, then add the private directive and assert the specific rejection diagnostic. Cover providers, nested callers and proof companions.

**Dataflow**

The UMADDL transfer correctly reads all three operands before writing its destination. The accumulator-specific dirty-bit check handles factor aliasing. The reader’s zero-pin subtraction also appears sound because unsigned wrap produces `UINT32_MAX`, which fails the bank bound.

Add independent decoder tests for UMADDL versus SMADDL and UMSUBL, zero-register accumulation, destination/accumulator aliasing, and dirty returns arriving through only one predecessor.

**Simplification**

Represent both conventions as one typed physical signature containing input locations, view identities and a return policy. Derive initialization, return validation and reporting from it. Keep private plans structurally excluded from selection APIs.

**End-to-end**

Exercise linked O2 code with randomized upper halves, duplicate IDs, invalid first matches, partial-word lengths, and `bank=2, stride=2³¹, pos=0` against a one-word slab. Verify caller preservation, including linker treatment of x16/x17.

**Rust comparison**

Compare equivalent optimized Rust and shipping Rust separately, including inlining, caller shuffles, spills and integrated memory costs. Measure paired hit-position and miss distributions with uncertainty. K could eliminate the increment/decrement pair on successful matches, branch directly to miss on invalid inputs, and reject `pos >= stride` before scanning while preserving checked semantics.

Keep Rust in production. No ratification.
