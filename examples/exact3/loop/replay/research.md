# Hourly replay experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

[observed] The lane brief confines writing to this group and prohibits
reviewers. Astra 6.3, Fable and Neon seats remain open. See LLP 0042
(scope), LLP 0041 (parallel handoff), LLP 0041.004 (conversions) and
LLP 0037 (writer results). The experiment keeps Rust in place.

## Measurement plan

Compare a 64-row serial prerequisite chain from replay_tests, plus the
same call including marshalling. Compare identical ordered runs, elapsed
seconds and charged probes. Use alternating optimized pairs and Rust
against itself, record raw nanoseconds, memory and the range of paired
ratios. A noisy tie or missing integrated comparison leaves parity open.

## Location selection

[observed] The two optional inputs and required bit give eight states.
The overlay captures the original result before returning it. The ninth
observation comes from the relocated input test. The initial harness
name collided with hourly::capture (E0255). A prefixed name fixed it.

[observed] The success path allocates no heap in either selector. The
initial exploratory sample (oracle/location.csv, 100,000 calls per pair)
times selecting only the new file. The Rust call transfers a payload and
path and K returns a tag. The unequal boundaries preclude a performance
claim. No syntax change warranted.

## Admission scan

[observed] The candidate pass uses one state byte per job, ordered
scratch indices, and the lead scheduler over borrowed slices. Only
the last job is initially running. The denied probe is charged and
the committed prefix survives failure. Eligibility and completion
needed separate helpers for Lean. Explicit scalar widths give a
simple bound on twice rows times (rows + edges). No new syntax needed.

[observed] The first overlay lacked an index. Two original tests failed
before projecting the catalog with `fatal: not a git repository`.
The harness now creates an index in a full private copy. The Rust
source tree remains read-only.

[observed] In [serial.csv](oracle/serial.csv) 11 paired batches of 50
serial64 calls took a median 47.12 µs per Rust call and 76.10 µs
through K, with a Rust repeat median of 35.94 µs. K/Rust ratios
ranged from 1.22 to 2.24 (median 1.82). The allocation meter counted
2,768 versus 17,392 requested bytes per call including the output
vector. It measures requests, not peak residency. K borrows 41 bytes
per row plus 32 bytes for progress, performs no heap allocation in the
scan, and reuses three local scheduler words. The adapter repacks
names and rows on each call. The Rust benchmark compiles the pinned
functions with rustc -O and counts visits in a local Work. Release
shipping omits that counter. The benchmark does not isolate the scan
or establish parity. Keep Rust and measure reusing the packed arrays
in a later integrated pass.
