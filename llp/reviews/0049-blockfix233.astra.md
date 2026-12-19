# LLP 0049.017.012.000, Independently checked labels — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockfix233.txt, SHA-256 3286994f8658a7a37d34ab2f493a1b3af8b43fbb9e964fbc34221b4feeaba43e

**Both prior findings are addressed. No remaining correctness blocker identified in the supplied verifier. No ratification.**

- **Diagnostics.** `exceptFor` relaxes exactly one obligation while preserving the others, including independent index and count checks. The speculative two-step regression exercises both carry and index attribution and is shown passing.
- **Measurement validation.** `Batch<true>` checks every ordered result pair and the complete edited buffer before timing. Timed executions retain aggregate and buffer checks. This resolves the original cancellation issue for validation runs, although the separately optimized timed specialization remains less thoroughly checked.

The decreasing rank, incoming interval and fact checks, and fresh header environments appear consistent. Caller restoration remains an assumption. The truncated test log establishes four passing tests, leaving the complete suite unconfirmed.

**Rust comparisons.** Include the supplied `score16` implementation, currently absent from the benchmark arms. Separate matched-ABI comparisons from unrestricted inline Rust. `inline8` still pays writer FFI in chain mode. Fusion changes ordered events and shares its implementation with the reference oracle. Report matched CPU features, optimization settings, paired uncertainty across link orders, memory and proof costs. No timings or shipping Rust analogue are supplied, so parity remains unresolved.

**K optimization.** Try a guarded 16-word, four-accumulator reader with paired loads, an eight-word remainder and an independent scalar tail. Preserve bounds, ordered accesses and checked transfers. Keep production Rust.
