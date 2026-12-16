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

The initial group oracle contains 160 Rust and 123 K lines plus a 57-line Python adapter. These are scaffolding. The inherited harness also uses the lead's joined driver, allocator oracle, adapters and generated bindings.

For the integrated comparison use the pinned release test measure_one_late_page. It reports integer nanoseconds per query for 100,000 sparse queries over each of 1,024 and 8,192 entities. After two warm-ups, alternate the first executable over eleven pairs and run a Rust repeat last each round. Compare paired median percentage changes and the interquartile range of the paired changes. Measure process peak RSS separately from the query timer. This comparison includes all the joined providers. It cannot isolate the cost of store routing or page updates.
