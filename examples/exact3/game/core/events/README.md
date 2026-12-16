# Game core events

The interface follows the [core plan](../PLAN.md). See [coverage](coverage.csv) for implemented scope. Use
`RUST_TREE=... ./check.sh` with the Laser and Cargo environment from
[PORTING](../../../PORTING.md). Use `./check.sh build` without Rust or
`./check.sh bench` for paired timing. The full check reruns the default
40-fault kmutate sample of all 13 K files (`./check.sh mutations` runs
just those) and requires the committed tables of every possible fault
in [oracle/mutations/full](oracle/mutations/full) to match the current
sources, with survivors exactly [the ledger](mutation-survivors.tsv).
See [the audit response](AUDIT-RESPONSE.md).

| Rust | K | Owner |
|---|---|---|
| module `development` | `gc_development_*` | Build and command schema |
| constant `development::PREFIX` | `GC_DEVELOPMENT_PREFIX` | Build and command schema |
| constant `development::DELIVERY` | `GC_DEVELOPMENT_DELIVERY` | Build and command schema |
| function `development::topic_reserved` | `gc_development_topic_reserved` | Build and command schema |
| function `development::reserved` | `gc_development_reserved` | Build and command schema |
| function `development::capsule_input` | `gc_development_capsule_input` | Build and command schema |
| function `development::topic` | `gc_development_topic` | Build and command schema |
| function `development::event` | `gc_development_size`, `gc_development_field`, `gc_development_event` | Build and command schema |
| function `Input::development` | `gc_development_select`, `gc_input_development` | Build and command schema |
| enum `PointerPhase` &nbsp; Down, Move, Up, Cancel · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, Printed, SavedField, StructuralPartialEq, TrivialClone | `GcPointerPhase` | Event value |
| struct `Ray` (origin, direction) · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq, TrivialClone | `GcRay` | Event value |
| struct `Pointer` (position, view_size, view, phase, ray) · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq, TrivialClone | `GcPointer` | Event value |
| struct `Inbound` (topic, payload) · impl Clone, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq | `GcInbound` | Message store |
| function `Inbound::value` | `gc_inbound_value` | Message store |
| enum `InputFault` &nbsp; UnsavedPressBuffer, PausePlaysBacklog, ArrivalOrderedPresses, FoldReportsPress, FoldDropsReleases, FoldScansQueue, PauseReencodes, DuplicatePresent, UnboundedPresses, FoldStreamOrder, FoldOwnsContacts, ReverseStream, HashOmitsHeldMoves, AdmissionKeepsHeldMove, FrontRemovedArguments · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcInput.fault` | Debug configuration, zero or a one-based variant number |
| enum `InputKind` &nbsp; Pressed (0), Released (0), Axis (0, 1), Pointer (0), Arguments (0), Message (0), Content (resource, digest), Contact (0, 1) · impl Clone, Data, Debug, Named, PartialEq, Printed, SavedField, StructuralPartialEq | `GcInputKind` | Event value |
| function `InputKind::cancelled_pointer` | `gc_input_kind_cancelled_pointer` | Input session |
| function `InputKind::pointer_sample` | `gc_input_kind_pointer_sample` | Input session |
| struct `InputEvent` (at, player, kind) · impl Clone, Data, Debug, Named, PartialEq, SavedField, StructuralPartialEq | `GcInputEvent` | Event value |
| function `Sim::input_waits` | `gc_sim_input_waits` | Simulation lends pending state |
| function `Sim::held_moves` | `gc_sim_held_moves`, `gc_events_edit_moves` | K spans and detached edits. Rust retains the live Vec loan |
| function `Sim::contact_anchor` | `gc_sim_contact_anchor` | Simulation lends pending state |
| function `Sim::slot_anchor` | `gc_sim_slot_anchor` | Simulation lends pending state |
| function `Sim::contact_cancellations` | `gc_sim_contact_cancellations` | Simulation lends pending state |
| function `Sim::holding` | `gc_sim_holding` | Simulation lends pending state |
| struct `Input` · impl Clone, Debug, Default | `GcInput` | Event value |
| function `Input::messages` | `gc_input_messages` | Input session |
| function `Input::player` | `gc_input_player` | Input session |
| struct `PlayerInput` · impl Clone, Copy, TrivialClone | `GcPlayerInput` | Tick loan from Input |
| assoc const `PlayerInput::MAX_WINDOW` | `GC_PLAYER_INPUT_MAX_WINDOW` | Tick loan from Input |
| assoc const `PlayerInput::MAX_ACTIONS` | `GC_PLAYER_INPUT_MAX_ACTIONS` | Tick loan from Input |
| function `PlayerInput::pressed` | `gc_player_input_pressed` | Tick loan from Input |
| function `PlayerInput::pressed_within` | `gc_player_input_pressed_within` | Tick loan from Input |
| function `PlayerInput::consume` | `gc_player_input_consume` | Tick loan from Input |
| function `PlayerInput::released` | `gc_player_input_released` | Tick loan from Input |
| function `PlayerInput::held` | `gc_player_input_held` | Tick loan from Input |
| function `PlayerInput::axis` | `gc_player_input_axis` | Tick loan from Input |
| function `PlayerInput::pointers` | `gc_player_input_pointers` | Tick loan from Input |
| function `PlayerInput::contacts` | `gc_player_input_contacts` | Tick loan from Input |
| enum `ContactSlot` &nbsp; First, Second · impl Clone, Copy, Data, Debug, Eq, Named, Ord, PartialEq, PartialOrd, Printed, SavedField, StructuralPartialEq, TrivialClone | `GcContactSlot` | Event value |
| development::DevelopmentCommands | GcDevelopmentDevelopmentCommands | Data declaration, selected at build time |

Input owns the saved queue, held actions and axes, buffered presses,
primary contacts, held moves and anchors. It also owns transient edges,
consumption, samples and messages through tick completion. The queue
group owns upstream admission, tracing and decoded arguments. History
owns time, rollback, poison and publication. Saves owns the surrounding
sections. The caller lends backing storage. K computes the replacement
and its extent in detached space. Only success replaces the prior root.
No loans persist. The Rust test adapter transports values in both
directions and retains the Rust API's lifetimes.

## Joining the implementation

Use [join](join) for production. The combined core provides the shared
types and the Data reader, text, digest, codec and shape operations
through base/join and base/data.join. A standalone check uses base followed by local
copies of the remaining Data sources. The test library also includes
[commands.lsrk](commands.lsrk). Command construction and typed selection
are excluded from the production manifest. The test adapter supplies
delivery mode explicitly, with the original Rust build configuration.

An input session lends a frame containing held actions and axes,
buffered presses, primary contacts, both anchor lists and the queue.
Every list starts with a little-endian u32 count. Rows use the original
Data field order. The return frame inserts pressed and released edges,
pointers, slotted samples and messages before the remaining queue.
The caller supplies separate row, index and output storage. The status
is zero on success. A capacity refusal has status 9 and publishes no
bytes. Reuse scratch or retry with more space against the same source.
Only the successful result permits dropping the returned number of
decoded arguments. An argument change receives its rank from K.

The packed event store indexes the same immutable bytes with
generation-checked handles. A batch reset invalidates all handles.
The test adapter transfers whole frames and keeps the original Rust
containers between calls, except contact anchors: their two Vecs hold
K's own row records and are lent to K as row slices.

## Ownership at the adapter

* K decides InputKind tags, tick admission, pause folding, press limits,
  current state, hash framing, save validation and contact transitions.
  It selects indices for queued arguments, content and typed commands.
  The adapter transports caller types, iterators, debug field formatting,
  source locations and Data diagnostics.
* Contact anchors are rows of two K records, `GcEventsAnchorRow` and
  `GcEventsHeldRow`. `Anchors` keeps a Vec of each between calls and
  lends them. K reads them from a save's tail or a frame, writes them
  back in either form, finds a primary anchor and (by binary search) a
  slot's, admits a contact in place into one spare row, and writes each
  row's Debug text. The adapter wraps each row in a transparent type
  whose constructor and Debug match the Rust declarations, converts a
  Pointer into a sample row and builds a DecodeError from K's status.
* K accepts an explicit move edit against an immutable frame. It checks
  the event and index and writes a new frame into detached space. The
  adapter uses this operation to drop superseded moves. Rust still lets
  callers hold, resize or take the entire result of Sim::held_moves
  and mutate a queued argument Vec after a call. Those two methods span
  11 lines in input.rs. See [the view](repro/held_moves.lsrk) and
  [the resize](repro/held_grow.lsrk) for compiler reproducers.
* The game supplies its development command name and visits fields in
  declaration order. A scalar sink in the scratch Writer calls K for
  widths, bits, canonical NaNs and section lengths. K accepts raw runs,
  builds the message and selects matching indices. On iteration K
  validates the selected payload against its schema. The game's Data
  implementation materializes its Rust value. No host function pointer
  crosses into K.
* GcInput.fault uses zero for normal execution. Values 1 through 15
  follow the interface table in order. Other simulation owners still
  select their own debug faults.

## Reproduction and scaffolding

Run from this directory with the environment in the core plan and the
Rust checkout at RUST_TREE. The suite needs its pinned Bun available on
PATH. Temporary files go to the printed scratch directory. The regenerated
Rust vectors must match the committed cases and admission sample exactly.
The instrumented oracle records the original private method's frame before
and after admission. The adapter uses another copy. Its Data derive edit
is confined to InputKind tag operations. The adapter checks Rust test
sources against the reference. See [the receipt](evidence.json) for pins,
host, vector digests, test totals and mutation names.

The oracle, generators and benchmark drivers contain 2,683 lines of
Python, shell, Rust and JavaScript, and 1,430 lines of hand-written K
tests and table drivers. The adapter has 1,102 lines and check.sh has 79.
These counts exclude generated tables (`vectors`, `admissions`,
`pending_cases` and the four `*corpus.lsrk` files) and bindings. None
contributes to ported coverage. Each generated table is regenerated from
the pinned Rust by the check and must equal the committed file.
