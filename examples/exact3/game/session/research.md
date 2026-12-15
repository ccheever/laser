# Game session port study

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Interop, Verification  
**Author:** Codex  
**Date:** 2026-12-15

Part of [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md).
See [LLP 0041, parallel handoff](../../../../llp/0041-before-parallel-ports.research.md#parallel-handoff)
and [the game study](../../../../llp/0040.001-game-workspace.research.md#scope-and-method).
The brief excludes other agents, reviewers and remote work. Astra 6.3, Fable
and Neon seats remain open. All assessments here are the author's.

## Timing rule

Clock workload, 500,000 readings of a 60 Hz cap-four clock per sample with
regular intervals, jitter, stalls and backwards timestamps. Accumulate ticks
and exact phase bits. Compare shipping optimized Rust, an equivalent bounded
division implementation in optimized Rust and K through its public ABI.
Two warmups, 15 measured rotations including a repeated Rust control. Report
paired median changes and the range from third to thirteenth ordered changes.
Measure owner sizes and heap demand. Use these samples only as baselines.
An integrated performance comparison and repeatable wins over both Rust arms
are required before adoption. A tie leaves the question open.

## Clock

[observed] Clock credits use scaled nanoseconds as in Exact3. Subtracting
whole ticks by division keeps the cap and the remainder even for long stalls.
The maximum result fits far below u64::MAX, reserved for the injected overflow.
The adapter maps the debug seed and turns that result into the expected panic.
The clock's private record owns all mutable credit and sampling flags.
The host supplies timestamps and converts durations. No new language syntax
proposed. Private record parameters still require a source join, since
[record imports](../../../../llp/0040.001.000-native-record-imports.rfc.md)
only cover public integer fields and scalar or slice calls.

[observed] The [raw pairs](oracle/bench.csv) from `./check.sh bench` put the
K clock at +63.6% versus stock (+28.1% to +120.6%) and +82.1% versus division
(+66.6% to +426.3%). The Rust repeat differed by −1.7% (−18.9% to +0.1%).
The two Rust clocks occupy 40 bytes each. The generated clock is 32 bytes,
excluding the adapter's Rust seed. The timed paths allocate no heap storage.
This shared-machine run has large outliers. No adoption claim.

[inferred] Returning the phase and tick count in one call could eliminate an
ABI crossing. Recheck the saturation path in any such comparison. The division
comparator exercises ordinary readings only. It does not model the debug faults.

[observed] The first integration replaced clock.rs, retaining its two internal
tests. Both suites passed, 261 session cases and 37 hosted cases. 4,431
observations from nine public clock tests and a boundary driver matched on
native, forced sanitizer, Pilot and Wasm. Eleven targeted edits were rejected.
The remaining session bodies still ran in Rust during that run.
