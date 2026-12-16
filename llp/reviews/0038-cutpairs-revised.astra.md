# LLP 0038, Revised paired cut checks and LLP 0038.008 — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the revised experiment, timing results and proposed withdrawal of the widening rule for this port. See LLP 0038 for the completed suites and subsequent adapter control.
**Input:** Laser-CutPairs.Es3NC7/panel/recheckcuts.txt, SHA-256 f0975ece5684d21fc3d3318afb298d7e7bdf716f32a4e261165629fe797809c5

**Keep the revised experiment. Withdraw RFC 0038.008 for this use case. Retain shipping Rust.**

- **Correctness and ownership.** No material defect evident. Independent probe schedules preserve mutated-row behavior, and call-scoped immutable borrows avoid stale references. Verify the Rust ABI control receives non-null, aligned pointers even for empty slices. Full-suite results remain pending.
- **Ergonomics.** Direct `u32` comparisons eliminate the widening workaround. The remaining wrapping additions, explicit rejection branches and fixed fuel deserve investigation before introducing new syntax.
- **Performance.** Captured and spaced cuts trail shipping Rust by 33% and 26%, matched Rust by 33% and 39%. Spaced widths regress against both. Integrated parity remains unresolved. The 14% spaced deficit against Rust using the same ABI demonstrates that crossing overhead alone cannot explain the gap.
- **Experimental controls.** Restore the planned two-independent-K-query control to isolate pairing benefits. Match adapter inlining across implementations and investigate the 56% RTL regression where no paired search executes.
- **Beating Rust.** Share identical midpoint loads until probes diverge, then continue independently. Benchmark batching consecutive requests under one immutable borrow, preserving probe order, checked fallback and callback boundaries. Compare equivalent Rust implementations and inspect generated instructions before changing the verifier.
