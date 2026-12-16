# exact-layout-grid in Laser K

The experimental solver covers all twelve [groups](GROUPS.tsv).
K selects the step and phase transitions, computes geometry, expands
named lines and repeat plans, places and sizes children, and handles
grid lanes, repairs, positioning and publication. The [frame](frame/README.md)
tracks pending questions, saved rows, the queue of forwarded children,
shared baselines and fragment handoffs. It requests typed storage from
the job and returns the new cursor after each successful operation.

The [lead assembly](oracle/seams.py) applies the [shared interfaces](EXPORTS.md)
to a scratch copy of the adapters. Placement lends its live K endpoint
table to sizing. The frame stores the K child selector across suspension
and uses the layout API's cursor. Four K arenas hold first and last
baseline distances. The [inventory](SEAMS.tsv) identifies the overlapping
consumers. It records adoption in this experiment only.

The disposable Rust overlay still
presents the registry and solver traits. It retains API objects across
yields, packs word slices and performs the issued child, allocation and
arena calls. It forwards table-dependent lengths, aspect-ratio bits,
typed layout values and tree facts. K owns the decisions about their
order, slot use, reuse and release. The Rust state carrier is substantial.
See the adapter counts below. These tests exercise that boundary and
the K implementations together. Shipping Rust stays in place.

The [arithmetic comparison](oracle/arithmetic.json) still fails in
tracks when overflow checks and debug assertions differ. Sizing now
matches Rust in all four modes, including state after a caught panic.
Its [ledger](sizing/coverage.csv) remains partial at rung 3 for other
differences. See the [group requests](LEAD-NOTES.md).

[Geometry](geometry/README.md) describes both constructors and the
bounded tree walk. [Support](support/README.md) covers guard lifetimes,
intrinsic walks and pooling. [Grid lanes](lanes/README.md) describes
checkpoint publication and [simple](simple/README.md) describes sparse
placement and the cold path.

The [incremental lanes interface](lane_updates/README.md) describes the cold,
append and checkpoint paths and the typed API loans they use.
The [patch interface](patch/README.md) covers dense and sparse repairs.
The [position interface](position/README.md) covers out-of-flow items.

The [root ledger](coverage.csv) covers named lines. Each other group
records its own paths in coverage.csv. The [inventory](oracle/groups.py)
checks their union against all 22 Rust files and the frozen assignments.
See the [ownership plan](PLAN.md), the
[launcher assignments](GROUPS.tsv) and [results](research.md).
The table below gives the public interface. The no-std prelude is
internal Rust glue. The [report](REPORT.md) summarizes the latest run.

## Reproduce

For `./check.sh build` set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`
and `CARGO_TARGET_DIR`. The last directory holds the build output.
For the comparison commands also set `RUST_TREE` to the absolute Rust
checkout path.
The lane environment supplies defaults. GRID_CHECK_JOBS defaults to
one. Use two to run independent group replays concurrently after the
ordered build. The combined check runs group scripts in scratch.
It embeds the fresh results in the root evidence and saves the
[geometry run](oracle/geometry-run.json) in the lead's oracle directory.
Each group owns its published files. Use a disposable copy for any
standalone group commands below. For an in-progress compiler
rollout whose K_PIN is stale, set GRID_COMPILER_COMMIT to the full
revision resolved by git rev-parse for the deployed compiler. Use the compiler and Exact3
revisions in [evidence.json](evidence.json). The Rust tree selects its
own toolchain. The build uses Python 3, the pinned Laser and Lean tools and the
native and Wasm toolchains. The full check also uses Node, nm, Rust
and an offline Cargo cache.

The [compile-only capture](oracle/build.json) lists both compiler
commands. They consume the same grid.lsrk and write libgrid.a and
grid.wasm under the printed scratch directory. Its build.json records
the source hash, owners and Lean counts. The join includes the seven
owner declarations. Host session bindings need rustc, so the full
check generates them when building the Rust overlay.

Run `python3 oracle/test_build.py` separately. It exercises failed
builds and the source inventory with simulated results. It also runs
`./check.sh build` with the pinned compiler, a missing Rust checkout
and temporary programs that record and reject calls to rustc, Cargo
or Node. The test checks the two compiler commands, both artifacts
and the absence of generated Rust files.

The [base check](oracle/base_snapshot.py) verifies all three files in
`vendor/base/007` against the published SHA-256 values. In a full checkout
it also compares the bytes with the newest numbered base snapshot. A
grid-only archive can use the recorded hashes without the rest of the
tree. The names unit uses the same UTF-8 and integer functions in both.

| Command | Work |
|---|---|
| `./check.sh build` | Compile all grid production K together for native and wasm32 with Lean. No tests or Rust compilation. |
| `./check.sh` | Build both targets, round-trip all 30 records and run the layout job tests and each landed group. Harvest, replay, test allocation and ownership failures, verify fixed fault evidence, run Wasm identifiers and exercise the original grid and block tests in a disposable overlay. Write evidence.json. |
| `./check.sh seams` | Build the joined archive, run the shared native and Wasm tests, compare each new interface with Rust, exercise skipped calls and wrong answers, then run the grid and block suites. Write seams.json under the printed scratch path. |
| `./check.sh job-loans` | Run the [six layout API modules](NEEDS.md) against grid's frozen types, with 14 supplied tests, the grid selector, the frame stack and eight negative controls. Write [the capture](oracle/job-loans.json). This also runs in the full combined check. |
| `./check.sh name-controls` | Discover the public functions in the named-lines adapter, check their replies and observable writes, then rebuild one at a time to return the Rust answer after calling the adapter. Record [each rejection](oracle/name-controls.json). |
| `./check.sh arithmetic` | Compare the published tracks and sizing adapters and an isolated tracks change against Rust with overflow checks and debug assertions set independently. Writes [the results](oracle/arithmetic.json) before exiting 1 on published differences. |
| `./check.sh audit` | Compare recorded evidence, source hashes, fixed assignments, toolchain revisions, coverage paths and sampled mutations with the checkout. Check the active pins against the root and separate comparison results. Print the recorded arithmetic differences separately. |
| `./check.sh handoffs` | Compare the live frames and the adapter's fragment drops with the Rust oracle. Run the enabled suites and compare two ignored block tests against the reference. |
| `./frame/check.sh bench` | Replace the frame and out-of-flow queue together for two 16-child solves. |
| `./simple/check.sh bench` | Compare fixed and flexible sparse paths. |
| `./geometry/check.sh walk-bench` | Time the default hint path and the walk with unproven hints, including each request for a child. |
| `./position/check.sh bench` | Measure 16 out-of-flow children with only position replaced. |
| `./patch/check.sh bench` | Compare sparse and dense edits against Rust with only the patch modules replaced. |
| `./lane_updates/check.sh bench` | Compare append and resize against Rust with only the incremental module replaced. |
| `./lanes/check.sh bench` | Compare waterfall picks with the original Rust helper. |
| `./support/check.sh bench` | Measure the simple column decision against the Rust fast path. |
| `./check.sh matrix` | Compare each charge, refusal and full published fragment tree for 512 ordinary grids at three budgets. Write [the counts](oracle/matrix.json). |
| `./check.sh profile` | Count generated binding entries in a separate build of each joined workload. Require the original Rust checksum and write [call counts](oracle/binding-calls.csv). |
| `./check.sh providers` | Replay tracks and sizing with private boundary checks and native owner transactions. Included in the combined check. |
| `python3 oracle/sizing_followup.py` | Use the [archived inputs](oracle/sizing-sample-42c0827ad8.json.gz) to reproduce two historical sizing faults that need an allocation limit or the owner's default mode. The audit reads [their hashes](oracle/sizing-followup.json). |
| `./check.sh stress` | Rerun native ownership, import and boundary checks plus 23,800 differential comparisons. Write oracle/stress.json. |
| `./check.sh bench` | Print pairs and write raw CSV and summary JSON for the section and the dependent block edit. |
| `./place/check.sh stress` | Compare 4,096 trees through the K adapter and Rust reference at every placement charge, then retire both. |
| `./place/check.sh bench` | Compare line resolution and a complete placement of 48 children, including publication and retirement. |
| `./check.sh joined-bench` | Measure the integrated 16-item solve against the shipping Rust source with all sixteen replacement modules. Compare 1,024 lane trees, then time resumed and full-budget lanes, append, resize, sparse repair, dense repair, positioning and fixed and flexible grids. The combined command writes all samples and mixed-lane counts under the root oracle directory. |

The root check exercises both arena and bounded Wasm storage for
tracks and sizing. Only the tracks harness still expects the older
compiler failure. The runner adapts its disposable copy. Placement now lends
the live owner to sizing in the standalone overlay too. The lead
checks both frame edits in the staged sizing runner before it runs
the unchanged fault controls. All K sources stay byte-identical. See [the lead notes](LEAD-NOTES.md)
and the group results under `group_evidence` in [evidence.json](evidence.json).

The lead [checks every JSON test entry](oracle/test_entries.py) in
both the root and the disposable group runners. Each requested path
must appear in order with a complete result. A missing, rejected or
timed-out entry stops the run, including for an expected mutation
failure. The sizing runner uses a text result for its isolated faults
and requires the named test to fail with zero of one passed.

For the two section timings, run `./tracks/check.sh bench` and
`./check.sh sizing-bench` with `RUST_TREE` and `LASER_COMMIT` set to
the reference directory and compiler revision. The sizing command
uses a private Cargo target because that benchmark disables LTO.
It prints the path containing bench.csv and bench.json.

Run `./geometry/check.sh` for both geometry differentials. The targeted
suite includes a private budget probe. The full suite records 27
operations through the original Rust implementations, replays the
vectors on four targets, then replaces both modules in a scratch tree.
Three read-only API accessors expose ratio bits, decimal fields and
calculation tables. K decides the traversal order and reconstructs
the bounded stack from the visit prefix on each new child. See
[combined geometry evidence](oracle/geometry-run.json). Add `bench` for alignment
and a solve with only this group changed.

Placement compares release queues at 2,924 stops across 18 schedules.
The original 225 sparse and 215 dense stops are included. The remaining
schedules cover both axes, masks, refusals and batches beyond 64 items.
The [Linux results](place/evidence.json) and
[macOS results](oracle/placement-macos/evidence.json) keep separate
host commands and test counts. The K session reports five batch sizes
once and transfers the unpublished values to the host arena. See the
[placement audit](place/oracle/stock/README.md) for the checked guards,
original stock fixtures and tests that skip individual calls.

The named table runs all 45 cases on Wasm with internal arenas.
The main check also requires all three test arms to reject a third byte
in a two-byte arena. The native ABI accepts slices up to i32::MAX
elements. Cross-thread sharing and inputs beyond the representable
sizes remain outside the evidence. The names adapter handles string
conversion, formatting and the generated session shell. Generated
bindings compile in a separate crate to preserve the unsafe-code ban.
The tests run from the Rust pin in a disposable copy. The handoff
check separately verifies outstanding holds and two ignored block
cases against the reference.

### Mutation checks

The combined check still runs every positive replay, ownership check
and stock suite. It checks [the fixed results](oracle/fixed-inputs.json)
against the exact K join, tests, vectors, replay scripts, toolchain and
outcomes. For a match, only the repeated fixed fault loops in the
disposable runners are skipped. The lead also compares the fresh replay
counts and vector hashes before publishing [evidence](evidence.json).
The `fixed_reused` field identifies each group and count. Run
`python3 oracle/test_sweeps.py` to test the invalidation rules in scratch.

The [fixed runner](oracle/fixed.py) maps each seed to the file it edits
and the cases it uses. It counts faults for the same file across groups.
For an eligible change, the
[native probe](oracle/seed_probe.py) first checks the original witness.
A wrong K answer ends that fault's run. A passing answer, unsupported
entry or timeout goes to the provider's original check. The
`fixed_fast` field lists groups measured with this procedure. The
[stage record](oracle/refusal-stages.tsv) identifies each refreshed
seed by its SHA-256 digest and names the test that detected it.

An invalidated result can also have unchanged targets. For example,
a compiler change invalidates every result without changing the cases.
The placement refresh reuses nine independent controls after checking
both prior runs. It records these in `fixed_controls_reused`. In sizing,
five faults depend on a changed module but their own files and vectors
are unchanged. The runner records each input digest, case, target and
corpus in `fixed_pending` and gives it no credit. Other changes that
would require sweeping untouched files stop before the fixed pass.
The coordinator can use `GRID_FREEZE_FIXED=1 ./check.sh` for the
one full fixed pass at the freeze. That setting retains the file and
worker limits. It does not launch kmutate.

After changing one names or shared module or its cases, run
`python3 oracle/sweep.py sample names/resolve.lsrk` with the changed path.
The [driver](oracle/sweep.py) asks kmutate for at most 40 faults and
two workers. It runs selected recorded cases first and calls the full
file check only on survivors. Owner probes use the generated C interface.
Each command runs in the copy supplied by kmutate. Keep the lane
environment or supply the tool paths, compiler pin and Rust tree above.
An unchanged file with unchanged cases needs no sample. A changed
dependency invalidates its result. For each survivor add a case or
record the equivalent edit in [the ledger](mutation-survivors.tsv).

The [lead index](oracle/sweep-inputs.json) starts with change detection
hashes only. New samples include the exact command, compiler, joined
inputs and report. Both the combined check and audit verify the index.
The [original](oracle/mutation-sample.tsv) and [shared](oracle/shared-sample.tsv)
samples remain historical measurements.

Scaffolding line counts exclude vectors, generated bindings and evidence.
The shell launchers add 171 lines. The sizing allocation test adds
seven lines of C and the owner probes add 30. No scaffolding counts as ported code.

| Directory | Rust harness | Python | K harness | JS | Rust adapters |
|---|---|---|---|---|---|
| oracle | 1353 | 4189 | 271 | 41 | 335 |
| geometry/oracle | 1911 | 582 | 783 | 71 | 1295 |
| tracks/oracle | 1330 | 679 | 543 | 15 | 455 |
| place/oracle | 2274 | 891 | 409 | 59 | 470 |
| sizing/oracle | 2462 | 830 | 1164 | 19 | 385 |
| lanes/oracle | 323 | 230 | 143 | 15 | 846 |
| support/oracle | 603 | 201 | 198 | 16 | 319 |
| lane_updates/oracle | 198 | 224 | 185 | 23 | 820 |
| patch/oracle | 574 | 257 | 462 | 30 | 916 |
| position/oracle | 460 | 196 | 113 | 15 | 201 |
| simple/oracle | 203 | 254 | 279 | 30 | 869 |
| frame/oracle | 160 | 296 | 414 | 15 | 1861 |

## Public interface

| Rust export or trait item | K counterpart | State and publication |
|---|---|---|
| register_grid | gd_register_grid | API registry installs ordinary child walk |
| register_measured_grid | gd_register_measured_grid | API registry selects measured child walk |
| GridFrame, GridFrame::new | gd_frame_new, gd_frame_transition | Job creates and holds one resumable frame per question |
| GridFrame::drop | gd_frame_drop | Retire measured and laid-out holds and placement maps through the arena |
| SolverFrame::step | gd_frame_charge, gd_frame_step | K chooses the charged action and next phase. The adapter returns the typed FrameStep |
| SolverFrame::prepare_for_pool | gd_prepare_grid_frame_for_pool | Support refuses outstanding holds and authorizes reset of a clean frame |
| SolverFrame::recycle | gd_recycle_grid_frame | Support reinitializes one empty frame for a new question |
| SolverFrame::allows_cold_inline_dispatch | gd_frame_allows_cold_inline_dispatch | Constant capability |
| SolverFrame::try_answer_cold_inline | gd_try_answer_cold_grid | Cold path transfers the answer or rolls back observations |
| SolverFrame::finished_children | gd_frame_finished_children | Job keeps children when lanes permits bookmarking |
| MAX_GRID_TRACKS | GD_MAX_GRID_TRACKS | Place owns the 4096 track limit |
| auto_repeat_count | gd_auto_repeat_count | Local GdRepeatPlan uses resolved box and breadths |
| valid_name as is_grid_line_name | gd_valid_name | Borrows one byte string for the call |
| GridLineNames, Default | GdNames | Empty owner has no lines and zero explicit tracks |
| GridLineNames::clone, Debug | GdNames export and import | Clone takes an independent table. Debug formats the exported data at the host boundary |
| with_explicit_tracks, set_explicit_tracks | GdNames.set_tracks | Saturate the count in the receiving owner |
| split_template, split_repeated_template | GdNames.split | New owner builds the table and copies sizes to the caller on success |
| from_areas | GdNames.areas | Independent row and column owners validate rectangles and derive edges |
| area_tracks | gd_area_tracks | Return row and first-row column counts by value |
| merge | GdNames.merge | Draft receives both exports and replaces the target only on success |
| resolve_nth | gd_resolve_nth | Read sorted occurrences, implicit fallback is opt-in |
| resolve_span_from | gd_resolve_span_from | Borrow the named sequence for a directional search |
| resolve_edge | gd_resolve_edge | Prefer the area's suffixed name |
| resolve_pair | gd_resolve_pair | Parse two borrowed raw edges and return a GdPair |
| resolve | gd_resolve | Refuse ambiguous names and return the first explicit occurrence |

Names methods in the last five rows read the owner without acquiring holds.
A caller drops the generated owner handle to free its arenas. GridLine values
transfer by copy. The solver never holds a reference to a name table.
Shipping Rust still owns the solver, layout API and job lifetime.
