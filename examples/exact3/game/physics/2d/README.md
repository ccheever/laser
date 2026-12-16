# Planar rigid bodies

Experimental Exact3 port. See the [audit response](AUDIT-RESPONSE.md). [Coverage](coverage.csv) is the implementation
ledger. The interface below names the intended K owners, including pending
operations. Rust currently retains all operations except those called out
in coverage. Never replace the shipping crate based on these measurements.

## Interface

Functions in a grouped row take the prefix shown and retain their Rust
names. The nested types and public fields retain their field order. A
world owns saved rows and resources. The capability owns the index,
reusable solver storage and latest tool readings. A failed attempt must
leave world state unchanged and invalidate speculative index changes.
Only the commit phase may publish working data. Discard work after a trap.
Indices are u32, counters and byte charges u64.

| Rust API | K destination | Ownership |
|---|---|---|
| exact_game_physics_core::* | [physics-core surface](../core/README.md) including modules, constants, methods and variants | shared declarations and algorithms stay with physics-core |
| Physics2D, Capability methods name, checkpoint, checkpoint_cost, restore, save, load, as_any, as_any_mut, Tier methods NAME, initialised, reopen, owe | P2World, shared pc_ tier protocol | simulation owns one capability per registration, checkpoint holds owed rows |
| Physics2D::take_profile, seed_skip_solver_row (physics_profile) | p2_take_profile, p2_seed_skip_solver_row | solver owns counters and test switch |
| register, register_rolling | p2_register, p2_register_rolling | registration owns grid and columns, rolling schema opt-in |
| initialize, set | p2_initialize, p2_set | world owns resources and keyed component writes |
| StepReport {active_bodies, manifolds, points, uncertified_prescribed} | P2StepReport | returned by value on acceptance |
| ToolReport {report, work, indices, impacts_over_capacity, batch_setups}, tool_report | P2ToolReport, p2_tool_report | last accepted readings remain branch-local |
| step, begin_cold_rebuild, rebuilt_equals | p2_step, p2_begin_cold_rebuild, p2_rebuilt_equals | workspace owns attempt, cursor and incidence index, tool compares scratch rebuild |
| Shapes2D::seal, Named::NAME, SavedField::INLINE, Data::{encode,decode,shape,about}, Clone, Debug, PartialEq | P2Shapes, p2_validate, p2_shapes_* | world retains immutable shared polygon and chain tables after validation |
| Inertia, BodyDef, JointDef, MassProperties {mass, centre, inertia} | f32, P2BodyDef, P2JointDef, P2MassProperties | by value, caller owns definitions and parts |
| spawn_body, body_parts, replace_shape, set_motion, remove_body, spawn_joint | p2_ with physics-core tier_authoring | checked before changing world, iterator borrows world |
| apply_force, apply_torque, apply_impulse, set_damping, set_rolling_resistance | p2_ with tier_authoring | world owns accumulators and velocities |
| body_of, mass_properties_of, is_asleep | p2_ with tier_authoring | read-only world, temporary assembly |
| move_kinematic, step_with_pushes, KinematicMotion | p2_ with tier_kinematic, P2KinematicMotion | world owns prescribed target, caller receives pushes |
| query, ray_first, query_counted (debug) | p2_ with tier_query | caller owns hits, query borrows index |
| sources::{register,register_tiles,register_kind,Kind,step} | p2_sources_*, P2SourceKind | receipt store owns accepted source edits, caller owns budget until commit |
| sources::{rigid,tiles,Binding,Budget,Heights,SourceError,SourceMotion,TileEdits,TileWatch,Input,Refusal,HeightObstacles,Kept,LastBinding,Obstacles,Receipt,Records,TileObstacles,SourceKind,Names,Slots,check_binding,Attempt,Revision,at_end,union,windows,FaceQuery,Faces,MaterialPiece,MaterialShape,Scratch,Triangle} | physics-sources reexports, including methods and variants | producer lends material windows to the attempt, source capability owns saved records |
| physics_planar::run | p2_run | example owns fresh simulation and returns hash |

## Implemented boundaries

K exports 82 planar operations. [The ledger](coverage.csv) identifies
which part of each Rust file they cover. The scalar row is partial
at rung 2 after native macOS arm64 revalidation by the independent
reviewer at 31a620780c. K computes capture and the scalar row transitions. Rust owns the enclosing solver vectors and supplies
the target architecture flag. The whole engine remains partial.

| Runtime data | K work | Retained by Rust |
|---|---|---|
| Saved rigid columns | Admission in body/admit.lsrk, normalized poses, targets, integration | World lookup, membership and saved column storage |
| Shape tables | Validation, ordered compound mass, hierarchy path status, support, segment coverage, separating axes, clipped points, terrain names, cast refusal and the binary64 vertex cursor | Sharing, codecs, source receipts, hierarchy and vertex allocation |
| Candidate pairs | Layer filter, swept bounds, pair activation, anchor and impulse selection | Proxy grid, edit marks, walks and collection |
| Contacts and joints | Island compression and sleep, stable order, batch grouping, scalar and packed iterations, packed warm starts, gather and scatter | Storage across substeps, first relaxation after refresh, pack preparation, capture, bounce and writeback |
| CCD | Carrier rate and movement, brackets, clearance and advance decisions | Pose sampling, flights, event queue, fallback and redirection |
| Publication | Admission counts, contact transitions, scratch charges | Transaction, saved pairs, invalidation, retry and tool report |

The scheduler and the scalar solver use the same twelve-word P2RowKey.
P2Constraint adds the map locator, geometry, optional coefficients and
impulse history. Operations 0 through 5 refresh the axes, capture closing
speeds, warm start, solve, bounce and apply explicit impulses. K derives
the joint and second point flags. p2_targets returns the body indices
and whether a read is required. p2_window maps these two cells into row
order, applies the operation and returns the writes in body-array order.
A repeated body index has a single live cell. The Rust solver stores
the enclosing vectors and drives phase order.

[Shared rows](solver/fields.lsrk) define the scheduler key, input bodies,
pass rows, groups and sleep edges. The library imports those types from
one module. The vector runner inlines the same declarations because K
requires local numeric rows in its fixed arrays.

p2_arrange owns the sort and coloring storage. Its small path uses the
slice scheduler on stack arrays. Its larger path uses typed arenas.
The caller supplies output slices for roots, a permutation and groups. Row IDs, generation numbers, offsets and
lengths are u32. A group's first two words give its size and pack index.
The scalar sentinel is u32::MAX. Only the next size slots are live. A
nonzero scheduling status discards all output. The host allocates transport buffers
and still stores accepted engine state. The adapter is experimental.

p2_pass and p2_batch retain current velocities and impulses across
iterations. Packed groups read all live inputs before scattering.
Warm starts mask padded impulses as well. The checked shadow and
profiling builds still call K one group or iteration at a time to
preserve observation points. p2_sleep propagates quiet counts and
prescribed motion across islands and identifies the first invalid
velocity. The caller validates poses in body order.

## Reproduction

Use the pinned tools and environment in [PORTING](../../../PORTING.md).
Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
EXACT3_PIN, K_PIN, RUSTUP_TOOLCHAIN and RUST_TREE. Use a separate
CARGO_TARGET_DIR for each toolchain. The check also uses Python 3, Node,
clang, ar, wasm-ld and kmutate. Run from this directory. Set RUST_TREE
to the root containing game/. P2_SCRATCH defaults to the planar directory
under CARGO_TARGET_DIR. Use the same scratch directory for all stages
of a report.

| Command | Work |
|---|---|
| `./check.sh` | Rebuild and compare, validate or refresh mutation samples, run the Rust suites and adapters, then write evidence. The exit code measures parity with stock. Raw failures and rung 3 are recorded separately. |
| `./check.sh differential` | Verify both targets with Lean, build the ABI, regenerate and compare the committed Rust answers, run three test builds, wasm and seeded faults. Also compare the generated row matrix on native. Writes only to scratch. |
| `./check.sh build` | Verify both targets and build the generated library and bindings using the checked-in K without RUST_TREE |
| `./check.sh replay` | Three builds from committed vectors, independent of Rust sources |
| `./check.sh reference` and `./check.sh adapted` | Run the two halves separately using the same P2_SCRATCH. Run reference first for the comparison logs. Run `./check.sh bench` then combine with `./check.sh report`. |
| `./check.sh isolated` | Build the three intermediate adapters and the per-case trace |
| `./check.sh extra` | Exercise the ignored, sweep, release, profiling and drawn suites on the latest integrated build |
| `./check.sh audit` | Fast native comparison through the generated C ABI used by `./oracle/sample.sh` |
| `./check.sh latest` | Rebuild and run unmodified physics-2d and Wharf tests against the combined adapter |
| `./check.sh trace` | Build a separate Cargo test workspace from scratch. Check direct and nested planar calls. The two reference failures produce a nonzero result after writing calls.json. |
| `./check.sh bench` | Optimized paired topology run, with timing and the process high water mark in oracle/bench.txt |

The check identifies the published base snapshot for each vendored file.
The three math sources and the accompanying license match snapshot 007.
[Game source hashes](oracle/game-source.json) pin the 324 vendored game
files to publication 03cc742837. Sibling edits cannot invalidate a rerun.
For a relocated mutation copy, oracle/sample.sh passes P2_SNAPSHOTS from
the checkout. Each entry must fail at least one comparison if the harness
skips the ABI call and returns an empty result. The oracle compares NaN
outputs by class. Otherwise it compares every bit, including signed zeros.

The differential regenerates the Rust vectors locally. Linux x86-64
selects the second operand of a zero tie in the pinned Rust minimum.
macOS arm64 keeps either negative sign. The probe checks both operand
orders before comparing. [Six alternate answers](oracle/minimum.jsonl)
are keyed by input against [the x86-64 corpus](oracle/vectors.jsonl).
K takes the target convention as an argument. Both policies run on
every host, including wasm replay. The 2,844 native vectors are
supplemented with 15 opposite-policy cases. Only native Rust supplies
answers for the additional 64,718 generated rows.

The adapter modifies a scratch copy of the production modules. It
byte-compares all test files with the originals. The smaller contacts,
schedule-tests and body-tests runs obtain the exact artifacts from
Cargo's JSON output. The trace has its own target directory and does
not require a previous build.
Their case counts overlap the full run. The staged integration commands
isolate new bodies for comparison. Some tests only exercise host code.
A test gets replay credit here only with evidence that every case reached
K. Native scene tests alone are recorded at rung 1. The diagnostic log
[oracle/calls.jsonl](oracle/calls.jsonl) records suite, case, result and
the sorted K operations seen in that case, including successful nested
calls in generated code. It covers a subset of the Cargo run.
The report checks every export. [Direct calls](oracle/direct.json)
must reach the Rust binding even where other K functions also call
the operation. The packed boundary test specifically has to call
capture, lane and window through their bindings. Of the 82 operations observed across
249 cases, 69 had direct Rust calls and 13 ran only inside K. Scheduling
ran in 219 cases, the scalar pass in 171, the packed pass in 139, sleep
in 215 and the body window in 146. A nonempty list does not
imply that K owns the whole step.

The axis search runs directly through the separating_axis binding.
It now calls support and closest inside K. The accelerating-press
test must reach all three. Segment coverage also needs a direct
call in the held-trajectory test. The [installed module manifest](oracle/installed.json)
checks the generated Rust adapter sources before the latest integration
build and again when writing the report. A change to a replacement,
including a discarded result, requires inspecting the generated
module and refreshing its hash.

The [binding controls](oracle/controls.py) compile two variants per
binding in one test binary. Both call K. One returns the recorded
Rust answer instead of the result. The dependency test flips a bit
of the first returned field and must fail for each substitution.
The native comparison checks all fields. Separate heap probes grow
the scalar pass, packed pass, sleep and sorting arenas beyond inline
storage. The reported allocation counts cover the generated native
runtime during these calls only.

The oracle and test drivers have 3,729 source lines including check.sh.
The adapter has 763 lines, excluding the generated bindings. Neither is counted as a
port. The original Rust pin fails one default saved-world test and the
ignored clamp and drawn controls. See [the results](evidence.json) for
the observed assertions. Run `python3 repro/run.py` to inspect the shared
World, fixed-width columns, retained resources, terrain, named callbacks
and three compiler diagnostics. The fixed-column probe uses the unchanged
store types at the same game revision under repro/vendor/.

The default check compares names, outcomes and assertion output
against the stock build. Standalone runs of the individual adapter
suites still report test failures. The combined report keeps every
failure, the full wide-scene diff, and separate stock_parity and
rung 3 results. Timing classifications can differ on a shared host.

Run `./oracle/sample.sh` to validate cached samples and run missing
ones. Pass relative K file names to restrict it. Each record points
to a manifest of source, dependency, script and vector hashes plus
the compiler pin. The driver checks both the scratch results and
committed evidence. It uses at most two jobs and 40 faults per file.
The first stage runs the file's fixed-vector dependency closure.
Survivors are checked against the full native corpus.
