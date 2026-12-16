# Render-core storage report

2026-12-16 · branch `lane/game-render-core-g-storage` · last integration
`6af607bf61be4bbfdfd014c4a646cadb917ebcd5`. Changes in the Laser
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
complete, two are partial, and all six test files are replayed. A matching stock failure is still a failure.
The latest run has four such failures outside the assignment.
No row changed status. The expanded behavior is recorded in each
source row and verified separately in its commit.

* **mirror.rs** covers dirty interval packing, consolidation, checked
  backing requests, gap fill, writes, replay and upload commit. K now
  plans byte windows with u64 offsets. The host supplies backing and
  calls one contiguous writer. K publishes the dirty run on success.
* **order.rs** stores typed rows, owner key bytes and live prefix
  lengths in K. K also selects probes, moves rows, retires payloads
  and emits the mirror suffix. Rust projects the original Entry type
  for List::bucket and Observer::touch. This keeps the row partial.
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
| Storage release, native and Wasm | Built both. Lean approved 870/992, 124 residual diagnostics |
| Generated | 1,000,000 cases each for 14 operations across pose, order, owner keys and mirror against original Rust using the same seeded stream |
| Boundary | Real 4294967304-byte backing, cut at 4294967300, one writer and one merged upload. Split keys tested with seven-byte loans |
| Differential | 876 rows and five native trace summaries. 67 storage tests and 36 retained-key tests passed on each of O3, ASan/UBSan, Pilot and Wasm |
| Selected changes | 197/197 refused with 55 distinct control subsets |
| kmutate | 21 files, 827 attempted, 764 refused and 63 individual equivalence arguments in mutation-survivors.tsv |
| Assigned Rust tests | 33/33 passed including both pose device readbacks on SwiftShader |
| Adapter calls | 87 call sites in the inventory. 72/72 bindings observed, suppressed and perturbed independently. Generation trace caught the cover change |
| exact-game-render-core | Stock and overlay each had 496 passed, 4 failed and 8 ignored |
| exact-game-2d | Stock and overlay each had 236 passed, 0 failed and 2 ignored |
| Repository | npm run check passed, including 22 caps tests |
| Combined renderer source | Direct production join built native and Wasm, Lean 2390/3196 on each |

The group directory contains coverage.csv, evidence.json, the mutation
records, raw benchmark CSVs and research.md. Run `STORAGE_LARGE_PROBE=1 ./check.sh` there
with the environment sourced. The two suite logs are in the scratch
work directory identified by `scratch/steer-windows.log` on this lane.

## Measurements

The windows series contains 21 paired rounds for each of five workloads.
Integrated K elapsed changes versus shipping Rust were +830.81% for
mirror, +74.83% for order, −66.95% for fragmentation, +259.62% for
settlement and +4.63% for owners. Only owners beat matched Rust,
by 7.82%. The owners interval against stock includes zero. Settlement's
duplicate control differed by +60.85%. Integrated process peaks ranged
from 2,285,568 to 2,662,400 bytes in separate instrumented runs.
The mirror profile shows 642006 calls for 128000 small writes.
Keep shipping Rust.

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
3. **Full Rust suite** has two GPU and two mesh pixel-count failures
   on SwiftShader. The four names and diagnostics match stock. The
   10 ignored tests remain ignored.
4. **Parent gates** stop on undefined Wasm memmove in the shared loans
   probe and an independent 237 vs 238 line mismatch for values/faults.rs.
   Both are outside the group fence. The production join was checked
   separately.

The generated float comparisons cover every parameter with both zeros,
infinities, subnormals and NaNs by bits on x86-64. The run makes no
claim for arm64 or conflicting simultaneous NaN payloads. The large
backing probe relies on lazy zero allocation. It does not characterize
physical memory use of a fully populated 4 GiB buffer.

See BLOCKERS.md for reproductions and diagnostics, and storage/NOTES.md
for the exact requests to the lead. Resume the two partial sources when
the shared owner, observer and writer interfaces are available. No push
or independent review was performed.
