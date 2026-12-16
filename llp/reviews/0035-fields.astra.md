# LLP 0035 line field passing — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the line field alternatives, RFC excerpts, implementation candidates and comparison results. Dispositions are in LLP 0035.002.
**Input:** Laser-Fields.tggtZ8/panel/fields.txt, SHA-256 b901a738fcca4804d954882b3efe4e2d0d71a8f1af4ecbbe3973a3a327e2e25d

### Findings

1. **The matched Rust gap is real.** The latest experiment shows K slower on all four workloads, with simultaneous intervals excluding zero. Short is the largest deficit at +10.40% [7.64%, 12.43%]. Rust can inline its producer and eliminate infallible `Result` handling. Retain that advantage in the adoption baseline. Add a separate Rust control with equivalent call boundaries and status handling to attribute the cost.

2. **Keep typed records and the existing ABI.** Neither generated lowering reliably improves performance. Scalar glyph passing regresses short by 2.10%. Named fields make coverage review easier and avoid positional mistakes. The proposed narrow arithmetic appears byte-equivalent, including the six trailing zero bytes per narrow endpoint. Its authoring cost is duplicated publication order across three paths. Require independent oracle tests for every guard boundary, high source bits, signed zero, NaN payloads and partial-budget resumption.

3. **The narrow experiment needs a discriminating control.** Replay, short and long overwhelmingly favor the new guard. Rich largely bypasses it. Add a fixed-seed workload with 50% qualifying glyphs, 25% zero-offset glyphs exceeding 16 bits but fitting 32, and 25% with wider endpoints or nonzero offsets. Run both shuffled and clustered orders at identical glyph counts. Measure branch misses, executable size and paired timings against the unchanged fallback. Retaining that fallback makes this experiment materially different from the earlier unsuccessful variant.

### Recommendation

Proceed with one local narrow-path experiment in both languages. Keep the faster of original and specialized matched Rust per workload. Independently profile short-line metadata and return handling, where the largest deficit remains. Require simultaneous evidence of parity against both Rust baselines on every primary workload, including integrated costs, memory and ownership checks. **Keep shipping Rust in place.**
