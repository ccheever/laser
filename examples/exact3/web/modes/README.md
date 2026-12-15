# Static web modes

The two modules expose crate-private interfaces. The table names the target
K surface. See coverage.csv for the implemented subset. The frozen plan,
lowering, expression evaluation, theme bridge and style printer supply
immutable facts. Census alone commits accepted deltas. No K view survives
a call. The adapter lends storage, transports dependency results and moves
the returned prefix. A negative byte count discards the whole draft
(-1 capacity, -2 UTF-8, -3 tag). Browser state lives in the emitted script.

| Rust item in mode | K counterpart | State owner |
|---|---|---|
| Tuples | sorted distinct u32 slice | Modes builds a set, caller retains it |
| pin, style_binding, style, has_pin | web_modes_pin, web_modes_style_binding | Modes selects the last matching binding, plan owns rows |
| changing, retained | web_modes_changing, web_modes_retained | Facts caches the plan result |
| parent | web_modes_parent | Modes walks arm and region links |
| fixed_pin, folded, control_tuples | web_modes_fixed, web_modes_folded, web_modes_control | Modes owns the reversed chain and tuple selection |
| inputs, attached, attached_children | web_modes_inputs, web_modes_attached, web_modes_children | Modes orders direct children and pin expressions |
| paint, child_runtime | web_modes_paint, web_modes_child_runtime | Modes writes DOM updates and mounting logic |
| words, compose | web_modes_words, web_modes_compose | Modes owns tuple digits, alternatives and trap fallback |
| read | web_mode_read | Modes schedules tuple and axis reads and returns names or diagnostic |
| Ink (reads, pin, carries, resets, slots), ink_reach | web_modes_ink_reach | Modes owns per-site flags and slot unions |
| Ink::color, boundary_ink | web_modes_color, web_modes_boundary | Modes writes declarations and layer deltas |
| Declaration (text, root_height, paired), leaf | web_modes_leaf | Modes checks shape and produces CSS and census deltas |

| Rust item in window_mode | K counterpart | State owner |
|---|---|---|
| enabled, argument | web_modes_enabled, web_modes_argument | Command selection lends the window bit |
| initial, attribute | web_modes_initial, web_modes_attribute | Snapshot lends axis pairs, modes writes words and HTML |
| floating_pins, managed_pins, varies | web_modes_floating, web_modes_managed, web_modes_varies | Modes selects policy, facts caches the decision |
| setter | web_modes_setter | Modes validates literals and requests dynamic validation |
| runtime | web_window_mode_emit | Modes writes overlay, publication, commit and rollback script |
| turn | web_modes_turn | Modes replaces hooks in private source order |
| bare, bare_script | web_modes_bare, web_modes_bare_script | Modes admits one press and emits its script |

Run ./check.sh with RUST_TREE pointing to the pinned Exact3 checkout and
the port environment loaded. The section benchmark will compare repeated
HTML attribute writes on identical mode words, alternating Rust and K
first and recording elapsed time and process memory. It makes no adoption
decision. Harness and adapter currently have zero lines.
