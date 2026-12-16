# Contract CLI bake group

**No rows were raised.** The three new K helpers and all five
previously adopted paths are in use in the adapted checkout. The three
affected sources remain partial at rung 2. The check uses Exact3 fa6a2bcc, compiler 3214567e and
Rust 1.100.1. [Evidence](evidence.json) records the commands, checks,
remaining failures and comparison of both complete test runs.

| Highest rung | Rust files | Scoped lines | Status |
|---|---:|---:|---|
| 0 | 3 | 795 | Test files awaiting end-to-end K replay |
| 1 | 0 | 0 | |
| 2 | 7 | 3,121 | Four complete files (650 lines) and three partial files (2,471 lines) |
| 3 | 0 | 0 | |
| 4 | 0 | 0 | |

[Coverage](coverage.csv) counts each of the ten files at its full
length, including Rust retained in a partial file.

## What moved to K

The library has 32 entry points across 30 local implementation files.
The lead's records and operations are imported unchanged.

* **mod.rs** uses BakedSession, BakeEval, BakeFrame and BakeScope
  for settings, ordered fact refresh, resource and derive tables,
  cache invalidation, slot resolution, component dispatch and the
  live frame prefix. The shared memo pair stores IDs for the K
  value pool. The shared catalog replaces four Rust flag columns. K also selects whether to publish a projection.
  Rust still supplies VM execution, typed payloads, DataSource and
  Store calls, the full viewport and the typed style tree.
* **layout.rs** uses the shared Frame and per-view table. K computes
  child offsets, merges fragments and supplies frame reads. Rust
  resolves inherited style and submits the layout job.
* **tree.rs** uses TreeBuilder, its sites and the shared frames. K
  allocates view IDs, records sites, edits the stack, applies the
  style graph and supplies accepted roots. The K operation arena
  replaces the Rust builder vector. Rust still evaluates bindings,
  binds themes and supplies typed property and patch values.

The style batch uses the kernel's tree export. I retained typed Rust
materialization because layout needs StyleTree and its fields are
private. The Rust constructor receives K's graph, ordered roots and
payload destinations. Session frames stay in the K table. The public
testing API copies K's result into the caller's Rust map.

## Verification

* All 2,756 fixed vectors and 76 guards passed all three arms of
  `laser test` (2,832 tests). Optimized WebAssembly passed the same
  2,756 vectors and additional boundary checks. Both optimized
  builds recorded 1,713 Lean approvals and 1,079 residual checks.
  The [native size test](oracle/limits.json) caught the overflow fault.
* The generator compared 52,001,408 answers in 1,000,000 seeded rounds
  plus boundary cases. Counts include repeated inputs. Generated
  floating-point comparisons accept NaNs by class on the numeric
  paths in [README.md](README.md). Every entry rejected both an
  omitted call and a corrupted result. All 43 named K faults
  produced failing parity tests.
* [The three edited K files](oracle/revision-seeds.tsv) had 119
  refusals in 120 mutations after rechecks, including the separate
  [stale catalog probe](oracle/catalog-refusal.tsv). The remaining
  [equivalent change](mutation-survivors.tsv) affects an unreachable
  byte count. [Per-file results](oracle/mutation-files.tsv) retain
  earlier evidence for the 27 unchanged files. Overall 1,188 of
  1,200 mutations were refused and 12 were equivalent.

## Integration

`./check.sh` exited 1. Stock and adapted contract runs had identical
sets of 116 failing tests. All 19 dependent tests passed in both runs.

| Suite | Stock passed | Stock failed | Adapter passed | Adapter failed | Ignored per run |
|---|---:|---:|---:|---:|---:|
| contract | 2,275 | 116 | 2,275 | 116 | 4 |
| exact-agent-mcp | 19 | 0 | 19 | 0 | 0 |
| Inline bake tests | 4 | 0 | 4 | 0 | 0 |
| MIDI | 5 | 0 | 5 | 0 | 0 |
| Baked release | 2 | 1 | 2 | 1 | 0 |
| Refreshes | 2 | 5 | 2 | 5 | 0 |

The last four rows are subsets of contract. All six scoped panic
messages matched after normalizing thread IDs and ordering. I verified
the assigned Rust tests, core_runner.rs and inline tests against the pin.

The 10 ms Forma budget failed in both runs. The breaking write took
11.990540 ms stock and 12.154238 ms adapted. These tests run on a
shared host.

[The MIDI benchmark](oracle/revision-bench.csv) measured medians of
7.84 ms Rust and 124.79 ms K for 100,000 shape checks over nine pairs.
Packing is excluded. Both loops allocated zero bytes through the Rust
allocator. K borrowed 441 input bytes and 256 output bytes. The sample
covers one diagnostic path and does not measure session throughput.

## Remaining work

[Blockers](BLOCKERS.md) includes minimal callers and retained line
counts. The session needs typed value and executable storage, VM and
provider callbacks and root font installation in the kernel. Layout
needs inherited direction and font size. Recursive tree emission needs
theme binding and restoration. The three test paths need driver
compilation. MIDI also needs path warnings and step parsing. Refreshes
and baked release depend on the runtime group's live runner.
[Notes for the lead](NOTES.md) describe the storage required to link
the typed evaluator, style and layout producers.
