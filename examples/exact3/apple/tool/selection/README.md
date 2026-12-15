# Selection

The aggregate [public interface](../README.md#srcselectionrs) and
[ownership plan](../PLAN.md) define the names for this group. The
selection job borrows validated plan rows, code spans and strings.
A successful query returns the exact Boolean or publishes ordered
selection rows. It retains no borrowed storage. Writers reserve
before appending a header, source fragment or refusal. A canvas
inspection job retains the surface list until its drawer roster
request completes or fails. The host performs requested file, worker
and process operations. No worker may be started by a pure query.

The controls consumer uses these field queries.

| Original | K query | Borrowed input |
| --- | --- | --- |
| field_insets, content_insets | at_selection_field_insets, at_selection_content_insets | matching node and style edges |
| textarea, growing_textarea | at_selection_textarea, at_selection_growing_textarea | semantic tag and field sizing bindings |
| field_policy, secure_field_text, field_type_may_be_secure | at_selection_field_policy, at_selection_secure_field_text, at_selection_field_type_may_be_secure | values, types, editability and per-node handlers |
| field_handles, field_submit, field_completion | at_selection_field_handles, at_selection_field_submit, at_selection_field_completion | events by node |
| app_drawers_requested, app_canvas, resident_canvas, drawing_worker | at_selection_app_drawers_requested, at_selection_app_canvas, at_selection_resident_canvas, at_selection_drawing_worker | caller plan, request state and completions |

Only coverage.csv and the replay establish implemented behavior.

## Borrowed columns

The public queries take the columns below as needed. All counts refer
to the validated Format 7 plan. A job constructing these projections
keeps them alive through the return. Byte offsets are little endian.

| Argument | Layout |
| --- | --- |
| nodes | 33 bytes per node in wire order. Type at 0, parent at 1, arm at 5, order at 9, binding start and count at 13 and 17, handler start and count at 21 and 25, surface at 29 |
| bindings | 12 bytes per binding. Kind at 0, u16 ID at 1, code offset and length at 3 and 7, written flag at 11 |
| events | One u8 wire discriminant per handler, retaining the plan indices |
| derives | Five u32 words per row in the exact-plan code reader's order of offset, length, owner, unsettled and type |
| pool | Unchanged instruction bytes |
| spans, text | A pair of little-endian u32 offset and length per string, backed by concatenated UTF-8 bytes |
| body | A borrowed expression in the instruction pool. A literal query returns a string index or the absent value 0xffffffff |

Run ./check.sh build for native and Wasm checks, or ./check.sh for a
fresh Rust harvest, three-arm and Wasm replays and mutation sweeps.
The root checker links the control and selection forwarding functions
against one archive and runs the unmodified Rust tests.

## Native properties and events

The property scanner accepts a slice of u32 wire IDs. An empty list
returns false. The specialized readers for test identifiers, heading,
autofocus, drag links, drag assets, spring links, hrefs and viewport
take only the bindings column. Keyboard geometry takes only events.
Local drops takes both. Navigation chrome also takes the presence bit
for the compiled router. None of these scans depends on node ranges.
A Style binding with the same numeric ID does not count.

## Native views and image hits

The native query takes the case-sensitive catalogue name and the plan
columns for nodes, bindings, derives, code and strings. For control
nodes the last type and role binding win independently. A dynamic
binding clears a previously known value. The schema classifier receives
those spans and whether Value or Start appeared. Both progress forms
select the same native kind. The control query still distinguishes them.

For image hits, project only the table offsets, counts and rows read
by cp_ancestor_nodes. Keep node, arm, region, component definition, use,
frame and slot indices unchanged. The caller lends a u32 workspace
for the ordered result, marks and stack. Return codes 0 and 1 mean
false and true. Code 2 asks for a larger loan and restart, and 3 rejects
an invalid parent or arm. Only a Control or Pressable ancestor counts.

The image_roots query borrows the symbol text and seven output bytes.
K publishes the matching name ordinals in catalogue order and returns
the count. The caller interns those names as static strings. A shorter
loan returns 0xffffffff without writing, even for an empty symbol table.
