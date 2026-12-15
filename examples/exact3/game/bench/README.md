# exact-game-bench in Laser K

## Implemented scope

K selects workload cells, computes the independent page laws, maintains
first-write and promotion state, saves old words into borrowed journal
storage and executes packed and bitmap-driven joins. The timer consumes
one elapsed time per host callback. A capture action orders release and
capture around a simulation tick. K also supplies forest transforms,
parent links, movers and the timing schedule for both simulations.

In the adapter Rust still owns Sim, checkpoint handles, live component
columns, the production query traversal, retained page payloads, clocks
and report formatting. The independent K column and journal replays do
not replace that engine. No Cargo package at the pin depends on this
benchmark.

## Checks

Run `./check.sh` with `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`,
`CARGO_TARGET_DIR` and `RUST_TREE` set. The Rust tree is the root above
`game/`. A sourced lane supplies a default tree and pin files. Outside the lane,
set K_PIN and EXACT3_PIN to the full tool and reference revisions. Cargo runs locked
and offline. The harness joins production K in the order listed in
`modules`, verifies both targets with Lean, compares regenerated vectors
with [the recorded answers](oracle/vectors.txt), runs three K execution
arms and Wasm, and rejects seeded edits. The Rust suite runs both on
stock and on a separate adapter copy. A failing test leaves a nonzero
exit and is retained in [evidence](evidence.json).

Run `./check.sh bench` for six alternating pairs with checksums and peak
process RSS. The [samples](oracle/bench.csv) time only the named workload
in [research](research.md). All build products stay under the target
directory. The harness and replay contain 567 lines and the adapter
contains 175 lines. These are physical lines of Rust, K, Python and
JavaScript under the two oracle directories, excluding vectors, mutation
data and generated bindings. The shell launcher adds 21 lines.

## Interface plan

The table covers the Rust surface, including planned names. Consult the
[ledger](coverage.csv) for the implemented subset. A planned name alone
does not imply a callable function. Shared core declarations are vendored
unchanged. The production modules avoid imports so private types can cross
the joined source and the same file can build for Wasm.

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
| main | main (binary) | gb_report | Host prints measurement rows and bars. |

## Additional implemented entries

| Rust module | Rust surface | K counterpart | Owner and lifetime |
|---|---|---|---|
| hier | Forest.setup, tick and measure | gb_forest, gb_translate, gb_profile, gb_measured | K requests spawn, parenting, movement, simulation and timing. The host retains the entity handles. |
| lib | least callback | gb_time, gb_elapsed | K requests one sample at a time and retains the least. |
| copies | Run.tick, Journal.tick | gb_capture, gb_journal | Host performs ordered capture actions. K writes row and page loans. |
| joins | rows, read and write | gb_rows, gb_query | K updates matching entries of the borrowed C column. |
| main | verdict and relative cost | gb_met, gb_bar, gb_added, gb_dearer | Host prints the result. |
