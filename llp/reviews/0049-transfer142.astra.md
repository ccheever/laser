# LLP 0049.016.002, Transfer trial code — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer142.txt, SHA-256 fb08046db9b19dea8506e943d8927b45577c0f7149db79d6f964fc624703b021

**Verdict:** The evidence supports retaining the existing structural checks and investigating unrolling. It does not establish a performance case for prohibiting restores, general pinning, or adopting Quad.

- **Measurement scope.** Quad’s paired reductions are correctly stated. They are 17.1–23.7% at 32 words, 19.4–22.1% at 2048, and 7.8–8.2% at 262144. These are exploratory, within-link estimates. The repeat tests run-to-run variability with identical executables. It provides no independent layout replication. Several duplicate-control intervals exceed the equivalence band. Report both bootstrap methods, their different sampling assumptions, and the four-placement limitation. Neither interval provides simultaneous coverage across comparisons.

- **Workload bias.** Every timed length is divisible by 16, so no implementation pays its remainder cost. The complementary offsets guarantee exactly one buffer is misaligned to 16 bytes. Add independently varied alignments, especially both aligned, and even lengths around each unroll boundary. Repeatedly traversing the same 4 MiB combined buffers establishes no DRAM-streaming result. Measure rotating buffers exceeding cache capacity separately.

- **Correctness.** The supplied assembly’s lane arithmetic, length guards, tails and result convention look consistent with the stated ABI. `sample` derives expected results from potentially modified input after execution. Preserve an independent input snapshot, verify immutability, protect both buffer boundaries and test unequal lengths in both directions. Vary bias and mask.

- **Blind edit and inspection.** The new tie restores the bias and fails the seven-word demand as intended. Fused and Twice demonstrate opposite classification errors for a fixed budget. `mov.16b` matching cannot establish restore semantics generally. The redirect fixture changes its expected target to match the mutation. Explicitly demonstrate rejection under the unchanged dispatch policy. Archive blind prompts, compiler hash verification and separate audio-clear evidence.

- **Rust comparison.** Quad beats the iterator here, while all six Quad/SIMD point estimates favor Rust intrinsics. Rust’s generated remainder machinery and serialized vector sequence warrant a stronger control using direct remainder slices and grouped loads. Test K post-indexed paired accesses and a proved countdown using `subs`, preserving ownership, bounds, packet proofs and ABI checks. Record code size and integrated memory costs before adoption.
