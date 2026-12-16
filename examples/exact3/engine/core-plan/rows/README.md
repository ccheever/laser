# Kept rows in exact-core-plan

The table gives the target interface. [Coverage](coverage.csv) records the
part implemented and tested. Paths below are relative to src/state. See
[the parent plan](../PLAN.md) for wire types and publication order.

## What runs now

The position map and both reverse subscription maps are native
`CpRowsIndex` owners. A root token combines a generation and slot. The
owner retains a shared tree for a fork, writes into a private candidate,
restores the published root on failure and releases the tree on close.
IDs are UTF-8 bytes. The cell directory indexes the high and low words
in order. Each terminal stores all 64 position bits and lookup returns a
separate presence bit. The adapter copies values and strings,
and resolves borrowed names from the original kept records when required.
It owns the generated session lifetime. Ordered membership, rank, counts,
prefix allocation, deletion and reuse are K operations.

The run patch is a native `CpRowsPatch` owner. K retains ordered
64-bit spans, inserted positions and UTF-8 identities from staging through
install. The adapter lends the existing candidate names on demand
using K selectors and the K position map. For recurring keys, the
K evaluator compares the supplied values by bits.

One native `CpRowsBatch` owns the published `CpKept` for an
occurrence, its enclosing paths and the plan store backing its value
loans. The enclosing paths use one-based parent and value ids. The
adapter keeps the external allocation pins for identity-sensitive
Rust values and resolves context and lazy call handles at the renderer.
A renderer or installer can retain the generation while a replacement
takes effect. Final release retires its rows, frames and values.

CpRowsPayload keeps ordered reads, slot generations and the mutable
body charge. A new retained row gets its original key and body charges
at publication. The K index stores dirty identities and K orders their
visits. Four rows remain partial. Candidate order vectors, nested row
stores, mounted instances, writes, page landings and ledgers still
belong to Rust providers. See [the requested operations](NOTES.md).
CpRows and CpRowPatch below describe the target session interface.

## Interface

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| rows.rs Nested, Kept, Rows, Patch | CpRowsBatch, CpKeptFrame, CpKept, CpRows, CpRowPatch | The session lends one row store. Each kept record owns its identity, read set, key and payload charges, slots and nested frames. Patch owns the candidate until accepted or discarded. |
| Failure, From<Trap>, From<CoreFault> | status and CpFault | Preserve region site, trap or core fault in the caller's turn. A whole-render request is a separate outcome. |
| Program, WindowHook, WindowHook::borrow, Fns, FNS, Whole, TurnFn | CpKeptLinks and row dispatch | The session retains link handles and the evaluator, windows retains the hook. Temporary frame views last for one call. Retained paths live with the batch. |
| reads_index, identical | cp_rows_reads_index, cp_rows_identical | Borrow code and typed value identities. Compare raw numbers by bits. |
| Program::whole, Rows::placed | cp_rows_whole, cp_rows_placed, cp_rows_walk | Build width, charge, indexes and nested roots before recording reconciled slots. |
| Rows::reads_any, Rows::turn | cp_rows_reads_any, cp_rows_turn | Read the published root. Stage subject, renders, nested turns, deletions, moves and insertions. Reserve before publishing. |
| Fns::rendered, describe, kept, subtree_size, Rows::nested_placed, charge_and_limit, seed_eager, seed_stage_late, seed_copy_live, seed_reader | row observations and test controls | Debug descriptions and deliberate fault seeds belong to the test bridge. |
| rows/index.rs PositionMap, Default, Clone, len, get, insert, remove, Index<&str>, Index<&String> | CpRowsIndex and cp_rows_position operations | One persistent ordered root per snapshot. Immutable lookup, split on writes, retire with the root. Missing indexing is misuse. |
| rows/readers.rs Readers, Default, Clone, ids, contains, count, cells, change, add | CpRowsIndex.count, next_cell, reader and change | Separate direct and nested roots own ordered cell and identity memberships. The last removal retires the cell. |
| rows/runs.rs RunPatch, map_old, index_of, identities | CpRowsPatch.seal, position, lookup, view, cp_rows_identities | A candidate owns surviving triples and inserted identities until order staging. |
| Rows::structure_runs, Recurring as Kept (identity, stands, at, unique_len, identity_index) | cp_rows_structure_runs, cp_rows_edit, cp_rows_recurring, cp_rows_key_equal | Match in new order, coalesce, keep a maximum-weight subsequence. Charge visits to the current turn. |
| rows/install.rs Staged, Rows::prepare_install, install | cp_rows_prepare_install, cp_rows_transfers, cp_rows_install, cp_kept_retain, cp_kept_release | Stage readers, inner subscriptions, positions, sources and instances before core commit. Move staged records without allocating. Discard candidates on refusal. |
| rows/remade.rs Rows::turn_nested, identities, address, kept_under | CpRowsBatch.lineage, cp_rows_turn_nested, cp_rows_identities, cp_rows_address, cp_rows_kept_under | Borrow patched order and frames. Child patches belong to the enclosing occurrence. |
| Rows::remake, remake_at | cp_rows_remake, cp_rows_remake_at, cp_rows_holding, cp_rows_groups | Resolve innermost sites, render, check keys and width, replace superseded patches and recharge. |
| append.rs alias, lengths, committed | cp_rows_projections, cp_rows_alias, cp_rows_lengths, cp_rows_committed | Borrow plan projections and book snapshot. Annotate only eligible steps. |
| Link, appended, rows::Program::occurrences | cp_rows_landing, cp_rows_appended, cp_rows_occurrences | Data owns landing and key ledger. Regions owns forest and templates. Charge the accepted suffix or complete fresh result. |

## Running the checks

Set `RUST_TREE` to the pinned Exact3 root and use the supplied compiler
environment including LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and
CARGO_TARGET_DIR. From this directory run the following commands.

- `./check.sh` rebuilds the native owners and library, checks the current
  base snapshot, regenerates and compares the oracle vectors, runs the
  K tests on the three compiler paths and wasm32, checks fixed mutations
  and skipped calls, then runs the full stock and adapted suites.
  It succeeds only if both packages ran, their named outcomes match,
  the Cargo exits agree with the reported failures and both nonempty
  census files are byte-identical. The pinned Rust census test fails on
  both sides. [Evidence](evidence.json) retains each Cargo exit.
- `./check.sh k` builds the five K archives and runs the portable suites
  using committed inputs. This mode works with `RUST_TREE` unset.
- `./check.sh replay` runs the local gates including 16 snapshot and 12
  run method skips. The [snapshot results](oracle/adapter-evidence.json)
  also record checks of the K calls inside each method. The harness
  compares one million generated inputs per operation in the trace.
- `./check.sh sweep` checks the [sample](oracle/sweep.tsv) against
  [the manifest](oracle/sweep-inputs.json) and resamples changed K
  sources. After a test-only change, name each affected unit, for
  example `./check.sh sweep runs`. The fast stage runs just the focused
  tests. Survivors get a second check and each equivalence needs an
  entry in [the ledger](mutation-survivors.tsv).
- `./check.sh bench` alternates optimized Rust and K maximum-weight run
  selection over identical sequences. [The baseline](baseline.json)
  includes scratch allocation, checksums and process peak RSS.

Fresh results go under `$CARGO_TARGET_DIR/cp_rows/`. The main check
writes `evidence.json` and `adapter-evidence.json` there, the benchmark
writes `baseline.json` and mutation outputs go into `sweep/`. Checked-in
reports are reviewed snapshots of those files. Only the explicit
`harvest` mode refreshes Rust vector fixtures in this directory.

## Size and accounting

The 23 local K fragments total 1,479 lines. The scaffolding contains
2,799 lines of harness and test code under oracle outside adapter,
1,306 lines of adapter and native probes inside adapter and six lines
in check.sh. These counts exclude data, generated files and vendor
copies. Only the seven source paths in [coverage.csv](coverage.csv)
contribute to the lane totals. No test files belong to this group.
