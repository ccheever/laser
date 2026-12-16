# Store group

This group covers game/store/src/{lib,column}.rs and the five integration files in [coverage.csv](coverage.csv). Run `./check.sh` after sourcing the lane environment. In another checkout supply RUST_TREE, LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR. Use `./check.sh bench` for timing and peak resident bytes.

## Interface and state

This is the target interface. Each method in a list takes the prefix shown unless an existing implementation is named. [Coverage](coverage.csv) limits what is implemented and tested. Shared declarations belong to the [lead](../types.lsrk). The [crate interface](../README.md#public-interface) maps every re-export from other groups, including ColumnStats and all its fields. The re-exports introduce no second owner.

| Rust | K | Owner and publication |
|---|---|---|
| Revision(pub u64), Copy, Clone, Debug, Default, Eq, PartialEq, PartialOrd, Ord | u64 with zero default and numeric comparison, gs_advance | Shared clock advances before each mark. Rust formats Debug. |
| Store, new, columns, slot | GsStore, gs_store_ with GsRegistration and gs_listed_slot | Store registers each list in order after geometry validation. Host holds the type witnesses and names. |
| Store::set_fallback, fallback, has, own_has, own_has_slot, own_pages | gs_bind, gs_store_ | Destination owns its single edge. Publish only a valid new binding. Only reads may fall back. |
| Store::len, is_empty, at, alive, spawn, despawn | gs_store_, gs_allocator_request/spawn/despawn/matches, gs_column_absent | Allocator publishes generation before liveness and retires terminal generations after removal. |
| Bundle::insert, sealed write for (), C and tuples of 1 through 8 | gs_bundle_insert | Store validates the target once. Rust owns heterogeneous values and tuple dispatch. |
| Store::insert, remove, clear | gs_store_ over gs_column_ | Exclusive owner publishes presence after initialization and clears it before a move or drop. |
| Store::get, get_mut, require, require_mut, pages | gs_store_ over gs_loan_ and holds | A guard releases all acquired holds. Failure to hold the fallback must release the primary. Host lends the typed reference. |
| Store::query, observed_query | gs_store_ over gs_query_ | Query group owns the plan and holds. The observer belongs to the caller. |
| Store::read_only, frozen, ReadOnly and Drop | gs_store_, gs_read_only_drop | Shared freeze bit, cleared by host guard destruction. |
| Store::poisoned, work, pages_copied, column_stats, reset_column_counters | gs_change, gs_store_, gs_stats_ | Shared owns the latch, operation and cause, work and copy totals. Per-column counters survive until reset. |
| Column, kind, pages, page_rows, page_word, Drop | GsColumn, gs_column_ | Table retains page ids. Column owns stamps, two recent windows, cache, floor, preparation and deferred releases. Poison suppresses cleanup. |
| Shared::advance, poisoned, whole, changing, Reading::column and Drop, Column::release | gs_advance, gs_change, gs_column_ | Private module interfaces. Keep the active bit on unwind and latch caught refusals. Release retired pages only after the last hold. |

Rust still has the component representation, host panic and unwinding, and typed loan lifetimes. A portable handle cannot be cast to a reference. Source line totals here follow the shared ledger, which counts a trailing blank line per file (4,504 versus 4,497 newline characters in the brief).

## Measurement plan

Compare identical optimized store operations on the same seeded indices, validating all outputs. Alternate Rust and K first after warm-up, retain the raw pairs and a repeat Rust control, and report median paired change and separate process peak RSS. This is a baseline on a shared machine. No shipping decision follows from it.

The stamp benchmark compares the optimized prepared part of Column::mark with one synchronous binding call per update. [Raw samples](bench.json) include the Rust repeat and the checksum. No allocation, clone or page preparation is timed.

For the integrated comparison use the pinned release test measure_one_late_page. It reports integer nanoseconds per query for 100,000 sparse queries over each of 1,024 and 8,192 entities. After two warm-ups, alternate the first executable over eleven pairs and run a Rust repeat last each round. Compare paired median percentage changes and the interquartile range of the paired changes. Measure process peak RSS separately from the query timer. This comparison includes all the joined providers. It cannot isolate the cost of store routing or page updates.

## Reproduction

Use the toolchain from the pinned game workspace for ordinary Cargo and rustc commands. The Miri check needs the installed nightly-2026-08-21 toolchain and its prepared MIRI_SYSROOT. On macOS the script looks for the installed cache. In a checkout exported without git metadata provide EXACT3_PIN. The script also uses Node, Python 3, a C linker, and kmutate for a fresh sweep. It builds in the parent directory of CARGO_TARGET_DIR. Keep that directory private to one run.

* Run `./check.sh` for the stock suite, byte session, Miri, compiled contracts, shared join, adapted suite, native case pairs, wrong answers and release cases. It verifies the inputs of the recorded mutation sweep and runs a new sweep on mismatch. The shared root command regenerates the common part of [the evidence](evidence.json). This group command adds the individual reports.
* Run `./check.sh audit` for a fresh sample of up to 40 faults per production file. See [the mutation report](mutation-results.json) and [equivalences](mutation-survivors.tsv).
* Run `./check.sh slice` for the local page, fallback and poison observations, `./check.sh bytes` for the independent owner, or `./check.sh miri` for the strict-provenance alias witness. The Miri bridge exchanges only integers and booleans in scratch.
* Run `./check.sh bench` for row stamps. Run `./check.sh sparse` after the main check to use the release binaries for the [sparse query samples](sparse.json).

## What is included

The six production K files contain 319 lines, including the independent 128-line byte owner. The group scaffolding comprises 573 Rust lines, 319 K test lines, 1,085 Python lines and 12 shell lines. These figures include the adapters (155 lines of Python generating Rust and 43 lines for the Miri exchange). They exclude generated bindings, vectors and the shared lead harness. The byte owner is limited to initialized byte representations and a single retained table. Typed Rust bundles, component hooks, original panic formatting and pointer lifetimes remain with Rust. See [blockers](BLOCKERS.md).

The [case report](cases.json) tracks all five integration files via the original Rust assertions, live K entry names and first-line panic messages. These cases exercise the mixed implementation. The nine portable families and independent byte tests are the subset with differential and Wasm replays. The [answer controls](answers.json) run in another scratch build and replace each successful return or buffer effect independently.
