# Session state across incremental compiles

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope and decision rule

[observed] The session group owns the five paths in coverage.csv. The
interface follows PLAN v1 and the checked loans in LLP 0041, What the
ports taught us. The portable widths follow LLP 0041.004, One decision
before verification. Scope excludes replacement of shipping Rust. The
lane fence leaves Astra, Fable and Neon seats open. No review was run.

[inferred] Measure nested path observation before widening. Use 16
pre-interned IDs with duplicates, eight in a nested frame, compare each
sorted unique result with optimized Rust using the same loan. Also run
shipping CompileSession with the corresponding Paths including conversion
back to IDs. Alternate order over 11 pairs after warm-up and include a
second Rust time as a noise control. Report median paired ratio and
range, elapsed nanoseconds and allocation costs. Require a repeatable
improvement including integrated builds before proposing adoption.

## Path observations

[observed] Seventeen deterministic traces include the empty frame and
an inner refusal. The host supplies IDs in Path order. The K suffix
uses binary insertion in one loan, 64 bytes for sixteen u32 observations.
The equivalent Rust loan has the same storage. The shipping call also
allocates the two Vecs and PathBufs. Neither loan measures interning.
The short-loan test and flipped ordering mutation are in evidence.json.
