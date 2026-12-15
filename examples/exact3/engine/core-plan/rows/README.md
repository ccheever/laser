# Kept rows in exact-core-plan

The table gives the target interface. [Coverage](coverage.csv) records the
part implemented and tested. Paths below are relative to src/state. See
[the parent plan](../PLAN.md) for wire types and publication order.

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| rows.rs Nested, Kept, Rows, Patch | nested frame loan, CpKept, CpRows, CpRowPatch | The session lends one row store. Each kept record owns its identity, read set, key and payload charges, slots and nested frames. Patch owns the candidate until accepted or discarded. |
| Failure, From<Trap>, From<CoreFault> | status and CpFault | Preserve region site, trap or core fault in the caller's turn. A whole-render request is a separate outcome. |
| Program, WindowHook, WindowHook::borrow, Fns, FNS, Whole, TurnFn | CpKeptLinks and row dispatch | The session retains link handles and the evaluator, windows retains the hook. No frame or loan outlives its call. |
| reads_index, identical | cp_rows_reads_index, cp_rows_identical | Borrow code and typed value identities. Compare raw numbers by bits. |
| Program::whole, Rows::placed | cp_rows_whole, cp_rows_placed | Build width, charge, indexes and nested roots before recording reconciled slots. |
| Rows::reads_any, Rows::turn | cp_rows_reads_any, cp_rows_turn | Read the published root. Stage subject, renders, nested turns, deletions, moves and insertions. Reserve before publishing. |
| Fns::rendered, describe, kept, subtree_size, Rows::nested_placed, charge_and_limit, seed_eager, seed_stage_late, seed_copy_live, seed_reader | row observations and test controls | Debug descriptions and deliberate fault seeds belong to the test bridge. |
| rows/index.rs PositionMap, Default, Clone, len, get, insert, remove, Index<&str>, Index<&String> | CpRowsIndex and cp_rows_position operations | One persistent ordered root per snapshot. Immutable lookup, split on writes, retire with the root. Missing indexing is misuse. |
| rows/readers.rs Readers, Default, Clone, ids, contains, count, cells, change, add | cp_rows_readers operations | Separate direct and nested roots own ordered cell and identity memberships. The last removal retires the cell. |
| rows/runs.rs RunPatch, map_old, index_of, identities | CpRunPatch, cp_rows_map_old, cp_rows_index_of, cp_rows_identities | A candidate owns surviving triples and inserted identities until order staging. |
| Rows::structure_runs, Recurring as Kept (identity, stands, at, unique_len, identity_index) | cp_rows_structure_runs, cp_rows_recurring | Match in new order, coalesce, keep a maximum-weight subsequence. Charge visits to the current turn. |
| rows/install.rs Staged, Rows::prepare_install, install | cp_rows_prepare_install, cp_rows_install | Stage readers, inner subscriptions, positions, sources and instances before core commit. Move staged records without allocating. Discard candidates on refusal. |
| rows/remade.rs Rows::turn_nested, identities, address, kept_under | cp_rows_turn_nested, cp_rows_identities, cp_rows_address, cp_rows_kept_under | Borrow patched order and frames. Child patches belong to the enclosing occurrence. |
| Rows::remake, remake_at | cp_rows_remake, cp_rows_remake_at | Resolve innermost sites, render, check keys and width, replace superseded patches and recharge. |
| append.rs alias, lengths, committed | cp_rows_alias, cp_rows_lengths, cp_rows_committed | Borrow plan projections and book snapshot. Annotate only eligible steps. |
| Link, appended, rows::Program::occurrences | cp_rows_appended, cp_rows_occurrences | Data owns landing and key ledger. Regions owns forest and templates. Charge the accepted suffix or complete fresh result. |

Run `./check.sh` with RUST_TREE pointing at the pinned Exact3 tree, LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR set. The benchmark
`./check.sh bench` alternates optimized Rust and K maximum-weight run
selection over identical sequences. Compare elapsed nanoseconds for a full
batch including scratch allocation, check every checksum and retain peak RSS
of each process. Shared-machine samples give a baseline only.
