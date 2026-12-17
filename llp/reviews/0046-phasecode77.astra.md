# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/phasecode77.txt, SHA-256 4ab14d32c22a7a2f132a5c5b19ba564746e7c5bc98db0594054b254af5b06675

**Verdict: the lifetime split looks sound, but the supplied packet leaves one material proof obligation unresolved.**

**High priority — immutable field identity.** `loanOK` checks that scan and reader are distinct immutable bases. It does not visibly establish that they refer to the same original view. `copyOK` establishes individual provenance, and equal traversal lengths establish coverage, but neither establishes equality of contents across separate arguments.

Consider two immutable, equally sized streams whose first records are `[0,7]` and `[1,7]`. Validation of the former establishes two clear low bits. An `ldp` from the latter actually produces `w11 = 1`. Transferring the alignment fact would therefore be false despite exact traversal counts and balanced cursor budgets.

If the omitted immutable-field guard already requires identical resolved roots and starting offsets, this objection is discharged. Otherwise, require that equality explicitly in replay. I cannot establish end-to-end acceptance from the excerpt alone.

**Register lifetimes.** I found no independent counterexample in the supplied handlers. Both `lsr w2,w3,#0` instructions zero-extend the unchanged input. The first countdown consumes its own logical budget, and the second initializes a distinct one. The backward-edge restriction prevents resurrection. The early W-width zero test legitimately establishes positivity for both normalized counts. Preserve regression tests for initialization bypass, backward reentry, and overlapping masked initialization.

**Challenge the Rust baseline.** A two-pass Rust handler artificially favors the proposed comparison if equivalent Rust can validate and accumulate in one pass. Benchmark optimized, single-pass Rust alongside shipping Rust and the proposed K implementation.

**Faster K route.** Keep the original return vectors intact and accumulate into temporary vectors while validating each record immediately before its indexed load. Commit the accumulators only after successful exhaustion. Invalid input returns the untouched originals. This removes the second edge traversal and the immutable-field loan while preserving failure semantics. Swaps still require validation before mutation.

Measure paired timings, uncertainty, and memory costs across valid, early-invalid, and late-invalid workloads. Retain Rust until parity is established.
