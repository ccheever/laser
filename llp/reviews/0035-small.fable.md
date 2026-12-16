# LLP 0035 small owner results — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable, Anthropic subscription, high effort, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of guarded ID lookup and the proposed native result experiment in LLP 0035 and 0035.002. The result experiments follow this review.
**Input:** Laser-Direct.lLEe6f/panel/small.txt, SHA-256 709cba6409f753d7399a0aae1d8ab23b7813cd9411a000732dd03eed87c7e2e2

**1. Rust comparison: use absolute cost per crossing, with the same-session control as the reference.**
- [observed] The old K to matched Rust gap is 126–131% on the sections but 13.6% on insert and 21.3% on burst. On retained, large and grid it is 3–8%, with intervals touching or including zero.
- [observed] The guarded lookup slowed Rust by 30.5% on "one", the single-stable-ID section where K gained 5.3%.
- [inferred] From the timing rows and crossing counts, the gap is about 1.7 ns per call on the sections, 0.9 ns per graph call on insert and 0.8 ns per crossing on burst. That fits a fixed boundary cost, not a slower table.
- [inferred] The Rust section numbers depend on loop-shape optimizations K cannot get behind an opaque call, so percentages against inlined Rust mislead. Gate decisions on the Rust-graph-behind-the-boundary control.

**2. Code generation: the packed return may only move the memory slot.**
- [observed] `method16` passes 19 field addresses plus `a0` and `out` to `call_retain`. That is 21 arguments against eight arm64 argument registers.
- [inferred] Unless `call_retain` is inlined into the wrapper, the new C local `out` still has its address taken and lives in memory, and 13 arguments spill. Confirm inlining in the linked disassembly before timing.
- [inferred] The hint trial's isolated gain suggests the register result matters mostly once the Rust wrapper inlines. Run transport × `#[inline]` as a 2×2 instead of holding hints fixed.
- [inferred] To make K faster with the same guarantees, test one predictable hot-path lifecycle test with a cold path that recomputes the 3/5/1 status priority. If the inner call does not inline, pass `slot` once instead of 19 pointers.

**3. Safety: prove that Rust never decodes a failed result.**
- [observed] The existing path hands C a `*mut bool`, so Rust relies on C writing a valid bool.
- [inferred] Decoding bool as `(pair as u32) != 0` removes that reliance, which is a small safety gain.
- [inferred] Add a test-only build where every error return carries `0xFFFFFFFF` in the low half; any leak shows a decode-before-status bug.
- [inferred] Cover a successful `u32::MAX`, a trap after mutation (side effects stay, session poisoned, `Err(Trap)`), and each status at its priority on both backings.

**4. Measurement: state the expected effect first, because the current design probably cannot resolve it.**
- [observed] The 101-round repeat-binary intervals are about ±2% on insert and ±1.4% on burst and the sections. The 31-round repeat on retained is [−20.6, +12.8].
- [observed] Fusion removed 16,384 crossings on insert and 65,536 on burst, and both intervals included zero.
- [inferred] The per-crossing model predicts about −6% and −2% for those, so that trial was underpowered rather than negative.
- [inferred] The candidate removes no crossings, so expect well under 1 ns per affected call, below the noise floor on insert and burst.
- [observed] The timed section loop runs retain and release only.
- [inferred] Add an issuance-only section so the u32 path is measured in isolation.
- [inferred] Record retired instructions and cycles alongside time, and write down the predicted saving from the disassembly beforehand.
- [inferred] Run the primaries at 101 rounds with a stated equivalence margin; "parity" is currently undecidable there.
