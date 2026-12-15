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

## Generator and integration

[observed] The integration update c1d03708 added a portable audit rule
and the lead's debug and pool modules. check.sh emit accepts an absent
Rust tree and uses Node to run the K Wasm generator on the unchanged
schema snapshot. check.sh also compares native output byte-for-byte.
The schema fields match all 259 frozen fields across 60 tables. Only the
canonical input is frozen here. All generated K and Rust stay in scratch.
The first adapter run failed with E0463, "can't find crate for exact_plan".
Passing the compatibility library as a dependency search directory to
both rustc and rustdoc fixed transitive discovery. The first combined
runner passed an integer argument to subprocess ("expected str, bytes
or os.PathLike object, not int"). Passing the decimal count fixed it.

[observed] The lead file hash remained stable. Explicit targets use
flattened imports. The native digest replay uses a real sibling import of
PlanSchemaCursor. The declaration is a pair of public u32 fields. The K
implementation of the digest keeps calls involving an edited cursor local.
The unchanged Rust caller lends an actual Vec through to_mut. The Rust
adapter owns this compatibility storage. K selects the row, computes the
static projection, materializes its cells and advances the iterator.
Compatibility code still copies into Rust types, including an extra
temporary flat Vec on first mutation. There is no Rust algorithm fallback
in the K library. Integrated performance remains unmeasured.

## Measurement

[observed] See oracle/paired.csv for the repeat, with the same columns as
oracle/baseline.csv. The workload uses 12 calls per observation, rotating
the order of Rust, K and the Rust noise control. Drop one warmup and keep
11 triples. Wall times include allocating and freeing temporary buffers,
input parsing and hashing, excluding builds. Rust uses the shipping digest
source with opt-level 3 and thin LTO. K uses the release static library and
its checked ABI. The first median paired K/Rust ratio was 5.04 (sample
quartiles 4.52 to 6.09). The repeat was 4.58 (3.45 to 5.81), with median
1,096,545 ns K and 264,302 ns Rust. The repeat's Rust control ratio was
0.96 (0.66 to 1.04). A busy machine, different JSON representations and
different optimization boundaries preclude attributing the gap to a
particular instruction or to K alone.

[observed] A separately instrumented build measured peak requested live
heap including the K caller's scratch. Rust reached 381,269 bytes over
3,056 allocations and reallocations. K reached 476,872 bytes over three.
Both returned to the initial live count. This excludes stack, allocator
overhead and static data. The slice-only K digest has no host allocations
besides its caller loans. No parity claim. Keep shipping Rust.

[inferred] Test replacing the byte-indexed tape with a dense token table
and streaming canonical tokens directly into the hash before proposing
syntax changes. This experiment found no need for new syntax. Existing
record-import and proof-feedback work covers the observed friction.
