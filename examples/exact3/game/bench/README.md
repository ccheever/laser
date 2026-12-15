# exact-game-bench in Laser K

The table specifies the intended interface and ownership. Record fields travel with their record. See [coverage](coverage.csv) for implemented subsets. Unported operations and storage remain with the Rust reference. The frozen core declarations are copied verbatim in vendor/game/core.

Run `./check.sh` for evidence or `./check.sh bench` for paired timings from a sourced lane environment. Scaffolding initially contains zero lines.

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
