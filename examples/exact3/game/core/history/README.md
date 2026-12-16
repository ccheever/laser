# exact-game-core history

The complete example runs its closed Scene in K. The three source
modules have partial ports. The public mapping lists both implemented
operations and intended integration points. See [coverage.csv](coverage.csv)
for the scope of each claim.

## What runs today

| Path | K implementation | Remaining integration |
|---|---|---|
| physics | Complete clock and canonical hash for unit arguments and empty registration. | None for this example. |
| checkpoints | Generation and reference table, capture, open, typed Anchor page and capability snapshots, detached argument queues, staged resource slots, sealed Blob and queued edit with Seen copy on write, trace window, fork, restore, provenance, admission and ordered teardown. | Bind each payload provider to the retained roots and run its actual capability, install and drop operations. |
| sim | Construction over an admitted state, loan and poison transitions, registration and callbacks for four closed games, decoded argument admission, pause folding, advance phases, edit and rebuild boundaries, Probe log, Blob initialization, LoadHook selection, confirmation, delivery, digest, pending cues and discard. | General game registration, typed callbacks, codec, initialization, propagation, frame publication, counters and debug faults. |
| types | Portable fields, finding and audit layouts, Identity bytes, generated Identity shape, direct migration registration, tool and asset export, unique stamps, Content selection and DecodeError fragments. | Rust owns the live reference graphs, generated traits, game-specific shapes and provider error details. |
| tests | Bell, Ordinary, Twins, Double, Signed, Uneven, Keeper, Brittle, Tally and Dialed observations plus frontier and delivery cases. | Full replay of every game, saved value, rendering effect and seeded provider fault. |

The native adapter substitutes the complete example and 28 entries
in the three source modules. K selects the next request during open,
restore, setup, tick, edit and rebuild. It decides confirmation, pause
backlog, tick publication, frame selection, delivery policy, poison
precedence, restore admission, view equivalence, input filtering and
budget charges. It also issues and compares lifetime stamps and formats
refusals including all seven argument errors. The host lends the serial
cell. The content provider supplies the code and, when available, the
private development text through Fragment's verbatim Display method.
K constructs the canonical fragment and chooses the output. The
scratch buffer includes five bytes for its receipt. DecodeError uses
GdsFragment for u32 offsets and lengths and preserves wider inputs
via the original Game Data wire formatter.

The native Identity binding uses K for the pair of little-endian words
and its generated shape. The Reader consumes each eight-byte field in
order to preserve the error position on truncation. IdentityFields
provides the Rust saved-field path, skip and About. The native
look_bake binding lends its static listing and callback outcome. K
selects a provider or forwards the original refusal. An unchecked
custom listing outside the supported directory keeps its Rust reader.

The borrowed queue, initial content, retained resource and factory
paths run against closed fixtures. The poison replay checks Brittle's
camera bits and Touchy's retained values through an interrupted
comparison. See NOTES.md for the remaining provider requirements.

The live delivery adapter encodes the two streams under an exclusive
World loan. K borrows the detached image, selects the confirmed
prefixes and returns the new cursor and stable order. The adapter
drains both prefixes and moves each original typed value to the
returned position. It resets the private cue index when cues leave.
Discard without delivery still uses the provider's in-place operation.

The general game still runs Rust callbacks with real world, input and
display providers. The K root table, private simulation owner,
outbox writer and registered Identity continuations run in the differential suite. The detached load
path constructs a World, acquires all roots, waits for rebuild and
boundary completion, and publishes only on commit. The provider still
decodes the typed save and performs the game's rebuild. The table below
documents the K owner contract. The Game hooks, registered_name,
describe, input_work and the functions from counters onward remain
integration targets. Schema supplies gc_schema_name and
gc_schema_description. It needs the closed game's names, accepted
layouts and immutable argument and event shape handles.

For unit, bool, u32, u64, f32 and f64 the native adapter selects a
codec by the registered argument type. It passes the input span or
scalar bits to K and converts the returned word or DecodeError. The
adapter writes the bytes K returned into the host Writer. An aggregate
or custom codec still runs the original Rust implementation.

The closed game driver in dispatch.lsrk keeps one registration, list
arena, GcGameCalls and world arena per simulation. It binds the list
before setup and checks both the game and tick on later operations.
Field publishes its dense Seen rows against the same world. Separate
views retain separate resize overlays. A failed tick leaves the guard
armed. Presentation errors leave the simulation usable. The rebuild
driver borrows the typed transform pass and runs pose, matrix and
membership into disjoint destinations before setting the posed revision.
The caller owns the final boundary on load.

The native refresh_pause adapter converts chunks of up to 256 tick and
flag pairs on the stack. K carries the paused and folded results across
all chunks. The chunk size imposes no queue limit. The open game still
owns Rc values in Rust. In the closed K game, History keeps setup,
current and sorted pending values in the shared argument arena. Input
and argument ranks must agree before the update becomes visible.
Event tokens combine the slot and the generation of an immutable
Events batch. The shared pending directory returns the decoded rank.
A refused insertion preserves both live prefixes and any held move.

The edge replay checks duplicate ticks in a real Signed save and
independent Keeper writes across a checkpoint, open and repeated restore.
The Brittle replay holds the previous frame during failed publication.
It compares Touchy through the shared rule and clears new boxes on failure.
Dialed retirement reads the actual current and queued levels. These
specializations do not supply a general codec or unwind a host stack.

## State ownership

| State | Publication and lifetime |
|---|---|
| Session | K issues unique history and presentation stamps from one exclusive session clock. Handles belong to that session. |
| Sim | K controls the next tick, first unconfirmed tick, hold, pause, edit serial, presentation lineage, poison and remaining fork ticks. A failed tick spends its credit. |
| Checkpoint | History retains a complete set of generation-checked roots. Open gives a new history. Restore replaces state before releasing old pages, resources, arguments, queued arguments and content. Quarantine stops further drops. |
| Providers | World owns pages, scratch, capabilities and resources. Tree owns hierarchy, queue owns pending inputs and trace, delivery owns bytes, frames and views own their committed displays. Only the owning provider can dereference a payload. |
| Game | Statically specialized K supplies setup, tick and read-only presentation code. Schema owns description tables. Hosts lend storage and observe committed results. |
| Diagnostics | History owns reason and tick payloads. The provider owns referenced strings and detail rows. The caller owns transferred messages and cues. |

## Public mapping

| Rust | K target | Group | Reference |
|---|---|---|---|
| struct `Checkpoint` | `GcCheckpoint` | history | src/checkpoints.rs#32 |
| function `Checkpoint::release_inputs` | `gc_checkpoint_release_inputs` | history | src/checkpoints.rs#46 |
| function `Checkpoint::input_log_usage` | `gc_checkpoint_input_log_usage` | history | src/checkpoints.rs#51 |
| function `Checkpoint::tick` | `gc_checkpoint_tick` | history | src/checkpoints.rs#55 |
| function `Checkpoint::open` | `gc_checkpoint_open`, `gc_history_restore_content` | history | src/checkpoints.rs#61 |
| function `Sim::checkpoint` | `gc_sim_checkpoint` | history | src/checkpoints.rs#217 |
| function `Sim::restore` | `gc_sim_restore`, `gc_history_restore_content` | history | src/checkpoints.rs#234 |
| function `Sim::fork` | `gc_sim_fork` | history | src/checkpoints.rs#272 |
| trait `Game` | `GcGame (specialize)` | history | src/sim.rs#29 |
| assoc type `Game::Args` | `gc_game_Args` | history | src/sim.rs#31 |
| function `Game::registration` | `gc_game_registration` | history | src/sim.rs#33 |
| function `Game::finalize_description` | `gc_game_finalize_description` | history | src/sim.rs#36 |
| function `Game::look_bake` | `gc_game_look_bake` | history | src/sim.rs#38 |
| function `Game::setup` | `gc_game_setup` | history | src/sim.rs#42 |
| function `Game::tick` | `gc_game_tick` | history | src/sim.rs#44 |
| function `Game::present` | `gc_game_present` | history | src/sim.rs#47 |
| function `Game::view` | `gc_game_view` | history | src/sim.rs#49 |
| struct `Sim` | `GcSim` | history | src/sim.rs#140 |
| function `Sim::registered_name` | `gc_sim_registered_name` | history | src/sim.rs#208 |
| function `Sim::describe` | `gc_sim_describe` | history | src/sim.rs#213 |
| function `Sim::new` | `gc_sim_new`, `gc_history_make` | history | src/sim.rs#257 |
| function `Sim::new_with` | `gc_sim_new_with` | history | src/sim.rs#263 |
| function `Sim::input_work` | `gc_sim_input_work` | history | src/sim.rs#394 |
| function `Sim::step` | `gc_sim_step` | history | src/sim.rs#473 |
| function `Sim::advance` | `gc_sim_advance` | history | src/sim.rs#535 |
| function `Sim::advance_with` | `gc_sim_advance_with` | history | src/sim.rs#546 |
| function `Sim::advance_views` | `gc_sim_advance_views` | history | src/sim.rs#557 |
| function `Sim::tick` | `gc_sim_tick` | history | src/sim.rs#634 |
| function `Sim::lifetime` | `gc_sim_lifetime` | history | src/sim.rs#639 |
| function `Sim::world` | `gc_sim_world` | history | src/sim.rs#647 |
| function `Sim::edit` | `gc_sim_edit` | history | src/sim.rs#654 |
| function `Sim::rebuild_derived` | `gc_sim_rebuild_derived` | history | src/sim.rs#668 |
| function `Sim::confirmed_through` | `gc_sim_confirmed_through` | history | src/sim.rs#689 |
| function `Sim::hold_confirmation` | `gc_sim_hold_confirmation` | history | src/sim.rs#696 |
| function `Sim::confirm` | `gc_sim_confirm` | history | src/sim.rs#701 |
| function `Sim::deliver` | `gc_sim_deliver`, `gc_history_mail_plan` | history | src/sim.rs#715 |
| function `Sim::discard_confirmed` | `gc_sim_discard_confirmed` | history | src/sim.rs#767 |
| function `Sim::emitted_digest` | `gc_sim_emitted_digest` | history | src/sim.rs#775 |
| function `Sim::pending_cues` | `gc_sim_pending_cues` | history | src/sim.rs#782 |
| function `Sim::counters` | `gc_sim_counters` | history | src/sim.rs#788 |
| function `Sim::pages_copied` | `gc_sim_pages_copied` | history | src/sim.rs#793 |
| function `Sim::reset_counters` | `gc_sim_reset_counters` | history | src/sim.rs#797 |
| function `Sim::column_stats` | `gc_sim_column_stats` | history | src/sim.rs#805 |
| function `Sim::present_work` | `gc_sim_present_work` | history | src/sim.rs#811 |
| function `Sim::inject_present` | `gc_sim_inject_present` | history | src/sim.rs#818 |
| function `Sim::hier_work` | `gc_sim_hier_work` | history | src/sim.rs#825 |
| function `Sim::inject` | `gc_sim_inject` | history | src/sim.rs#832 |
| function `Sim::inject_hier` | `gc_sim_inject_hier` | history | src/sim.rs#839 |
| function `Sim::inject_unsound` | `gc_sim_inject_unsound` | history | src/sim.rs#852 |
| struct `CopyAudit` (columns, findings) · impl Clone, Debug, PartialEq, StructuralPartialEq | `GcCopyAudit` | history | src/sim/types.rs#9 |
| enum `CopyFinding` &nbsp; HighCopyAmplification (component, bytes_copied, projected_64_row_bytes, amplification), SparseColumn (component, live_rows, allocated_pages, occupancy, row_bytes) · impl Clone, Debug, PartialEq, StructuralPartialEq | `GcCopyFinding` | history | src/sim/types.rs#16 |
| struct `Identity` (logic, content) · impl Clone, Copy, Data, Debug, Default, Eq, Named, PartialEq, SavedField, StructuralPartialEq, TrivialClone | `GcIdentity` | history | src/sim/types.rs#41 |
| struct `Description` (arguments, columns, resources, content, input_shapes, chance, tick_rate) · impl Clone, Debug, PartialEq, StructuralPartialEq | `GcDescription` | history | src/sim/types.rs#48 |
| struct `Lifetime` · impl Clone, Debug, PartialEq | `GcLifetime` | history | src/sim/types.rs#62 |
| struct `ForkBudget` (ticks, bytes) · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcForkBudget` | history | src/sim/types.rs#84 |
| struct `ForkRefused` (capability, bytes, budget) · impl Clone, Debug, Display, Eq, PartialEq, StructuralPartialEq | `GcForkRefused` | history | src/sim/types.rs#94 |
| enum `Refused` &nbsp; Content (0), PressLimit (player, action), InputBeforeNow (at, now), RestoreConfirmed (checkpoint, confirmed), RestoreOtherHistory, RestoreOtherRecording, ConfirmAhead (through, now), DeliveryOtherHistory, Arguments (0) · impl Clone, Debug, Display, Eq, Error, PartialEq, StructuralPartialEq | `GcRefused` | history | src/sim/types.rs#114 |
| `physics_baseline::run` | `gc_physics_baseline` | history | examples/physics_baseline.rs |

## Reproduction

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE as in PORTING.md. Provide the compiler
commit via K_PIN and the Exact3 commit via EXACT3_PIN or the coordinator
pin files under KPORT. Use the pinned Rust toolchain, Node, Python 3.9 or newer,
Bash and the Bun version from the reference packageManager. The
adapter uses the installed versioned Bun directory if present. When a
Cargo suite fails a test it runs the same package on the untouched tree
with its own target directory. Only matching failure names and totals
are recorded as stock failures. Compile errors and process crashes fail
the check. On macOS an explicit SDKROOT wins. Otherwise a native link
probe tries the selected SDK followed by installed sibling SDKs.
For a fresh checkout the driver can use EXACT3_BASE as the reference,
a temporary Cargo output directory and a cache beneath it. Explicit
RUST_TREE, CARGO_TARGET_DIR and LASER_CACHE_DIR take precedence.

The Signed observations check the canonical argument's emitted sign
and digest. NaN inputs use the data codec's NaN class, with no
comparison of platform NaN payloads. Signed zeros stay distinct.
Other results, including refusal text, must match exactly.

- `./check.sh` verifies and builds release code with Lean for native64
  and wasm32. It reharvests against the unmodified release crate,
  compares committed vectors byte for byte, runs laser test, calls
  the production Wasm ABI and the Wasm replay, compares a million
  generated inputs per entry including delivery, refuses the fixed
  mutations and runs both Cargo suites. A separate scenario compares
  the native adapter with the original Rust fixture. The call names
  and counts in each source must match oracle/adapter/entries.py before
  a probe can run. Deleting the Sim::confirm substitution is a failure.
  The scratch ABI
  records each completed call. Skipping any binding must change the
  observed output or fail the scenario. The two Cargo suites use the
  production ABI without instrumentation. A separate executable check
  rejects a compiled bypass of the example. Only success writes the group
  evidence. The default check also runs all cases through the real
  sibling imports specified in oracle/imports.lsrk. The build stages the
  shared modules in scratch. Diagnostics needs the same private name
  prefixes as the aggregate join to keep its private GDReader distinct
  from the codec record. The two generated Game Data siblings share
  one reader and writer. The graph exposes only the
  functions imported by the consumers. The projections share the same
  Tick and Span across Mail and Roots, and the same resolver for Load
  and Make. The Data derive and save readers keep private prefixes. Each selected file must exit
  successfully with a complete version 2 JSON report. The first output line locates logs under CARGO_TARGET_DIR.
  With the Rust wasm32-unknown-unknown target installed, the check also
  compares the release Content arm with an original Rust Fragment via
  the K Wasm export. Evidence reports whether this target was present.
- `./check.sh build` needs no Rust tree. `./check.sh replay` uses
  frozen cases. `./check.sh record` refreshes the vectors deliberately.
  `./check.sh differential` stops before the adapter and writes a
  separate receipt in its build directory. Use `./check.sh edges` for
  the supplemental Cache, Signed, Uneven, Keeper, Twins, Double, Bell and Ordinary fixtures, or `./check.sh record-edges`
  to refresh only those vectors. The default check verifies both sets.
- `bash oracle/sweep.sh` runs kmutate on every local implementation.
  It builds the checked Pilot interpreter from this Laser checkout and
  runs both frozen vector sets and the private tests in each copy.
  It rejects timeouts and compares passing edits with the explanations
  in mutation-survivors.tsv. Use the compiler checkout matching the pin.
  Repeat the latest sweep with
  `bash oracle/sweep.sh session.lsrk publication.lsrk directory.lsrk metadata.lsrk`.
  Repeat the previous sweep with
  `bash oracle/sweep.sh incoming.lsrk mailbox.lsrk initial.lsrk retained.lsrk`.
  Repeat the preceding provider sweep with
  `bash oracle/sweep.sh sections.lsrk hooks.lsrk interruptions.lsrk versions.lsrk fragments.lsrk types.lsrk`.
  To repeat the earlier audit sweep run
  `bash oracle/sweep.sh types.lsrk control.lsrk sim.lsrk`. The output
  directory includes a receipt for the exact Pilot join and inputs.
- `MUTATION_COUNT=5 bash oracle/mutate.sh checkpoints.lsrk sim.lsrk delivery.lsrk types.lsrk control.lsrk loaded.lsrk physics.lsrk arguments.lsrk retries.lsrk resources.lsrk dispatch.lsrk sections.lsrk hooks.lsrk interruptions.lsrk versions.lsrk fragments.lsrk incoming.lsrk mailbox.lsrk initial.lsrk retained.lsrk session.lsrk publication.lsrk directory.lsrk metadata.lsrk`
  samples each implementation with kmutate seed 1. Inspect the TSV
  files in CARGO_TARGET_DIR. The regular check also runs targeted
  regressions including faults found through this sampling.
- Run the full mutation pass on the complete example with
  `HISTORY_CORE="$(cd .. && pwd -P)" kmutate physics.lsrk --root . --max 1000 --seed 1 --out "$CARGO_TARGET_DIR/physics.tsv" --run 'python3 oracle/physics_mutation.py'`.
- `./check.sh bench` prints raw paired samples for 128 fresh Scenes.

The unchanged upstream wire file is vendor/game/data/current/wire.lsrk.
The shared Core generator and Saves import vendor/game/data/wire.lsrk
by path. That file is a generated compatibility layer. Run
`python3 oracle/wire.py` to refresh both. The check compares the copy
with Game Data when present and verifies the entire generated projection
even in an isolated Core archive. The local manifest order is the bridge,
physics, control, types, checkpoints, sim, delivery, loaded, arguments, retries, resources,
dispatch, sections, hooks, interruptions, versions, fragments, incoming, mailbox, initial and retained.
The root join supplies the shared prelude and providers
once. Standalone replay selects whole declarations from the base,
World, Delivery, Events, Queue, Schema and shared sources, including the Saves parser and route selector. See [NOTES.md](NOTES.md) for the
session and release protocol.

## Native limits

Delivery currently takes one ABI call. Both encoded streams, their
offset arrays and the combined output order must each fit a u32
element count. The adapter allocates scratch proportional to pending
output. No such restriction applies to the original native vectors.

The host lends at most the fixed payload width plus one trailing byte
for Identity, Signed and Double. Scalar decoders need at most nine bytes. K
decides the result and exact offset. The formatter lends UTF-8 parts
of at most 16 KiB, and K emits the prefix and suffix once. This
stream can exceed the u32 count of a single ABI call. The single-buffer
entry retains GD_NONE for an insufficient destination. The 64-bit check
compares a 4 GiB action with Rust without allocating another 4 GiB buffer.

The pinned workspace checks overflow in both development and release.
The test compiles the original unpaused_steps with overflow checks and
debug assertions independently enabled and disabled. A checked overflow
leaves a paused backlog unchanged. A resumed simulation has already
taken the backlog before the failing addition. The adapter writes the
K result back before panicking.

## Scaffolding

The adapter directory contains 542 lines of Rust, 430 of Python, 40 of
JavaScript and 44 of shell. The other test and driver files in oracle
contain 1,151 lines of Rust, 3,101 of K, 909 of Python, 30 of JavaScript
and 75 of shell including check.sh. These counts use file extensions.
They exclude generated builds, original Rust fixtures and negative
probes in repro. No scaffolding contributes to the port total.
