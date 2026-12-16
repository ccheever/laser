# Hostless driver

Both assigned rows remain at rung 2. They total 1,595 Rust lines.
The 623-line source is partial. The 972-line test file is replayed.
No rows are at rungs 0, 1, 3 or 4. No status was raised.

## Ownership changes

K now owns the command cursor, pending post-drain operation, event
state and selected node, ID cache metadata and writes, fault-hit
page traversal and observed position, fail-call search, diagnostic
field order and chunked HTTP decoding. The application borrows a
single K cursor instead of allocating a command list. K consumes
shared/hits.lsrk and an arena of SesHit under the fault lock.

The Rust projection retains opaque Contract, Core and Client values,
walks parsed attributes, lends the backing buffers and constructs
Rust-owned results. It invokes the caller's generic reader and operates
the filesystem, random hash and threads. Its 859 lines include the
new chunk and loan projections. The source remains partial. See
README.md for the interface and full scaffolding counts.

## Verification

- Lean approved 176 sites with 68 residual checks per target.
  Native64 and wasm32 release builds passed. All 264 replay cases
  passed on optimized native, ASan/UBSan, Pilot and Wasm.
- All 14 native comparisons passed one million generated inputs
  each. Both session harvests matched all 32 frozen records.
- All 138 targeted changes and 28 sampled operator mutations were
  refused. Only the three changed K files were resampled. The four
  retained samples have their original pin and input fingerprints.
- All 35 binding probes rejected a skipped call and a correct Rust
  answer substituted after the native call. This verifies the result
  path at the binding boundary. It does not cover every host branch.
- Across 11 paired layout samples of 350,000 calls per arm the median
  times were 666,958 ns for Rust and 827,208 ns for K. The median
  paired change was +23.9%. Both used a 1,680-byte input and no
  additional heap per call. This measures layout only.

## Blockers

The exported reader in repro/reader.lsrk fails with LSR0105.
A private operation with a fixed target handles the reply predicate.
The public FnOnce returning T needs an open caller-supplied operation.
The launch group has described start_chosen and join but has no K
implementation here. Large single name or step tables and unchunked
text comparisons still require u32 lengths. An individual ID at least
1,073,741,823 bytes exceeds the distance arena's budget.

The 16-group build passed 49 shared record round trips, then failed
at origin/policy.lsrk line 44. Its call to ses_under_root lacks the
editable scan and flags now required by transport. The same failure
occurs with driver removed. NOTES.md records the handoff to the lead.

## Package results

The unchanged check exited 1 before the edits. The revised full
check exited 0 with equal named failure lists and matching counts.
All four unfiltered Cargo runs exited 101. The evidence records
check_passed as true and rung3_passed as false.

| Suite | Passed in each tree | Failed | Ignored |
|---|---:|---:|---:|
| Driver subset | 18 | 1 | 0 |
| exact-session including driver | 427 | 16 | 76 |
| exact-session-verify | 114 | 6 | 16 |

The Notes CLI returns four successful tests where the assertion at
line 734 expects three. Five web cases could not start Bun. Other
session failures involve selection, a fixture, Notes walks, a launcher
and record output. The dependent fails on CLI replay, static inventory,
property parsing and Notes expectations. Both trees produced the
same diagnostics after normalization of times and process identifiers.
The test sources stayed unchanged.

The lane environment and compiler executable both reported 3214567e,
the update 7 compiler. The heading in COMPILER.md changed to dc92ac9b
during the run. No result is attributed to that later pin. The
repository check passed seven budget categories, 22 cap tests, issue
format and 2,371 references with zero errors.

See examples/exact3/session/driver/evidence.json for the recorded
failure output, research.md for the measurements and NOTES.md for the
handoff. The next steps are to reconcile the two group interfaces,
provide launch and payload operations and rerun when the upstream
test and reader blockers clear.
