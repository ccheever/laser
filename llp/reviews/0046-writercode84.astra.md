# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/writercode84.txt, SHA-256 78dd5ac8ba1174f359cdd67ea7373e1ac013b72da79eec182225da34d3f6a1ee

## Findings

- **High — Validator contracts may be bypassed.** `Plan::parse` inspects the body and selected loop metadata. It never establishes that function-level preconditions or postconditions are absent or reproduced. If `borrowed_methods()` permits a validator requiring nonempty input, the interval writer can successfully finish empty storage despite that requirement. Reject unsupported contracts explicitly and test rejection. The packet does not establish whether upstream checks already exclude them.

- **High — Ignoring rejection can silently publish incomplete data.** Append `[1,3,7]`, then `[2,4,8]` to the interval writer. The second push returns false, yet `finish()` succeeds with the first record. This satisfies committed-prefix semantics, but callers can mistake it for successful validation of the supplied sequence. Add `#[must_use]` and distinguish capacity exhaustion from invalid records with a `Result`. Test rejection, retry and finish independently.

- **Medium — Unsupported inputs can break generation.** `Plan::emit` uses `unreachable!()` for unsupported parameter and element types. `Plan::parse` also accepts a zero-parameter constant-true validator, producing an unused writer lifetime and malformed bridge argument lists such as `invoke(, &mut answer)` if admitted upstream. Explicitly require at least one immutable supported slice and return diagnostics before emission.

- **Medium — ABI and compatibility need executable coverage.** The public Rust emitter signature changes. Update all consumers or preserve the old entry point. Compile generated bindings against the supported Rust edition and minimum compiler version, including `as_flattened()` and the emitter’s let chains. Link and execute mixed-width columns, reordered validated arguments, empty slices and mismatched writer/reader artifacts. Verify mismatches fail to link.

## Required differential tests

Exercise both predicates against the independent scan and oracle, including randomized interleaving, incorrect declared extents, overflow, capacity failure, growth, and rollback after assigning `end` but rejecting `start >= stop`. Mutate each accepted operator and reject unsupported contracts, dependencies and cursor changes. Compile-fail mutation while a finished view remains live.

## Performance challenge

`Graph::valid` additionally checks definitions and uses lengths, while omitting the writer’s explicit representable-length restriction. Equalize obligations. Optimized Rust should derive offsets and coverage directly during construction, avoiding redundant validation. Measure shipping Rust separately with its actual representation and solver.

K could beat Rust by deriving row starts from committed edge counts, sharing checked target conversion with production, and hoisting capacity checks across bounded batches. Preserve transactional commits and exact final lengths. Require paired integrated timings, allocation and peak-memory measurements across both placements. The packet supplies no evidence of parity.
