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

## Final projection and digest pass

[observed] After merging the lead's pool, a mutation accidentally selected
the string iterator's decrement and survived (7/7 passed). Restricting the
mutation to the row section fixes its target. The combined build also
checks duplicate declarations. Test fixtures project each field and write
the row back through the typed append and replace functions. The wire-only
file runs without Arena, including both bad indices for each layout.
The hosted arena build still reports "unknown type name 'LaserArena'"
for wasm32. WORKAROUNDS.md 06, 09 and 11 match the local probes.

[observed] The final run in oracle/final.csv follows the digest result
change to a checked record. Median 912,760 ns K versus 186,038 ns Rust.
Paired ratio 5.05 (quartiles 4.33 to 5.68). The control ratio was 1.003
(0.93 to 1.13). Heap totals were unchanged. Benchmarks exercise exactly
one schema. There is no measurement of other hosts, integrated plan
loading, code size, ownership transfer overhead or the worst case for
long runs of interleaved table edits. Retaining superseded cell runs
can make that pattern quadratic. Generate tables in order where possible.

[inferred] Keep the structural source split and explicit arena limits.
The cursor form helps with retry and the slice entry helps Wasm. Review
would need to challenge the Rust comparator and quantify those extra
compatibility copies. No new language change is proposed by this lane.

## Reproduction and coverage

[observed] The first repository check reported "ref-check: FAIL — 270
LLP docs, 987 refs in 4292 files, 86 errors, 0 unchecked". The checker
treated the Exact3 schema's 85 references as local Laser references.
One K comment made the same mistake. The comment now names the external
study. The pinned JSON travels as a gzip fixture. Both native and Wasm
emitters read the same decompressed file in scratch. It compares equal
to all 79,468 bytes of the pin. With RUST_TREE absent, emit produced the
same three files. Repository checks then passed, including 22 caps tests.

[observed] The three builds agreed on 85 distinct tests across generation
(3), metadata (1), typed projections (60), row behavior (7) and hashing
(14). Replaying nine short cases gives 94 executions per build. All 15
seeded K changes failed their replay. The stock build script agreed with
the native K generator on 63 input variants, including 61 rejections.
Those cases sample the validation surface. They do not establish exhaustive
coverage of schema edits or every refusal path.

[observed] Lean approved 1,039 of 1,678 sites in the generator, 23 of 34
in the wire reader and 1,020 of 1,107 in the native row module. Residual
checks remain enabled. The wire reader is also part of the row module.
The original Cargo suites passed 164 tests for exact-plan with three
existing ignores and three for exact-plan-observe with no ignores.
The adapters only replace this lane's three build sources. These results
cover the schema group alone.
