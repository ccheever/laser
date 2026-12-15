# Game core events

The interface follows the [core plan](../PLAN.md). These are the target
operations. See [coverage](coverage.csv) for implemented scope. Use
`RUST_TREE=... ./check.sh` with the Laser and Cargo environment from
[PORTING](../../../PORTING.md). Use `./check.sh build` without Rust or
`./check.sh bench` for paired timing.

| Rust | K | Owner |
|---|---|---|
| module `development` | `gc_development_*` | Build and command schema |
| constant `development::PREFIX` | `GC_DEVELOPMENT_PREFIX` | Build and command schema |
| constant `development::DELIVERY` | `GC_DEVELOPMENT_DELIVERY` | Build and command schema |
| function `development::topic_reserved` | `gc_development_topic_reserved` | Build and command schema |
| function `development::reserved` | `gc_development_reserved` | Build and command schema |
| function `development::capsule_input` | `gc_development_capsule_input` | Build and command schema |
| function `development::topic` | `gc_development_topic` | Build and command schema |
| function `development::event` | `gc_development_event` | Build and command schema |
| function `Input::development` | `gc_input_development` | Build and command schema |
| enum `PointerPhase` &nbsp; Down, Move, Up, Cancel · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, Printed, SavedField, StructuralPartialEq, TrivialClone | `GcPointerPhase` | Event value |
| struct `Ray` (origin, direction) · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq, TrivialClone | `GcRay` | Event value |
| struct `Pointer` (position, view_size, view, phase, ray) · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq, TrivialClone | `GcPointer` | Event value |
| struct `Inbound` (topic, payload) · impl Clone, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq | `GcInbound` | Message store |
| function `Inbound::value` | `gc_inbound_value` | Message store |
| enum `InputFault` &nbsp; UnsavedPressBuffer, PausePlaysBacklog, ArrivalOrderedPresses, FoldReportsPress, FoldDropsReleases, FoldScansQueue, PauseReencodes, DuplicatePresent, UnboundedPresses, FoldStreamOrder, FoldOwnsContacts, ReverseStream, HashOmitsHeldMoves, AdmissionKeepsHeldMove, FrontRemovedArguments · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcInputFault` | Event value |
| enum `InputKind` &nbsp; Pressed (0), Released (0), Axis (0, 1), Pointer (0), Arguments (0), Message (0), Content (resource, digest), Contact (0, 1) · impl Clone, Data, Debug, Named, PartialEq, Printed, SavedField, StructuralPartialEq | `GcInputKind` | Event value |
| function `InputKind::cancelled_pointer` | `gc_input_kind_cancelled_pointer` | Input session |
| function `InputKind::pointer_sample` | `gc_input_kind_pointer_sample` | Input session |
| struct `InputEvent` (at, player, kind) · impl Clone, Data, Debug, Named, PartialEq, SavedField, StructuralPartialEq | `GcInputEvent` | Event value |
| function `Sim::input_waits` | `gc_sim_input_waits` | Simulation lends pending state |
| function `Sim::held_moves` | `gc_sim_held_moves` | Simulation lends pending state |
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
