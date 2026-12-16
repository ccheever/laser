# Multi-column solver

This directory replaces the solver bodies of exact-layout-columns at
fa6a2bcc for the experiment. The [coverage table](coverage.csv) maps all
14 Rust files. The [gate](evidence.json) and [study notes](research.md)
separate direct K replay from calls through the native host.
The [audit response](AUDIT-RESPONSE.md) maps each finding to its regression.

See [EXPORTS.md](EXPORTS.md) for the K factory, fit and frame providers.

## Run

Run from this directory. Set LASER to the pinned binary,
LASER_LEAN_CHECK to the Lean checker, and CARGO_TARGET_DIR and
LASER_CACHE_DIR to writable scratch directories outside the source tree.
Use absolute paths for these environment variables. The evidence command
uses K_PIN or LASER_PIN. When both are absent it reads HEAD from
LASER_SOURCE or the resolved compiler binary's directory.

For the full check and benchmark, set RUST_TREE to the Exact3 checkout
and RUSTUP_TOOLCHAIN to 1.100.1. Supply EXACT3_PIN for a source copy
without Git metadata. Use the locked offline Cargo dependencies including libm 0.2.16, Python
3.9 or newer, Clang and Node. The script disables release LTO so
standalone Rust drivers can link Cargo libraries on macOS too. It
streams the decompressed vector data through SHA-256 using Python 3.9 APIs.
CC can select a compatible C compiler.

```sh
env -u RUST_TREE ./check.sh build
./check.sh
./check.sh bench
```

The build joins checked-in sources, verifies the complete owner with
Lean and emits a native archive plus generated Rust bindings. It needs no
Rust source. The full command regenerates and checks the vectors, runs
three-arm replay, seeds independent faults and replaces the source of the
crate in a scratch copy. It also checks native function entries as
described below. The benchmark prints seven release pairs. Generated
evidence.json and bench.json go under CARGO_TARGET_DIR/columns-check.
The tracked reports are snapshots.

For a separate mutation sweep put kmutate on PATH and run
`python3 -B oracle/sweep.py`. It expands the committed bytes once in
scratch and seeds each implementation file in turn. Use
`python3 -B oracle/sweep.py --jobs 2 tracks.lsrk` for one file.
Reports go under CARGO_TARGET_DIR/columns-sweep. The command in each copy
builds a joined native K owner from that copy and checks admission,
gap, frame and refusal results. Owner faults also run the Rust bridge
tests. The three shared modules use the sibling consumer tests in
oracle/providers.py. The [survivor table](mutation-survivors.tsv) explains equivalent
changes. A sweep samples up to 40 faults per file with seed 1.
The [file totals](mutation-results.tsv) count each implementation file once.
The [replay log](oracle/retrials.tsv) identifies each initial survivor by
its zero-based index in the seeded sample and records the result of
repeating that exact edit. Two additional equivalent changes from the independent
reviews are listed separately in the survivor table.

The binary64 floor check builds the locked oracle/Cargo.toml in scratch
and compares the native K export with libm across both signs and every
binary64 exponent. NaNs agree by class. Every other result must agree
bit for bit, including both signed zeros. The evidence also reports
differences from the host Rust floor operation.

The [continuation generator](oracle/codec.rs) uses xorshift32 with seed
0x7ea152ed to compare K with the private Rust Resume codec. It checks
decoded fields, canonical encodings, short headers and every nonzero
trailing length modulo 12. It cycles through all byte values for both
flags and includes records with 4,096 open boxes. The two implementations
run on the same bytes and report the first disagreement.

The native entry check adds counters to a separate copy of the emitted C
in scratch. Each native solver function must run at least once across the native
replays, private tests and host exercises. The integration suites use
the ordinary uninstrumented archive. Entry coverage does not measure
branch coverage.

The [bypass check](oracle/bypass.py) compiles callers against stock Rust,
the linked bridge and independent copies with one entry disconnected.
Both baselines must pass. Each bypass must compile and fail a caller
that passed on both baselines. The gate records the failing names.

The default block suite passes. Two extra hourly cases run on both
trees. The cancellation case passes. The mixed-tree case fails on both
at the same seed. The gate checks both complete assertion payloads
against [the recorded Rust failure](oracle/hourly-failure.xz) and
records the failed test separately in evidence.json. See the [failure
analysis](research.md#additional-block-checks).

## Public interface and state

| Rust surface | K counterpart | State and transfer |
|---|---|---|
| register_columns | lc_register_columns, lc_columns_register | The caller owns SolverRegistry and installs the selected factory in its columns slot. |
| columns_factory | lc_columns_factory, lc_columns_open, LcSolver.begin | K selects the intrinsic or layout pipeline. The service bridge preserves the measure tag. The job owns the frame until finish or cancellation. |
| fitted_button | lc_fitted_button, lc_fit, lc_columns_request | K selects fit admission for a definite inline offer without a fixed size, otherwise the ordinary factory. |
| SolverFrame::step for Columns | LcSolver.request, LcSolver.advance, lc_step, lc_frame_enter, lc_frame_resume, lc_frame_finish | K owns credit checks, phase, row, segments, tracks, cuts, balancing probes, anchors, positioned work, child and record publication. Block, tree and graph services answer requests. |
| SolverFrame::step for Intrinsic | lc_intrinsic_step, lc_columns_intrinsic | K owns the charged child cursor, request and size calculation. The job transfers the child answer. |
| Drop for Columns | LcSolver.cancel, LcSolver.retire, lc_frame_release | K orders release of outstanding holds and an unpublished root. Finish transfers one root hold to the job. |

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
Counts and combined offsets are checked before entering signed row
words. Raw identifiers preserve their 32-bit patterns. Oversized storage
returns UnsupportedSpace. The graph must still lend live handles. K
classifies invalid replies and ordinal overflow before the adapter
recreates a Rust panic.

A granted layout step debits one credit. Intrinsic visits debit per child.
The K owner retires one hold per release step. On cancellation the host
drains the ids K enumerates, including an unpublished root. A runtime trap
invalidates unpublished work. The native graph bridge assumes allocation
and generated binding calls succeed, as discussed in the study notes.

## Sources and scaffolding

The 19 local production files contain 2,733 K lines. The shared records
are in types.lsrk. The join order is in shared/stage.py. The layout API
schema, its pinned unit library, API groups and block schema, geometry and bands
come from their respective producers. The continuation writer uses base
snapshot 007. Before joining, the check runs the base producer's
refresh.py in read-only mode. Every vendored base file must match
the latest snapshot, including the complete libm group and license.
The join removes the resolved
BaseCursor import. It selects the complete LbMetrics record and the
block functions needed to compute used sizes. The base libm integral
module supplies floor. The Wasm build runs admission, count, gap and
pushed-crossing tests, including allocations in local arenas. The
persistent session owner still requires the native target.

Scaffolding counts include comments and blank lines. Vectors, generated
bindings, build output, evidence and vendored code are excluded.

| Files | Lines |
|---|---:|
| oracle/adapter/*.rs | 1,296 |
| oracle/*.rs including observer and benchmark | 1,209 |
| oracle/*.py | 789 |
| shared/stage.py | 59 |
| oracle/*.lsrk | 2,647 |
| oracle/*.c | 59 |
| oracle/wasm.js | 11 |
| check.sh | 11 |
| Total scaffold | 6,081 |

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
