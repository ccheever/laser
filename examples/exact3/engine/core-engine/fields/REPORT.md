# Core engine fields on compiler update 7

All four assigned paths reached rung 2. The three source files
account for 1,756 Rust lines. The replayed video test adds 21 lines.
The third review at 549c1a092f reopened carried.rs. I restored
its complete status after reproducing the failures, refreshing
the scene encoder and checking signed zero against local Rust. The full
check exits 1. The stock contract fixture fails to compile and four oracle
tests cannot launch Lake. No row claims rung 3.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 4 | 1,777 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

K computes field values and edits, maintains navigation indexes,
orders removal pages, and validates and indexes XST pages. The overlay
holds backing buffers, typed views and the shared scene maps. The
projection group supplies Sites::kind. The Markdown reader has a
remaining size limit described below. AUDIT-RESPONSE.md covers each
finding and names the relevant checks.

## Verification and comparison

The Linux x86-64 run used Rust 1.100.1, Exact3 fa6a2bcc0b and Laser
`3214567e49a7c269f30b969994aa3e2fde1541a2`. All eight base files matched
snapshot 007 and all 35 other vendors matched their providers. With
RUST_TREE absent, the joined source, native archive and Wasm module
had the same SHA-256 hashes as the full build. The join has 689 unique
symbols. I did not run on macOS. Both operand orders of signed zero
and both host choices are covered in the replay. On this host both operations
selected the second operand for both mixed orders.

| Graph | Lean approved per target | Residual per target | Tests per arm | Rust vectors |
|---|---:|---:|---:|---:|
| Fields | 3,297 | 3,238 | 356 | 464 |
| Paint, state, fields and engine | 8,352 | 4,883 | 360 | 464 |

Both joins passed Lean verification on native64 and wasm32. All tests
passed under optimized native, sanitized native, the pilot and Wasm.
The lead join used 95 parts. Assembly of all groups still fails before
compilation at 03cc742837 because types.lsrk and snapshot/mount.lsrk
both declare CeProjection. See NOTES.md and oracle/combined.log.

The full run covered 353 fields tests. I added three K tests for
press options, truncated wires and invalid stop spans after the effects
sweep. I reran the effects group including Wasm and all seeded faults
and repeated the lead join. The table and JSON include these reruns.
The K implementation, committed vectors and Rust adapter were unchanged.

All 464 fixed vectors, 1,000,000 generated rounds, 1,112,064 Unicode
scalars and 256 bytecode tags matched. These include 53 stock native
rows with 11 keyframe cases. The generator checks range sanitization,
fine steps, projected form words and grid ties. Each generated XST goes through
both readers. Markdown also runs through a 64-byte window for generated
inputs above that length. The separate limits check compared 39,314
documents, including the previous 6,710,861-byte overflow input, a
structured input of that length, and 11,184,811 plain bytes. NaNs
compare by class. Other floating-point comparisons use bits. Platform and
libm results differed by zero ULP across 15 range, 12 floor and
12 round calls.

K replay rejected 44 seeded faults. The audit's N4, N7 and N11 edits
now fail the SHA, range and window tests in quick replay. See
AUDIT-RESPONSE.md for the first failures and the new inputs.

## Mutation results

I repeated the four affected samples on update 7. The other five
retain their original results because their code, tests and selected
vectors did not change. Update 6 used Laser
`335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`.
Each sample contains 40 changes. No trial timed out.

| K source | Update | Initially refused | Survived | Positions refused on replay | Equivalent positions |
|---|---:|---:|---:|---:|---:|
| carried.lsrk | 6 | 39 | 1 | 0 | 1 |
| controls.lsrk | 7 | 36 | 4 | 3 | 1 |
| effects.lsrk | 7 | 28 | 12 | 10 | 2 |
| markdown.lsrk | 6 | 38 | 2 | 2 | 1 |
| projection.lsrk | 7 | 40 | 0 | 0 | 0 |
| publication_helpers.lsrk | 6 | 33 | 7 | 5 | 2 |
| sides.lsrk | 6 | 40 | 0 | 0 | 0 |
| sites.lsrk | 7 | 40 | 0 | 0 | 0 |
| video.lsrk | 6 | 40 | 0 | 0 | 0 |
| Total | | 334 | 26 | 20 | 7 |

One Markdown line repeats a comparison, so 26 survivors gave 27
positions. The seven equivalent changes are explained by line and
column in mutation-survivors.tsv, which also retains an earlier
sides equivalence. Raw samples and retests are in oracle/mutations.
Publication rechecks include denied temporary storage.

## Cargo integration

The dependent exact-engine-worker passed 41 tests. The default
engine library passed 89 original tests with 4 ignored. Across
19 integration targets outside contract, 155 passed, 4 failed
and 2 were ignored. The default engine total was 244 passed, 4
failed and 6 ignored. Nine targets ran separately after the
oracle failure. The lead's structural regression test passed, preserving
row addresses on whole-table transfers.

A separate Linux build with exact_native and exact_host_appkit enabled
passed 81 original library tests, including both material tests.
These counts overlap the default configuration. No Apple window system
was exercised. The default and native libraries each passed two added
probes covering navigation and four returned results. Native passed
a third probe comparing 53 rows with unmodified Rust.

The gate rejected every individual omission of the 24 worker, 33
default and 51 native return traces. Bypassing K caused 3 default
and 6 native test failures. Substituting stock answers omitted four
traces in each library. Even when K returned successfully, the result
checks detected discarded outputs for editor flags, fault text, removal
order and Markdown. See evidence.json, native.json and lead.json.

## Timing and working storage

Eight paired batches of 128,000 video calls had identical checksums of
2,614,000. Median time was 39.96 ms for Rust and 38.83 ms for K.
Neither inner loop allocates per-call heap storage by inspection.
The K call requires no caller scratch. See bench.tsv and research.md.

K took 2.12 and 4.03 ms for 8,000 and 16,000 reverse-ordered XST
entries. Rust took 4.24 ms for 16,000. For 16,000 reversed removals
K took 0.036 ms and Rust 0.042 ms. On 100,000 mixed removals K took
6.31 ms and Rust 24.63 ms. The fast path uses two K arenas totaling
12 bytes per row for mixed data. The fallback rotates runs in place.
Timings vary with shared host load.

## Repository checks

The combined npm gate exceeded its time budget on this host.

```
caps tests: spawnSync $NODE ETIMEDOUT
issues: spawnSync $NODE ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

4 check(s) failed in 60.57s.
```

A second run reported the same timeouts and ended after 62.01 seconds.
All four commands passed separately at 03cc742837. Caps cleared seven
categories, the caps tests passed 22 of 22, issue format passed and
ref-check validated 337 LLP documents and 2,305 references across
60,865 files with zero errors or unchecked references.

## Remaining limits

* Both the original contract target and the adapted full engine exit
  101 with E0063. The Links initializer in core-link/tests/fixtures/body.expr
  line 1 omits clipboard. The stock fixture is unchanged.
* Four tests in tests/oracle.rs fail with
  `lake build: No such file or directory (os error 2)`. The reference
  requires Lean 4.36.0. The pinned Laser Lean checker works independently.
* A K slice still has a u32 count. The read-only mapping probe accepts
  4,294,967,295 elements and rejects one more with OverflowTrap.
  Long literal and bold words and independent paragraphs can use pages.
  One unresolved Markdown block must still fit the shared reader's u32
  word workspace. Large allocations and multi-billion-row inputs were
  not tested end to end. See BLOCKERS.md for the minimal reproducer.
