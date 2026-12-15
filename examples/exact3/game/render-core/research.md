# Render core port study

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Compiler, Interop  
**Author:** Codex  
**Date:** 2026-12-15  
**Related:** LLP 0042, LLP 0041, LLP 0040.001.000

## Experimental rule

[inferred] Keep shipping Rust. Compare optimized equivalent Rust, shipping
Rust and release K on identical input and output. Collect 21 rotated pairs
after warmup with a duplicate Rust control. Compare paired time ratios and
a deterministic bootstrap interval on the median. A range crossing parity
does not establish adoption. Rerun integrated paths after profiling.

## Builder defaults

[observed] The first slice uses the actual scheduled_pass_builder_example
expression from tests/suite.rs and both constructors, with seeded raw color
words, optional clears and reads of lengths 0 through 5. The Rust oracle
links the stock crate. The caller owns the static strings and matrix data.
K owns the new pass and the two edits. Test output includes every word of
the value layout. The first suite does not inspect private post data through
the Rust public interface. No full test file is covered by this slice.

[inferred] Measure construction, clear and reads at the section boundary,
with a checksum over the returned fields. Record type sizes and allocations
alongside raw times. This leaves frame validation, dispatch, allocation and
GPU command ownership to the integrated measurement.

## Dependencies and reviews

[observed] The vendor tree is a byte copy of provider K sources selected at
471fed02. No local dependency function was needed for the builder slice.
A native consumer imports RcScheduledPass from types.lsrk without a join.
The replay test and record-valued calls between modules still need a join.

[observed] Astra 6.3, Fable and Neon seats remain open. The lane brief
forbids reviewers, agents and remote execution. Assessments here are
author-only. No compiler modifications or shipping changes.

[observed] [Initial samples](oracle/schedule/defaults.csv) on Apple arm64,
250,000 passes per arm, 21 rounds after three warmups. K made three ABI
calls per pass. The shipping inline API and equivalent compact Rust builder
produced equal checksums. K was 691.2% slower than shipping Rust (95%
percentile bootstrap range +649.4% to +717.2%) and 215.4% slower than
compact Rust (+208.9% to +218.0%). The duplicate shipping control moved
−1.55% (−9.20% to +0.09%). The inline Rust row was 224 bytes. K and
the equivalent Rust row were 116 bytes each, excluding the lookup tables
for referenced names and matrices. No heap operations in timed loops.
The rows have different representation costs and optimization visibility.
A section baseline cannot predict integrated time.

[inferred] Keep the value operations for composition in K. Profile one
crossing per batch in a later integrated optimization pass. No syntax
change for the builder itself follows from a slow exported call.

## Schedule

[observed] The remaining builders, target and camera selectors, step
refusals, overflow-safe tile bounds and projection now live in K.
The joined 24 functions passed Lean at 20/20 sites. All 311 vectors
matched in three native test arms and on Wasm. One extra admission test
checks fabricated tags and short output storage. All 28 individual edits
failed an output test. The private harness imports the pinned schedule.rs
by path. Its Pass and PipelineId carriers expose the fields needed to
reach private methods. The refusal sink records E0258 and the offending
dimensions. The actual assertion messages for step selection determine
the two distinct rejection codes. The screen denominator mirrors
view.rs ORTHOGRAPHIC_DEPTH while the values group is pending.

[observed] [Screen samples](oracle/schedule/projection.csv) use the same
250,000 finite, positive inputs in each arm, 64 output bytes per call and
no allocation. The Rust comparison imports the shipping private function.
The second Rust arm writes bit patterns into a caller slice. K was −24.08%
relative to shipping (bootstrap interval −24.43% to −0.25%) and −26.50%
relative to the slice arm (−26.80% to −17.91%). Control −0.02%
(−0.09% to +4.59%). No adoption decision follows from this short run
or a shared host. Refusals are compared outside timing.

[inferred] Static methods translate cleanly to explicit K edits. Integer
tags and matrix indices retain the caller's borrow without copying
matrices. Field lists in a 31-field constructor are unwieldy. Keep the
checked constructor local. The existing shared layout importer suffices
for native consumers. Prefer the existing record-signature proposal in
LLP 0040.001.000 to a new language extension for this example.

## Depth fitting

[observed] The declaration table has 13 words. A fit borrows at most
68 camera words and 1,345 tile words. K publishes the count last and
owns admission, placement and failure order. The original vector may grow
dynamically. This trial uses a fixed 5,652-byte maximum for cameras and
tiles in a frame loan, even with no tiles. The declaration costs 52 more
bytes plus external names. The change moves allocation to bounded frame
storage. No successful mutation or refusal requires heap work within K.

[observed] 189 declarations, 78 ordered updates and a final comparison
of all 64 published tiles passed on all three arms and Wasm. Rejected
declarations keep sentinel memory. Invalid targets precede capacity and
capacity precedes rectangle validation. A short loan can be retried.
Private tests exercise short storage and invalid caller tags separately.
Lean approved 75/75 sites after explicit stride bounds. Reproducers of
the initial residuals are in the lane BLOCKERS.md.

[observed] The c1d03708 merge updated the providers. Refreshed game/core,
gpu/manifest and gpu/device byte copies. No runtime calls to a provider are
needed by either module. The scratch check can build only K with its build
argument and an empty RUST_TREE.

## Integrated workload and measurement rule

[inferred] Compare 1,000 steady hostless frames per sample with a depth
camera, four atlas tiles, a linear pass and a screen pass. Use the original
renderer and the adapter build with the same optimized Rust toolchain,
overflow checks and codegen units. Compare the encoded first and next
ten frames by digest and length and the sum of command and byte counts in
the timed loop. Rotate Rust, adapter and duplicate Rust processes for
three warmups and 21 samples. Collect child peak RSS with wait4. Include
startup in RSS only. The five depth fits do no vertex work, so these
measurements cannot predict full-game throughput or GPU time.

[inferred] For the fit-only measurement run 20,000 frames with one camera
and eight tiles into newly initialized storage. Use equivalent Rust with
the same bounds, word copies and fixed capacity, the K ABI, the original
Rust Vec and a second stock run. The measured loops include initialization
and drop. Compare the last two sections with the same paired bootstrap
rule as the first. Keep all regressions.

[observed] In the [first frame pairs](oracle/schedule/baseline/frame.csv)
the integrated adapter cost +36.0% versus shipping (+28.1% to +39.5%).
The duplicate stock control moved +10.1% (−0.8% to +18.7%). The first
runs overlapped the adapter test job. Median peak resident bytes are
reported with the follow-up. The [fit](oracle/schedule/baseline/fit.csv)
cost +138.4% versus shipping (+118.5% to +183.1%) and +0.20% versus
matched Rust (−0.62% to +1.68%). Stock allocated a Vec for eight
88-byte tiles, with two camera rows of 136 bytes together. Preclearing
5,652 bytes for every frame is a candidate cost even at low occupancy.
The matched fixed-buffer comparison does not establish parity.
The [builder](oracle/schedule/baseline/builder.csv) and
[screen](oracle/schedule/baseline/screen.csv) repeats keep the same
directions, with the screen interval now spanning zero. Retain Rust.
