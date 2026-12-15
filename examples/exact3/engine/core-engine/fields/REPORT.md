# Core engine fields on compiler update 6

All four assigned paths reached rung 2. The three source files
account for 1,756 Rust lines. The replayed video test adds 21 lines.
The review at 7ed7c602af confirmed all four rows. The full check
exits 1. The stock contract fixture fails to compile and four oracle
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

The run used Laser 335a4d45, Rust 1.100.1 and Exact3 fa6a2bcc on
Linux x86-64. All shared base files matched snapshot 006. The K-only
build with RUST_TREE absent produced the same joined source, archive
and Wasm hashes as the full run. The standalone join has 687 unique
symbols.

| Graph | Lean approved per target | Residual per target | Tests per arm | Rust vectors |
|---|---:|---:|---:|---:|
| Fields | 3,285 | 3,250 | 322 | 441 |
| Paint, state, fields and engine | 7,870 | 4,873 | 326 | 441 |

Both graphs passed Lean verification on native64 and wasm32. All tests
passed on each of three K arms and on Wasm. The lead join used 72 parts
from the assembly at b6a8643bd7 with this group's changes. The wider
130-part assembly passed laser check with zero diagnostics.

The complete ./check.sh run included 320 fields tests and ten Markdown
size and paging comparisons. I then added two K boundary tests and
39,304 Rust comparisons. I reran the sites and Markdown replays
including Wasm and seeded faults, the Rust limits command and the
lead join. The table and JSON files include those reruns. The
implementation and committed 441 vectors were unchanged. I also
required all four newly observed worker names and repeated the
omission checks against the worker log.

All 441 fixed vectors, 1,000,000 generated rounds, 1,112,064 Unicode
scalars and 256 bytecode tags matched. Each generated XST goes through
both readers. Markdown also runs through a 64-byte window for generated
inputs above that length. The separate limits check compared 39,314
documents, including the previous 6,710,861-byte overflow input, a
structured input of that length, and 11,184,811 plain bytes. NaNs
compare by class. Other numeric comparisons use bits. Platform and
libm results differed by zero ULP across 14 range, 11 floor and
11 round calls.

K replay rejected 39 explicit faults. See oracle/mutations for the
nine fresh 40-trial samples on update 6. Of 360 changes, 346 failed
immediately and none timed out. The 14 survivors mapped to 15 operator
positions because one Markdown line repeats a comparison. The added
tests reject ten positions. The other five are equivalent as documented
in mutation-survivors.tsv. Rechecks include denied temporary storage
for the partition fallback. The independent reviewer
had rejected 13 of 13 additional mutations.

## Cargo integration

The dependent exact-engine-worker passed 41 tests. The default
engine library passed 89 original tests with four ignored. Across
the 19 integration targets outside contract, 155 passed, four failed
and two were ignored. The engine total was 244 passed, four failed
and six ignored. Nine targets ran separately after the oracle failure.
The lead's structural regression test passed, preserving row addresses
on whole-table transfers.

A separate Linux build with exact_native and exact_host_appkit enabled
passed all 81 original library tests, including both material tests.
These counts overlap the default configuration. No Apple window system
was exercised. The default and native libraries each passed two added
probes covering navigation and four returned results. Native passed
a third probe comparing 42 rows with unmodified Rust.

The gate rejected every individual omission of the 24 worker, 33
default and 51 native return traces. Bypassing K caused three default
and six native test failures. Substituting stock answers omitted four
traces in each library. Even when K returned successfully, the result
checks detected discarded outputs for editor flags, fault text, removal
order and Markdown. See evidence.json, native.json, lead.json and
oracle/combined.log.

## Timing and working storage

Eight paired batches of 128,000 video calls had identical checksums of
2,614,000. Median time was 30.36 ms for Rust and 35.34 ms for K.
Neither inner loop allocates per-call heap storage by inspection.
The K call requires no caller scratch. See bench.tsv and research.md.

K took 2.18 and 4.75 ms for 8,000 and 16,000 reverse-ordered XST
entries. Rust took 5.04 ms for 16,000. For 16,000 reversed removals
K took 0.041 ms and Rust 0.049 ms. On 100,000 mixed removals K took
6.91 ms and Rust 27.13 ms. The fast path uses two K arenas totaling
12 bytes per row for mixed data. The fallback rotates runs in place.
Timings vary with shared host load.

## Repository checks

The combined npm gate exceeded its time budget on this host.

```
caps tests: spawnSync $NODE ETIMEDOUT
issues: spawnSync $NODE ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

4 check(s) failed in 60.20s.
```

All four commands passed separately at b6a8643bd7. Caps cleared seven
categories, the caps tests passed 22 of 22, issue format passed and
ref-check validated 328 LLP documents and 2,169 references across
49,093 files with zero errors or unchecked references.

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
