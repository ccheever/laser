# LLP 0038, Grouped intrinsic widths — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same grouping draft, code, protocol, measurements and first controls. See LLP 0038 for follow-up tests and dispositions.
**Input:** Laser-WidthGroups.CpT4zZ/panel/groups.txt, SHA-256 c8690467ed40f73ba4f1178e9ac323e0b7ec0885184a7d462620827ec08345f0

**Verdict — withdraw grouping, retain the previous K walk experimentally, and keep shipping Rust.** Proceed to the next experimental section. Record the performance gaps in LLP 0038 and revisit them during integrated optimization.

### Blocking before adoption

- **Performance.** Against optimized plain Rust, capture and spaced segment attempts regress 32.69% and 18.65%. Public widths regress 16.09% and 13.64%. Even matched grouped Rust wins both scopes on both primaries. Integrated results remain unresolved. Neither fewer allocations nor favorable point estimates establish parity.
- **Correctness.** `request` claims to establish single-run coverage even after public edits. `partition_point` requires a partitioned predicate, and inspecting only the next run cannot establish arbitrary overlap exclusion. Specify and enforce the ordering invariant or fall back. Differentially test reordered, overlapping and malformed runs against the scalar implementation.
- **Ownership and replay.** The borrowed inputs and exclusive output are sensible. Establish that the ABI preserves disjointness and lifetimes, that early break selection remains valid across callbacks, and that the scalar cursor remains valid after grouped hits and paint. Exercise every interruption position through the actual Rust loop, including changing callback state.
- **Assurance.** Lean establishes portable safety obligations and an abstract prefix property conditional on classification. The model does not connect request construction, floating arithmetic, ABI behavior or callback replay to the implementation. Keep those boundaries explicit. The independent-walk test shares `walk_window`, limiting its ability to detect common errors.

### Follow-ups for LLP 0034.013

**Best performance hypothesis:** retain the original streaming traversal. Validate strict order once per immutable run, carry a checked cursor across consecutive requests, and specialize the common single-run path without materializing requests. Preserve edge checks, refusal behavior, per-cell floating-point order and indent subtraction. Give optimized Rust the same improvement.

Grouping nearly doubles spaced validation work, prepares 2,718 unused capture requests and increases caller stack reservation by 432 bytes. ASCII regresses without grouping any requests. The controls implicate host preparation and generated caller code, though they cannot apportion causality. Profile linked callers, spills and instruction counts alongside paired timings and memory.

**No language RFC yet.** Named records improve readability, but seven arguments obscure preparation costs and the boolean result combinations invite mistakes. Prefer an explicit completion/paint/retry result and compiler reporting of linked stack costs, copies and repeated validation. Establish a recurring language limitation before proposing syntax.
