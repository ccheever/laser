# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowscheck89.txt, SHA-256 e8bf434a7c6714948bfb790604f9e3a890085e15fe2fa5ffbf58612dfc66fbab

## Necessary revisions

- **Lean theorem.** `exactAt` derives indirect alignment and bounds, but takes the corresponding walk result as a hypothesis. `Run.walkIndex` covers `ix.columns`, whereas projected tables need not belong to that list. Connect projected walks to the checked clock semantics or explicitly document the additional trusted premise. The theorem establishes arithmetic offsets conditional on canonical registers and physical extents.
- **Timed entry.** `laser_inner` multiplies `v[i]*w` before checking overflow. The probe copies the same potentially oversized lengths into the loan witness. A u64 column length of `1 + 2^61` therefore produces eight bytes and can satisfy `check_local`. Reject overflow before multiplication and add this mutation, or establish the narrower producer invariant explicitly. The existing probe usefully exercises observation-off refusal.
- **Fallback coverage.** Both workloads have exactly one wide function. Every eligible function passes the register-count hint. Consequently neither exercises late speculation failure followed by reconstruction. Add a fixture driving `choose` through that transition and compare both outputs and map against shipping Rust.
- **Performance evidence.** The packet supplies no paired timings, uncertainty, placement results or retained-capacity measurements. The differing batch sizes are intentional. Report each workload separately. `rows_specialized` includes wide scratch clearing, while compact K clears narrow scratch. `direct_shared` uses K for Rust’s fallback. Preserve both controls, but distinguish their effects from independent optimized Rust and rebuilt shipping Rust. Verify what the identical cross-workload byte figures measure.

## Future work

Direct construction and backward expansion are promising. The mixed path increases allocation counts on both workloads. Profile expansion, writer admission and fallback rebuilding separately.

In Arm64, pair successor loads, defer loading handler bounds until needed, and reduce repeated graph-address formation. Investigate carrying validated construction summaries into a handler-free specialization while retaining scratch checks, exact extents and pass credits. Give optimized Rust the same representation and summaries.

Keep shipping Rust pending paired evidence on both workloads.
