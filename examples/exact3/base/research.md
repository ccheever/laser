# Shared foundations experiment

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Exact3
**Author:** Codex
**Date:** 2026-12-14

[observed] The branch starts at aa7cf859, a rules commit on compiler
af0e038d. This lane has no shipping crate. The brief bars external
reviews, so Astra 6.3, Fable and Neon seats stay open.

[inferred] Use fixed widths per [0041.004](../../../llp/0041.004-target-sized-integers.rfc.md#one-decision-before-verification)
and direct result checks per [0037](../../../llp/0037-writing-k.research.md#results-and-decisions).
For each section time one named native release workload from its
differential harness with reused inputs and consumed results. Alternate
order across nine pairs after warmup, add a second Rust run for noise.
Report nanoseconds per batch, median paired relative change and range.
Include the generated boundary. Record storage and working memory.
This baseline cannot establish adoption parity. Keep shipping Rust.
