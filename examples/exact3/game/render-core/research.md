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
