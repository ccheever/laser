# Graph audit response

The review of f871cbfb9 confirmed three rows at rung 3. The [ledger](coverage.csv)
keeps 1,473 source lines complete and 504 test lines replayed. Each
fixture has six cases. All counts use wc -l. Repeated executions, mutation
tests and dependent suites add no coverage rows.

## F1. Checkout and host portability

[check.sh](check.sh) enters its own directory and gets all tools, trees
and outputs from the environment. The shared build helper belongs to the
lead. [host.py](oracle/host.py) gives its standalone rlib build a private
environment with CARGO_PROFILE_RELEASE_LTO=false. The Cargo suites keep
the workspace release profile for paid_by_use. On Darwin, xcrun selects
the SDK linker for clang's ld64.lld lookup in a disposable directory.
The wasm-ld search stays intact.

[replay.py](oracle/replay.py) checks six fields before using ordinary zip.
The adapter locates imports and [refusal answers](oracle/refusals.txt)
relative to the module. Running integrate.py with SMALL=1 from outside
the checkout passed both original fixtures, their additional joined
runs, the refusal comparison and the token check.

Linux verification used a git archive and explicit tool and tree paths.
The separate build omitted RUST_TREE, EXACT3_BASE and the lane variables.
Python's 3.9 grammar accepted all graph modules and the three imported
shared modules. A simulated Darwin lookup checked native linker
selection and preservation of wasm-ld. A real Darwin host was unavailable.

## F2. Surviving mutations

The reviewer found wrong answers in changed programs. The clean K
implementation agreed with the original Rust on these inputs. The first
four entries of [mutations.py](oracle/mutations.py) reproduce the faults.
Each clean test passed and each corresponding change failed a test.

| Fault | Regression and expected outcome |
|---|---|
| M5, FIFO capacity | [drain_exact](tests/audit.lsrk) leaves the queued final hold intact with no spare cell. With one spare cell, consuming the head provides exactly enough space for space 7 followed by lines 8. |
| M6, second percentage basis | [Stock Rust](oracle/cases.rs) stores sizes 11 and 22 under (100, 200). Both exact reads hit. (100, 300) and (99, 200) miss independently. [K](oracle/cases.lsrk) replays the four answers. |
| M10, finished epoch | [cache_epoch](tests/audit.lsrk) publishes node (1, 1) in space 7 at epoch 1. Operation 8 refuses epoch 2 without changing the cache, hold or queue. Epoch 1 succeeds and adds a hold. |
| M7, content node | [columns](tests/owners.lsrk) changes only the content node, verifies refusal and the unchanged hold and directory, then restores it and verifies a successful install. This also runs below the dependent columns suite. |

The seed 17 sweep applied kmutate to every file in SOURCES. The
[raw report](oracle/km.tsv) contains 252 immediate refusals, 26 initial
survivors and two timeouts. Three changes have [equivalence arguments](mutation-survivors.tsv).
The remaining 23 survivors and both timeouts now fail focused tests.
The follow-up tries every matching operator on ambiguous lines, giving
28 rejected substitutions. It skips no timeout. The two damaged link
cases run before another lookup can follow a cycle.

```sh
GRAPH_SEED=17 ./oracle/seed.sh $(cat SOURCES)
python3 -B oracle/recheck.py lifetime services drain records cache
```

The first command writes fresh reports under CARGO_TARGET_DIR/graph.
The second reads the committed initial report. Additional regressions
cover recycled slots, nonfinal holds, fresh and stale callbacks, child
multiplicity, directory dispatch, full poll queues, solver and kind
limits, mixed intrinsic pools, eviction cutoffs, victim reservations,
page hits, table capacity and chain ownership.

## F3. Scaling and resource lifetime

[records.lsrk](records.lsrk) indexes full node keys with a chained hash
table, keeps rows dense on removal, and rehashes on geometric growth.
Expected lookup and amortized insertion cost are constant. Colliding
keys still require a chain walk. Retirement selects the last live row.
Reference reporting uses in-place heapsort with worst-case O(n log n)
time. The tests exercise capacity, growth, moved rows, chain unlinking,
generation changes and a 32-entry sort after slot reuse.

[drain.lsrk](drain.lsrk) allocates internal handles from a free list.
The adapter returns them when columns, list directories, chunks, line
offers and iterator continuations finish. Suspended callbacks keep their
identity across reentry. Inline children need no directory handle.
The test cycles one handle 100 times in three slots while another stays
live, and checks exhaustion, double return and reuse. This removes the
cumulative operation limit. Live loans still have finite u32 capacity.
Fragment IDs retain the original independent allocation rules.

[NodeCache](oracle/adapter/cache.rs) allocates its words on first update.
The read ABI borrows the storage or a constant empty row. A lookup,
intrinsic read or held iterator step makes no heap copy. The fresh
[scaling measurements](oracle/scale.csv) and [paired fragment workload](oracle/latest.csv)
include the actual adapter. See [research.md](research.md) for costs.

## F4. Shared base

Graph has no private vendored base files. The lead has refreshed its
table. The text group owns the old text provider. The graph [join](oracle/join.py)
checks table, text and the five used libm sources against the published
snapshots, rejects unknown bytes and selects 006 for all seven inputs.
Adding a byte to a scratch table raised a ValueError. The check prints
the version matched and the version joined. The [lead notes](NOTES.md)
explain the remaining peer refresh and detached API copies. The build
also uses the lead's checked layout-unit product for LLVM 22.

## F5. Evidence and runtime checks

The [report](evidence.json) records the current joined digest, both Lean
counts, actual compiler and Rust versions, vectors, commands and suite
totals. The 38 standalone binding skips belong to rung 2. A separate
fault-injecting library tests 26 entries through the actual Rust adapter
at rung 3, including flags, previous-child matching, space normalization
and acquisition. Each driver must first pass, then report that it took
the requested early return and fail or produce a different Rust answer.
Both flex and grid run alongside layout and columns with ignored tests
enabled. No adapter skip, fixture rerun or dependent test is counted as
an extra assigned file.

## Clean rerun

The archive of 5bbaf27e5 passed on Linux x86-64 with compiler
9d7587d8 and Rust 1.100.1. The source and test inputs are unchanged
by the subsequent compiler merge. The full tree digest was identical
before and after the check. The joined K source hash matched the final
checkout. Both native and Wasm builds also passed without Rust sources
configured.

| Check | Result |
|---|---|
| Lean on each target | 4,145 of 7,354 approved, 3,209 residual |
| Rust input rows and private tests | 407 rows and 43 private tests in 85 batches |
| Native O3, ASan/UBSan, Pilot and Wasm | All 85 batches passed on each arm |
| Selected K faults | 54 rejected |
| Standalone binding bypasses and live adapter bypasses | 38 and 26 rejected respectively |
| Rust suites including ignored cases | 115 layout, 22 columns, 68 flex, 65 grid |
| Additional joined fixtures | 6 publication and 6 reuse |
| Differential results | 58,376 trace events, 41 refusal and boundary results, 1,048,576 token offers matched |
