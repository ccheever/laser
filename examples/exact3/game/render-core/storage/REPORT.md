# Render-core storage report

2026-12-16 · branch `lane/game-render-core-g-storage` · last integration
`31a620780c4b0c06eb3d764921f419b799b909e1`. Changes in the Laser
checkout are confined to `examples/exact3/game/render-core/storage/`.
The Rust reference and shared sources remain unchanged.

## Coverage

| Highest evidence rung | Sources | Tests | Brief lines | Inventory lines |
|---|---:|---:|---:|---:|
| 0 | 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 0 | 0 |
| 3 | 3 | 6 | 3296 | 3305 |
| 4 | 0 | 0 | 0 | 0 |

All nine rows retain the lead's integration rung for the behavior claimed.
The inventory includes one terminal empty row per file. One source is
complete within the renderer's byte loan domain, two are partial, and all
six test files are replayed. A matching stock failure is still a failure.
The latest run has four such failures outside the assignment.

* **mirror.rs** covers dirty interval packing, consolidation, checked
  backing requests, gap fill, writes, replay and upload commit. Maximum
  backing is u32::MAX bytes. No claim is made for larger native vectors.
* **order.rs** now has K directory edits, row moves on real RcOrderEntry
  slices, split, join, rekey and payload id reuse. K selects the probe,
  work and change sequence. The adapter still retains live owners and
  projects entries for borrowed Rust observers.
* **poses.rs** now stores canonical key bytes, typed claims, digest
  directory, notification FIFO, free list and held range tokens in K.
  Rust materializes an Owner on delivery and lends records::Users and
  capturing writers. The row stays partial. The blocking probes for
  the two rows cover 838 and 373 physical lines respectively.

## Evidence

Rust `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f` with rustc 1.100.1.
K `3214567e49a7c269f30b969994aa3e2fde1541a2`. Linux x86-64.
The group check completed with both Cargo exit codes recorded as 101.
The gate compares failing tests against stock as specified by the shared
workarounds. The test sources in both packages are byte-identical to
the Rust reference.

| Check | Result |
|---|---|
| Storage release, native and Wasm | Built both. Lean approved 840/941, 102 residual diagnostics |
| Generated | 1,000,000 each against unmodified decode, encode, admit, mix and order comparison, including special float words |
| Differential | 876 rows and five native trace summaries. 62 storage tests and 36 retained-key tests passed on each of O3, ASan/UBSan, Pilot and Wasm |
| Selected changes | 181/181 refused with 51 distinct control subsets |
| kmutate | 19 files, 747 attempted, 686 refused and 61 individual equivalence arguments in mutation-survivors.tsv |
| Assigned Rust tests | 33/33 passed including both pose device readbacks on SwiftShader |
| Adapter calls | 75/75 referenced K bindings observed, suppressed and perturbed independently. Cover perturbation caught by generation trace |
| exact-game-render-core | Stock and overlay each had 496 passed, 4 failed and 8 ignored |
| exact-game-2d | Stock and overlay each had 236 passed, 0 failed and 2 ignored |
| Repository | npm run check passed, including 22 caps tests |
| Combined renderer source | Direct production join built native and Wasm, Lean 2302/3075 on each |

The group directory contains coverage.csv, evidence.json, the mutation
records, raw benchmark CSVs and research.md. Run `./check.sh` there
with the environment sourced. The two suite logs are in the scratch
work directory identified by `scratch/steer-pose-final.log` on this lane.

## Measurements

The pre-catalog baseline covers five workloads that completed 21 paired rounds each. Integrated K elapsed
changes versus shipping Rust were +379.87% for mirror, +37.59% for
order, −68.20% for fragmentation, +136.10% for settlement and +41.30%
for owners. All five lost to the comparable optimized Rust path.
Settlement's duplicate control differed by +60.95%. Treat its timing
as noisy. Integrated process peaks ranged from 2,273,280 to 2,605,056
bytes in separate instrumented runs. Keep shipping Rust.

## Blockers and handoff

1. **Owner and observer integration** needs the shared live owner table
   and consumers that accept K rows. The sibling instance contract is
   tested. Its arena provider is absent from the production join and
   the compiler emits C-only arena bindings. Rust retains the live
   objects. A 512-entry local K array exceeds the 4096-byte limit,
   so K edits borrowed row arrays.
2. **Pose handoff** needs the records Users loan and a nonescaping
   encoder interface. Public function parameters cannot accept the
   Rust FnOnce. The host calls it between K preparation and publication.
3. **Large buffers** need a chunked protocol beyond u32 byte offsets
   with a single contiguous writer and dirty commit.
4. **Full Rust suite** has two GPU and two mesh pixel-count failures
   on SwiftShader. The four names and diagnostics match stock. The
   10 ignored tests remain ignored.
5. **Parent gates** stop on undefined Wasm memmove in the shared loans
   probe and an independent 237 vs 238 line mismatch for values/faults.rs.
   Both are outside the group fence. The production join was checked
   separately.

See BLOCKERS.md for reproductions and diagnostics, and storage/NOTES.md
for the exact requests to the lead. Resume the two partial sources when
the shared owner, observer and writer interfaces are available. No push
or independent review was performed.
