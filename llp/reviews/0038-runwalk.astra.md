# LLP 0038, Walking a borrowed run — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the immutable run experiment and the first timing run. See LLP 0038 for test extensions, controls and dispositions.
**Input:** Laser-RunWalk.7G7SYz/panel/runwalk.txt, SHA-256 d992e6e781680760003dcb0800b7954c2eef7755955f05a884aa49c5595440cb

**Keep experimentally. Revise LLP 0038. Retain shipping Rust.**

**Correctness and ownership.** The immutable `&CachedRun` makes identity-based reuse sound under the stated loan. The predecessor check handles backward, overlapping and stale hints correctly. The original summation preserves rounding order. Lean establishes the search equivalence under strict ordering, and 969/969 portable safety sites are sufficient for this experiment.

One contract deserves explicit verification. Eligibility checks joining edges but ignores `s.joining` itself. Establish that every joining mode with both edges clear permits identical reuse under `line_source`. Add differential tests for those modes, nonempty cells with unsafe boundaries, and refusal followed by reentry on the same run. Narrow the draft’s mutation claim to order violations.

**Rust comparison.** Matched Rust is the decisive challenge. Spaced trials beat plain Rust by 17.59% yet lose 9.80% to matched Rust. Both integrated primaries remain unresolved against both optimized baselines. Captured public widths save 6,915 allocator calls against matched Rust without establishing a speed advantage. Report that separately. Integrated spaced uses default spacing, leaving the actual spaced workload untested end to end.

**Next experiment.** Fuse upper-bound discovery with accumulation for strictly increasing rows. Each cluster has at most one glyph. Consume matching glyphs while respecting `hi`, finish locating the stop if cells end early, then validate the upper edge before committing the pen. Preserve the original addition sequence and refusal semantics. Compare equivalent fused Rust.

Spaced provides the cleanest target with 727 successful walks, 593 nonzero hints and zero allocations. Reset changes two variables simultaneously. Separate order revalidation from hint reset before attributing gains. Captures warrant separate profiling of the 3,984 validations and 1,812 refusals.

**Language design.** No new RFC yet. Declaration order was readily diagnosed. Thirteen positional ABI arguments are the stronger authoring concern. Try a named request record through existing facilities and measure its boundary cost before proposing language changes.
