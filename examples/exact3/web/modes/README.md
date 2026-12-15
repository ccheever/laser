# Static web modes

The two modules expose crate-private interfaces. The table names the K
entry points. See coverage.csv for the evidence per file. The frozen plan,
lowering, expression evaluation, theme bridge and style printer supply
immutable facts. Census alone commits accepted deltas. No K view survives
a call. The adapter lends storage, transports dependency results and moves
the returned prefix. A negative byte count discards the whole draft
(-1 capacity, -2 UTF-8, -3 invalid table or unrepresentable count). Browser state lives in the emitted script.

| Rust item in mode | K counterpart | State owner |
|---|---|---|
| Tuples | sorted distinct u32 slice | Modes builds a set, caller retains it |
| pin, style_binding, style, has_pin | web_modes_pin, web_modes_style_binding | Modes selects the last matching binding, plan owns rows |
| changing, retained | web_modes_changing, web_modes_retained | Facts caches the plan result |
| parent | web_modes_parent | Modes walks arm and region links |
| fixed_pin, folded, control_tuples | web_modes_fixed, web_modes_folded, web_modes_control | Modes owns the reversed chain and tuple selection |
| inputs, attached, attached_children | web_modes_inputs, web_modes_attached, web_modes_children | Modes orders direct children and pin expressions |
| paint, child_runtime | web_modes_paint, web_modes_child_runtime | Modes writes DOM updates and mounting logic |
| words, compose | web_modes_words, web_modes_compose, WebModesVisitor, web_modes_callback | Modes owns tuple digits, alternatives and trap fallback |
| read | web_mode_read, web_modes_bridge | Modes schedules tuple and axis reads and returns names or diagnostic |
| Ink (reads, pin, carries, resets, slots), ink_reach | web_modes_start_ink, web_modes_pending, web_modes_ink_reach, web_modes_union | Modes owns per-site flags and slot unions |
| Ink::color, boundary_ink | web_modes_color, web_modes_boundary | Modes writes declarations and layer deltas |
| Declaration (text, root_height, paired), leaf | web_modes_leaf_step, web_modes_leaf_error, web_modes_leaf_insets, web_modes_leaf | Modes checks shape and produces CSS and census deltas |

| Rust item in window_mode | K counterpart | State owner |
|---|---|---|
| enabled, argument | web_modes_enabled, web_modes_argument | Command selection lends the window bit |
| initial, attribute | web_modes_initial, web_modes_attribute | Snapshot lends axis pairs, modes writes words and HTML |
| floating_pins, managed_pins, varies | web_modes_floating, web_modes_managed, web_modes_varies | Modes selects policy, facts caches the decision |
| setter | web_modes_setter | Modes validates literals and requests dynamic validation |
| runtime | web_window_mode_emit | Modes writes overlay, publication, commit and rollback script |
| turn | web_modes_turn | Modes replaces hooks in private source order |
| bare, bare_script | web_modes_bare, web_modes_bare_script | Modes admits one press and emits its script |

## Ownership and transport

The entry points consume validated, acyclic Exact plan facts. A packed
axis table is the plan helper's string and axis subset. Integers in
byte tables are little endian. KH_NO means absent. Code and arm indices
stay in the caller's plan. The caller supplies exclusive scratch and
discards it on refusal. K owns both turn drafts and the traversal stacks,
the order of evaluation within each supplied alternative, the tuple map,
the ink path, slot union, CSS decisions, and the output cursors. K arenas
expire on return. Status -4 signals a domain refusal. Composition
returns -5 for the next deferred expression and -6 for an expression
error after replaying its preceding callbacks. K can reject a nested
pin before returning that error. The adapter publishes only successful
prefixes. An empty CSS delta commits nothing. The original census checks
for duplicate selector keys using the K equality decision.

The caller retains its caches, scope, public containers and plan.
The sibling APIs supply expression lowering, the finite JS printer,
theme recording, bridge calls and style declarations. A callback
records a value and returns K's marker or empty ink result. K walks the
alternatives, generates fallback branches and schedules further requests.
The adapter packs typed error facts. K formats the diagnostic, including
nested values. A shape check in K precedes each further style print and
tuple request. K selects either the first error or the shape refusal
for later tuples and merges the 32-bit inset masks.

Words and boundary selectors decode one tuple by successive remainder
and division from the last axis. A product is needed only for full
enumeration. The plan bridge returns a tagged u64. The high word
reports overflow and never enters the allocation size. The helper
checks against the sibling K originals on each build.

## Reproduction

Run from this directory with the lane environment and RUST_TREE set to
the pinned workspace. The build needs Python 3, the pinned Laser and Lean
checker, Node, rustc and Cargo with cached dependencies, and kmutate.
On macOS the package runner uses sandbox-exec to disallow network access.
The Linux fallback requires libseccomp.

* `./check.sh` builds the K library, replays committed cases, checks
  generated inputs and script mutations, harvests the Rust reference in
  scratch, links K in place of the two modules, runs the matrix, census,
  dependent and package, tests 34 adapter entries against stock Rust and
  both skipped and unrelated K calls, samples faults and writes evidence.json. Expect
  a nonzero exit while the recorded suite failures remain.
* `./check.sh k` builds and tests the committed vectors without Exact
  sources. `./check.sh bench` records nine alternating optimized process
  pairs in baseline.json.
* `./check.sh harvest` explicitly refreshes vectors. Normal runs compare
  them. `./check.sh report` reruns the differential checks and summarizes
  already collected Cargo logs and mutation tables. The fresh_run field
  distinguishes a full run from that report.

The stock and linked probes also include the unchanged census source
with a local bridge import. K supplies the range length and first read
decision for the shape test. The original census suite remains in both
runs. The raw replay calls and unique rows are checked separately.

The order file lets the lead coalesce unchanged text, JSON and exact-num
providers.
The check compares the remaining joined dependency definitions against
their source selections in oracle/stage.py. The standalone build imports
the base modules beside the unchanged shared types file.

The adapter contains 951 Rust lines. Other scaffolding in oracle
contains 2,790 lines of Python, Rust, JavaScript and K tests. Counts
exclude vectors, logs, generated bindings, check.sh and vendored code.
There are 1,279 lines of production K in this group.
