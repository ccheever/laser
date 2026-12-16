# LLP 0035 small owner results — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, read-only and ephemeral
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of guarded ID lookup and the proposed native result experiment in LLP 0035 and 0035.002. The result experiments follow this review.
**Input:** Laser-Direct.lLEe6f/panel/small.txt, SHA-256 709cba6409f753d7399a0aae1d8ab23b7813cd9411a000732dd03eed87c7e2e2

**Recommendation — proceed with the private experiment.** The proposed transport is plausible and narrowly scoped. Its performance benefit remains unmeasured.

1. **Separate transport savings from the Rust implementation gap.**
   **Observed:** In the 101-round lookup trial, new K beat shipping Rust by 10.6% on burst while trailing matched Rust by 20.3%. The existing opaque Rust control lacks K’s trap recovery and independent fuel checks.
   **Inferred:** Build both result conventions for the opaque Rust control as well as K. Compare each language against itself, then compare their paired improvements. Keep direct optimized Rust and shipping Rust as independent adoption baselines. This distinguishes a generally cheaper calling convention from a K-specific optimization opportunity.

2. **Verify that packing actually eliminates memory traffic.**
   **Observed:** The native wrapper still passes an output pointer to the generated operation. Earlier Rust inline hints removed isolated wrapper symbols without establishing an integrated improvement.
   **Inferred:** Inspect linked arm64 callers and callees for stack initialization, address formation, output stores, reloads, spills and status branches. Confirm whether the compiler promotes the C local into a register. If its address still escapes, separately test generating the internal operation with a scalar return and a shared cold error path. Preserve every lifecycle, fuel and ownership check. Measure instructions and cycles per successful call alongside elapsed time.

3. **Make the packed representation an explicit differential-test contract.**
   **Observed:** Existing exclusive methods distinguish successful `false` from a trap. Rust checks message routes before native bounds, poison and readiness checks. The existing shared projection also carries an inline hint.
   **Inferred:** Test `false`, `true`, zero and `u32::MAX`, simultaneous error conditions, and a trap after mutation. Compare returned errors, resulting state, subsequent poison behavior and restart against the old emitter on both backings. Require zero payload on failure, unsigned widening before shifting, and status validation before decoding. Test stale artifact combinations in both directions. Avoid accidentally inheriting the shared projection’s receiver or inline hint.

4. **Extend confirmation to the actual adoption workloads.**
   **Observed:** The proposed 101-round confirmation excludes retained, large and grid. The previous retained duplicate interval reached approximately −21% to +13%. The four ownership sections exercise retention and release without timing ID issuance.
   **Inferred:** Add an isolated ID-issuance section and confirm all three primary layouts independently. Predeclare acceptable uncertainty and regression limits. Record paired distributions, duplicate noise, executable text size, peak requested memory and allocation counts. Require repeatable integrated improvement to change the emitter default and affirmative parity evidence against both Rust baselines on every primary workload before adopting the port.
