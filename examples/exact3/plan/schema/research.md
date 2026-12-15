# Format 7 schema and projections

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Compiler, Interop  
**Author:** Codex  
**Date:** 2026-12-15

## Compatibility

[observed] The immutable base snapshot 002 supplies text, number, JSON
and digest. No Exact3 runtime dependency is needed by the four build and
test sources. See LLP 0041#parallel-handoff and LLP 0041.004#conversions.
The build uses u32 positions and u64 digest and cell bits. Canonicalizing
before removing prose resolves duplicate decoded keys. The compact tree
keeps token ends indexed by byte. This costs four bytes of scratch per
input byte and makes skipping any subtree constant time. The check exercises
a short destination, a malformed tail and a successful retry. The host
discards scratch on error. Only a successful digest writes the result slot.

[observed] All three arms matched the digest edits, all 60 per-table
answers after prose edits and eight small seeded schemas. Mutations exercise
recursive prose, filtering, opcode ordinals, domain separation and endianness.
The test file also requires opcode debug names and mask partitions.

## Split

[observed] The lead's runner hardcodes a different lane root. A local
runner uses the current lane, Rust toolchain and Cargo artifact paths
reported by Cargo itself. The frozen type file has private declarations,
nested records, sums and bools. Record arguments such as PlanTable still
require a join. The standalone target flag also requires flattening the
vendor imports for the two explicit targets.

## Review

The lane forbids reviewers and remote commands. Astra 6.3, Fable and Neon
remain open. No independent assessment, ratification or adoption.

## Baseline and first row build

[observed] The first rustc link reported "could not parse bitcode object
file". Matching the workspace's thin LTO fixed it. The first successful
bench run is oracle/baseline.csv (ns per parse and core digest, Rust, K,
Rust control). K allocates three caller loans totaling 6N + 64 bytes
plus the eight-byte answer. This is 476,872 bytes for N=79,468 plus
stack, allocator overhead and input. Rust materializes a Value tree.
Its process cost needs measurement. Rust stays in place.

[observed] An overlapping lead helper led to "duplicate Lean function 9".
Using the existing range validator removed the duplicate. Hoisting
record-field loop bounds fixed cascading cutpoint failures. The 32-byte
arena probe returned "pilot=Ok(1) arm1=`test_plan_schema_full 0 0`
arm2=`test_plan_schema_full 0 0`". See oracle/arena_probe.lsrk for the
smaller failure. The rollback test starts with 124 cells in a 1024-byte
arena, retaining exactly four free cells. One replace mutation first
survived (6/6 passed). Comparing the actual replacement fixed the test.
