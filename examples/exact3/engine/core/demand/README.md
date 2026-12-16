# Demand: typed scalar cells, guarded pulls and phase-local settlement

Run `./demand/check.sh` from the core directory with the environment in the
[crate README](../README.md). `./demand/check.sh vectors` stops after the Rust
harvest, `test` after the seeded mutations, `mutate` runs `kmutate` over the
three sources. Only a full run writes `evidence.json`.

The group ports `src/demand.rs`, `src/demand/bindings.rs`, `src/demand/edges.rs`,
`src/demand/phases.rs`, `tests/demand_phases.rs` and `tests/demand_phases/seeds.rs`
(2,527 Rust lines).

## What K owns

- `graph.lsrk`: the cell table. A graph is one `u64` table: a 16-word header
  (count, capacity, the seven counters) and a 44-word row per cell. Words 0 to
  25 are the journaled state: source sample, memo sample and its two traced
  reads, the five root counts, the head of the intrusive reader list, the two
  operand links (input, previous port, next port) and the live proof. The rest is
  bookkeeping that never needs restoring: the expression, the output flag and
  the per-turn stamps. K defines cells (with Rust's limits and faults), grows the
  table into a new one, links and unlinks operands, counts roots, retires cells
  and restores a row from a journal image. The first write to a row under a
  journal stamp copies its 26 state words to a log in the work area, which is
  what `TouchStamp` does in Rust.
- `evaluate.lsrk`: the expression rules (guarded `If`, `And`, `Or`, `Index`, the
  checked arithmetic and `Divide` through `core_vm_divide` from
  geometry/dispatch), `pull` as an explicit frame stack with Rust's depth budget
  of 64 (validate the memo trace, wait, decide, wait on the edge and take the
  second operand), the live walk, which proves a guarded path from a root inward,
  and scope marking. It also checks writes, merges sources, and settles: wake the
  roots, build the frontier, commit the sources, notify the candidates, and order
  the changes (Settlement, Layout, Mounted) and outputs. Reconciliation and
  commit are K too.
- `bindings.lsrk`: `DependencyOrder::resolvable` as a CSR Kahn order (ready
  bodies by index, then each body's dependents in declaration order), and the
  staging rule of `Candidate::stage`.

## What Rust or the host still owns

- The memory: the adapter sizes the graph, work and turn tables from
  `core_demand_graph_words` and `core_demand_work_words` and K fills them.
  Growth is K writing into a new table the adapter allocates.
- The journal object (`TxnJournal`, protocol group). The adapter forwards each
  K log entry to `journal.before_cell`. If the journal refuses, it restores the
  unforwarded tail in reverse so the K table matches what the journal holds.
- The session's index of text bindings by node (`text_bindings`), the arena
  liveness test, and formatting each mounted output's text into the scene.
- `bindings.rs`' generic payloads, reader sets and subscription maps. K decides
  the order and the staging, and Rust moves the values.
- The `Expr` and `DemandValue` enums, which the adapter turns into op codes and
  tag and word pairs.

## Public items and their K counterparts

| Rust | K |
|---|---|
| `DemandGraph::define`, `CoreSession::{source, derive}` | `core_demand_define`, `core_demand_grow` |
| `DemandGraph::{link, unlink}` (`edges.rs`) | `core_demand_wire` |
| `DemandTurn::live` | `core_demand_live` |
| `DemandTurn::pull`, `Turn::read_cell` | `core_demand_pull`, `core_demand_trace_of` |
| `Turn::{retain, release}`, scoped roots | `core_demand_root`, `core_demand_scope`, `core_demand_mount` |
| `Turn::write_cell`, `merge_source` | `core_demand_check_write`, `core_demand_merge_source` |
| `settle_demand` | `core_demand_settle` (wake, frontier, commit sources, notify) |
| `DemandTurn::reconcile`, `commit_demand` | `core_demand_reconcile`, `core_demand_commit` |
| `committed`, `body_count`, `root_count`, `direct_reads`, `demand_counters` | `core_demand_read` |
| journal restore of a cell | `core_demand_restore` |
| `DependencyOrder::resolvable` | `core_demand_order` |
| `Candidate::stage` | `core_demand_stage` |

## Evidence

`oracle/main.rs` links the unmodified crate and writes the public vectors: every
operator over a grid of values, `If` and `Index`, operands far apart and bodies
over bodies, all driven through a real session, plus 400 random dependency
orders. `oracle/probe.rs` is appended to a scratch copy of the unmodified
sources. It drives the public turn API with 160 seeded scripts that define,
read, write, retain and release cells, open view scopes, bind text, fail turns
and roll back. After each turn it dumps two hashes of every row word, the
counters and the committed changes, and it reports each mounted output before
the text is formatted. The K harness replays the same scripts through a session
mirror (sticky faults, overlay, scoped roots, journal rollback) on the three
arms. The edge tests cover the graph and evaluation boundaries, retirement and a
66-cell chain past the depth budget (native only).

The adapter in `oracle/adapter/` is scaffolding (demand 455 lines, edges 87,
phases 547, bindings 304, setup 23). The unmodified exact-core,
exact-sdui-host and exact-core-plan tests run against it. Three unit tests that
write private Rust fields are adapted to the K tables, with the same steps and
assertions: `observer_refuses_net_equal_stamp_inflation` (a committed change
revision), `end_scope_and_reconcile_reject_incomplete_records` (a candidate's
scoped count and verified revision) and
`cell_and_allocator_rejournal_after_a_nested_watermark` (a source written
through `core_demand_set_source`). The oracle is `main.rs`,
`probe.rs` and the `*tests.lsrk` replays. None of it is counted as ported.
