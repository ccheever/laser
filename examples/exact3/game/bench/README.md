# exact-game-bench in Laser K

## Implemented scope

K selects workload cells, computes the independent page laws, maintains
first-write and promotion state, saves complete old poses and stamps
into typed journal storage and executes packed and bitmap-driven joins. The timer consumes
one elapsed time per host callback. A capture action orders release and
capture around a simulation tick. K also supplies forest transforms,
parent links, movers and the timing schedule for both simulations.
The CLI retains the measured fields in K-defined rows. K selects the
first applicable baseline and computes the copy and join comparisons.

In the adapter Rust still owns Sim, checkpoint handles, live component
columns, the production query traversal, retained page payloads, clocks
and report formatting. The independent K column and journal replays do
not replace that engine. No Cargo package at the pin depends on this
benchmark.

Generated float probes compare arithmetic NaNs by class and all other
results by bits, including signed zero.

## Checks

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`.
Keep both writable directories outside the checkout. Use the platform's
C compiler and archiver or set `CC` and `AR`. The host supplies any SDK.
Run `./check.sh k` for the native and Wasm builds plus native replay
against the committed [vectors](oracle/vectors.txt), with no Rust tree.

For `./check.sh` also set `RUST_TREE` to the Exact3 root above `game/`
and select its pinned Rust toolchain. Set `K_PIN` to the compiler's full
Git hash. The check records that value, the binary hash, the output of
`rustc --version` and the Rust checkout revision. For a Rust source
archive set `EXACT3_PIN` to the reference's full Git hash.
Cargo runs offline and locked. The check compares regenerated vectors,
runs Lean on both targets, executes optimized native, ASan/UBSan, Pilot
and Wasm, rejects targeted mutations, and runs the original Rust suites
against stock and a separate adapter copy. Test failures retain their
nonzero exit status.

The first output line names a fresh directory under `CARGO_TARGET_DIR`.
The full run writes `evidence.json` there. Run `./check.sh bench` for
six alternating timing pairs and `bench.csv`. Review those files before
refreshing the [evidence](evidence.json) and [samples](oracle/bench.csv)
in this directory. Neither command updates the checkout.

The check verifies [sample hashes](oracle/samples.json) against the
compiler, source, vendor and replay inputs. Historical samples retain
their original pins. The evidence distinguishes them from samples with
the current input digest. Sweep only a changed implementation or vector.

For a new sweep use `kmutate FILE.lsrk --root . --max 40 --jobs 2`
with the affected groups as the fast command and
`--run 'python3 -B oracle/mutate.py'` for the complete vector replay.
Run it in this directory. The normal checkout checks the input hashes
separately, outside the faulted copy.

The [audit response](AUDIT-RESPONSE.md) maps the findings to their tests.
The original integration counts exclude supplemental tests. A separate
build returns early from one generated binding at a time and requires a
passing test to fail with the injected error. Evidence lists the witness
for each entry.

Clock samples are nonnegative integer nanoseconds converted to f64. The
direct fold also tests both orders of signed zeros by bit pattern. No
computed NaN is part of the timing oracle.

The harness and replay contain 1119 lines, the adapter contains
360 lines and the launcher adds 14 lines. Counts use `wc -l` for Rust,
K, Python and JavaScript under `oracle/` and `oracle/adapter/`. They
exclude generated bindings, vectors, TSV files and other build output.

## Interface plan

The table covers the Rust surface, including planned names. Consult the
[ledger](coverage.csv) for the implemented subset. A planned name alone
does not imply a callable function. Shared core declarations are vendored
unchanged. New numeric rows have one public definition and explicit imports.
The harness expands them once into the ordered native and Wasm joins,
which also contain private vendor types.

| Rust module | Rust surface | K counterpart | Owner and lifetime |
|---|---|---|---|
| lib | SIZES, scramble, least | gb_size, gb_scramble, gb_least | K selects sizes, mixes indices and reduces samples. Host clocks the callback. |
| copies | Placed.pose, Stamp.at, Shell.values, Cargo.values, Trim.values, Mover, Copies<ROWS> Game registration/setup/tick, list | GbColumns, gb_setup, gb_tick | Simulation owns registered rows and presence bits. |
| copies | Moving(entities, percent, clustered), moves | GbMoving, gb_moves | Copy of a workload description. |
| copies | Cadence(None, EveryTick, EightHeld), Cell(moving, rows, cadence), cells, copies_cells, copies_param | GbCell, gb_cells, gb_param | K enumerates cells in measurement order. |
| copies | Cell.law, Law(pages, copied, hashed) | gb_copy_law, GbCopyLaw | Pure page scan with a partial tail. |
| copies | Run.sim, new, tick, counted, copies_new, copies_ticks, copies_free | GbRun, gb_run_new, gb_run_tick, gb_counted, gb_free | Run owns Sim and releases superseded checkpoints. |
| copies | Journal.bytes, tick, Journaled.new, tick | GbJournal, gb_note, gb_journal_tick, gb_journal_new | Journal owns first-write bits, page counters, saved rows and promotions. |
| copies | Times(tick, hash, restore, journal, journal_bytes), measure | GbTimes, gb_copy_measure | Driver owns sample minima and restores. |
| hier | Movers.list, Forest, Idle, Game registration/setup/tick, list | GbForest, gb_tree, gb_move | World owns transforms, parent links and mover list. |
| hier | Grove(entities, trees, leaves), law, Row(grove, rows, tick, idle), measure | GbGrove, gb_hier_law, GbHierRow, gb_hier_measure | K selects movers and counts affected rows. Runner owns both simulations. |
| joins | A(x,rest), B(y,rest), C(z,rest), Shape(entities,one_in), matches, rows, Joins<ROWS>, Game registration/setup/tick, list, world | GbShape, gb_matches, gb_rows, gb_world | World owns three columns and presence masks. |
| joins | Shape.law, Law(matched, words, pages), Counts(inspected, words, written, marked, prepared), count | gb_join_law, GbJoinLaw, GbCounts, gb_count | K predicts work independently of observed counters. |
| joins | read, read_each, read_by_hand, read_packed, write, write_each, write_packed | gb_read, gb_read_each, gb_hand, gb_read_packed, gb_write, gb_write_each, gb_write_packed | Borrow pages for each query, edit C only on a write. |
| joins | Row(shape, rows, write, law, counts, iter, each, hand, packed), measure | GbRow, gb_join_measure | Runner owns packed baselines and times. |
| main | main (binary) | gb_baseline, gb_prices, GbCopyTime, GbJoinTime | K reads the measured rows in arrival order. Rust lends both buffers and prints the result. |

## Additional implemented entries

| Rust module | Rust surface | K counterpart | Owner and lifetime |
|---|---|---|---|
| hier | Forest.setup, tick and measure | gb_forest, gb_translate, gb_profile, gb_measured | K requests spawn, parenting, movement, simulation and timing. The host retains the entity handles. |
| lib | least callback | gb_time, gb_elapsed | K requests one sample at a time and retains the least. |
| copies | Run.tick, Journal.tick | gb_capture, gb_reset, gb_record, gb_journal | K retains row and promotion cursors. The host copies physical pages and holds checkpoints. |
| joins | rows, read and write | gb_rows, gb_query | K updates matching entries of the borrowed C column. |
| main | verdict and relative cost | gb_met, gb_bar, gb_added, gb_dearer | Host prints the result. |
