# Multi-column solver

This directory replaces the solver bodies of exact-layout-columns at
fa6a2bcc for the experiment. The [coverage table](coverage.csv) maps all
14 Rust files. The [gate](evidence.json) and [study notes](research.md)
separate direct K replay from calls through the native host.

## Run

Use the pinned compiler and Lean checker with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR set. For the oracle and integration
runs, point RUST_TREE at the Exact3 reference checkout. The lane environment
also supports the default tree under LANE_ROOT. Cargo uses its offline
locked dependency set.

```sh
./check.sh build
./check.sh
./check.sh bench
```

The build joins the checked-in sources, verifies the complete owner with
Lean and emits a native archive plus generated Rust bindings. It needs no
Rust source. The full command regenerates and checks the vectors, runs
three-arm replay, seeds independent faults and replaces the source of the
crate in a scratch copy. It writes evidence.json. The benchmark prints
seven release pairs and writes [bench.json](oracle/bench.json).
Build intermediates stay under CARGO_TARGET_DIR and LASER_CACHE_DIR.

The default block suite passes. Two extra hourly cases run on both
trees. The cancellation case passes. The mixed-tree case fails on both
at the same seed. The gate checks both complete assertion payloads
against [the recorded Rust failure](oracle/hourly-failure.xz) and
records the failed test separately in evidence.json. See the [failure
analysis](research.md#additional-block-checks).

## Public interface and state

| Rust surface | K counterpart | State and transfer |
|---|---|---|
| register_columns | lc_register_columns | The caller owns SolverRegistry and installs the selected factory in its columns slot. |
| columns_factory | lc_columns_factory, LcSolver.begin | K selects the intrinsic or layout pipeline. The service bridge preserves the measure tag. The job owns the frame until finish or cancellation. |
| fitted_button | lc_fitted_button | K selects fit admission for a definite inline offer without a fixed size, otherwise the ordinary factory. |
| SolverFrame::step for Columns | LcSolver.request, LcSolver.advance, lc_step | K owns credit checks, phase, row, segments, tracks, cuts, balancing probes, anchors, positioned work, child and record publication. Block, tree and graph services answer requests. |
| SolverFrame::step for Intrinsic | lc_intrinsic_step | K owns the charged child cursor, request and size calculation. The job transfers the child answer. |
| Drop for Columns | LcSolver.cancel, LcSolver.retire | K orders release of outstanding holds and an unpublished root. Finish transfers one root hold to the job. |

The modules below are private to the crate. Their visible items share the
same frame lifetime.

| Rust module items | K counterpart | Owner |
|---|---|---|
| Gap::new, sum and Tracks::new, offset | lc_gap_source, lc_gap, lc_gap_sum, lc_count, lc_tracks, lc_offset | Layout supplies immutable terms. K owns gap validation, summation, track geometry and offsets. |
| intrinsic::Intrinsic::new | lc_columns_factory | The adapter lends four cursor words. Only K advances them. |
| balance::MAX_PASSES, Balancer::new, start, step | LC_PASSES, lc_balance_begin, lc_balance_start, lc_balance_step | Row owns runs and each probe's current continuation |
| cut::MAX_DEPTH, Break, Resume, Column, CutPurpose, column_in, tallest_unbreakable, monolithic, union | LC_DEPTH, LcBreak, LcResume, LcColumn, purpose tag, lc_column_in, lc_tallest, lc_monolithic, lc_union | Cut owns temporary candidates, traversal stack and newly inserted pieces until release |
| Column::release | LcSolver.release | Each inserted fragment loses its temporary hold once |
| Resume::to_bytes, from_bytes, moved, moved_from, start, segment | lc_encode, lc_decode, lc_moved, lc_moved_from, LcResume.start, lc_segment | Row owns open indices, record owns serialized continuations |
| cut::edges::{edge_break, following_margin}, leading::{leaf, split} | lc_edge_break, lc_following_margin, lc_leaf, lc_split | Borrow the content tree |
| cut::scope::Pieces and Cutter methods, parallel_items, check_parallel_edges | lc_crossing, lc_check_nested, lc_check_sides, lc_divisible, lc_keep, lc_parallel_items, lc_parallel_edges | Cut owns scan flags and refusal |
| record::Retained::{new, prefix_column, converge, column, tail, prefix_done} | lc_retained, lc_prefix, lc_converge, lc_take_back and frame cursors | Frame borrows the old record and stages its replacement |
| positioned_flow::{can_place, aligned_leaf}, Columns::positioned_in_flow | lc_can_place, lc_aligned_leaf, lc_positioned_in_flow | Frame holds replacements and ordered placements |
| scope::{column_item, fragment_child, nested_positioned_height, column_baseline} | lc_column_item, lc_fragment_child, lc_nested_positioned_height, lc_column_baseline | Borrow tree and placed columns |

## Ownership boundary

The row in `LcSolver` is private to one outstanding job question. Its
arenas contain style and fragment snapshots, lines, runs, open boxes,
retained and new columns, placements, scroll contributions, positioned
entries and graph holds. The scan and piece walks use temporary K stacks.
K chooses cuts, determines which fragments to keep or clone, specifies
child order and geometry, issues requests, checks continuation lengths
and orders releases. The graph holds the final serialized bytes and line
storage. Copying an id never changes the reference count.

The adapter converts tree and graph borrows to indexed rows. It forwards
requests to the existing layout and block APIs for metrics, opaque length
values, shaping and line interning, child solvers, positioning, scroll
accumulation and graph publication. It packages the requested constraints,
preserves outstanding service objects and executes the K instructions.
It supplies the Rust trait objects, diagnostic strings and debug counters.
The machine-facing rows are private loans between those implementations.
They assume the service supplied valid lengths and live graph handles.

A granted layout step debits one credit. Intrinsic visits debit per child.
The K owner retires one hold per release step. On cancellation the host
drains the ids K enumerates, including an unpublished root. A runtime trap
invalidates unpublished work. The native graph bridge assumes allocation
and generated binding calls succeed, as discussed in the study notes.

## Sources and scaffolding

The 16 local production files contain 2,527 K lines. The shared records
are in types.lsrk. The join order is in oracle/check.py. The layout API
schema, its pinned unit library, API groups and block schema and bands
come from their respective producers. The continuation writer uses base
snapshot 003. Vendor files are unchanged. The join removes the resolved
BaseCursor import. The portable Wasm build includes tracks, admission and
intrinsic sizing. The arena owner requires the native target.

Scaffolding counts include comments and blank lines. Vectors, generated
bindings, build output, evidence and vendored code are excluded.

| Files | Lines |
|---|---:|
| oracle/adapter/*.rs | 1,199 |
| oracle/*.rs including observer and benchmark | 696 |
| oracle/*.py | 442 |
| oracle/*.lsrk | 547 |
| oracle/wasm.js | 10 |
| check.sh | 12 |
| Total scaffold | 2,906 |

## Vector format

The frame archive is an XZ stream. Each entry contains a zero-terminated
test name, a little-endian u64 byte length and the concatenated frames.
A frame begins with a u32 word count. Each event has a tag, a word count
and that many little-endian words. See oracle/watch.rs for the producers
and oracle/replay.lsrk for the assertions. The gap archive groups 24-byte
rows of whole units, fractional bits and the three expected results.
The text admission rows carry the cursor, child count, flags, credit,
expected transition, remaining credit and spent credit.

See [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md#what-k-can-own-today)
and the [layout contract](../api/PLAN.md).
