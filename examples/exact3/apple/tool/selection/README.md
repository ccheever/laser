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

## Interface and ownership

The table uses the actual exports in the local build order. In a
sequence each unqualified name also takes the `at_selection_` prefix.
The plan owner lends immutable inputs for one call. Selection owns
intermediate state and publishes the result into the caller's storage.
The Rust adapter copies the result or interns static references. Canvas
jobs keep the supplied worker completion alive across buffer retries.

| Rust item | K operation or representation | Result owner |
| --- | --- | --- |
| RequestFlag, ListFlag, RequiredLinks | AtRequiredLinks in declaration order, with 0 absent, 1 present and 2 carrying the flag | link job |
| OriginCollection | at_selection_origin_kind, flat 0, projected 1, notebook 2 | link job |
| KindRefusal | at_selection_kind_refusals, ordered sites and UTF-8 spans | admission job |
| CanvasSelection | at_selection_canvas_selection, ordered streams and undrawn flag | canvas job |
| Tier2Promotion, tier2_carried_style, format_tier2_promotion_diagnostic | core-plan promotion rows, cp_tier2_carried_style, cp_format_tier2_promotion_diagnostic | core-plan re-exports |
| `classifies_accounts` | at_selection_typed_links (request word equals 2) | selection |
| `has_seek` | at_selection_typed_links (list word equals 2) | selection |
| `app_sources` | at_selection_wire_sources | selection |
| `required_inputs` | at_selection_required_inputs | selection |
| `required_links` | at_selection_wire_links | selection |
| `required_plan_links` | at_selection_typed_links | selection |
| `required_collection_links` | at_selection_typed_links | selection |
| `literal_string` | at_selection_literal_string | selection |
| `swift` | at_selection_wire_registry (discard the router bit) | selection |
| `swift_registry` | at_selection_wire_registry | selection |
| `swift_origin_registry` | at_selection_wire_origin_registry | selection |
| `origin_open` | at_selection_clock_entries then opener and opener_text | selection |
| `opener` | at_selection_opener then opener_text | selection |
| `for_envelope` | at_selection_wire_origin | selection |
| `constructor` | at_selection_origin_recipe then origin_arguments | selection |
| `check` | at_selection_origin_check | selection |
| `features` | at_selection_origin_recipe then origin_arguments | selection |
| `link_border_grid` | at_selection_link_border_grid | selection |
| `native_hints` | at_selection_native_hints | selection |
| `appearance` | at_selection_appearance | selection |
| `emits_paint` | at_selection_emits_paint | selection |
| `inline_paragraphs` | at_selection_inline_paragraphs | selection |
| `accessibility_hidden` | at_selection_accessibility_hidden | selection |
| `heading` | at_selection_heading | selection |
| `select_control` | at_selection_select_control | selection |
| `slider` | at_selection_slider | selection |
| `switch_control` | at_selection_switch_control | selection |
| `date_picker` | at_selection_date_picker | selection |
| `native` | at_selection_native | selection |
| `kind_refusals` | at_selection_kind_refusals | selection |
| `uses_box_transforms` | at_selection_uses_box_transforms | selection |
| `text_styles` | at_selection_text_styles | selection |
| `tier2_text_promotions` | at_selection_tier2_text_promotions | selection |
| `needs_tier2_text` | at_selection_needs_tier2_text | selection |
| `style_refusals` | at_selection_style_rows (tier and canvas off) | selection |
| `style_refusals_for_tier` | at_selection_style_rows (canvas off) | selection |
| `style_refusals_for_product` | at_selection_style_rows after style_requests, presentation_flags and stamp_answers | selection |
| `reports` | at_selection_reports | selection |
| `clock` | at_selection_clock | selection |
| `image_control_hit` | at_selection_image_control_hit | selection |
| `image_roots` | at_selection_image_page over at_selection_image_roots | selection |
| `accessibility` | at_selection_accessibility | selection |
| `landmarks` | at_selection_landmarks | selection |
| `separator_keys` | at_selection_separator_keys | selection |
| `status_announcements` | at_selection_status_announcements | selection |
| `requires_label_breaks` | at_selection_requires_label_breaks | selection |
| `typography` | at_selection_typography | selection |
| `alerts` | at_selection_alerts | selection |
| `prompt_fields` | at_selection_prompt_fields | selection |
| `colour_scopes` | at_selection_colour_scopes | selection |
| `scroll_indicators` | at_selection_scroll_indicators | selection |
| `snap` | at_selection_snap | selection |
| `press_haptics` | at_selection_press_haptics | selection |
| `visual_effects` | at_selection_visual_effects | selection |
| `appearance_effects` | at_selection_appearance_effects | selection |
| `native_property` | at_selection_native_property | selection |
| `autofocus` | at_selection_autofocus | selection |
| `pinned_headers` | at_selection_pinned_headers | selection |
| `header_search` | at_selection_header_search | selection |
| `navigation_chrome` | at_selection_navigation_chrome | selection |
| `local_drops` | at_selection_local_drops | selection |
| `drag_links` | at_selection_drag_links | selection |
| `drag_assets` | at_selection_drag_assets | selection |
| `spring_links` | at_selection_spring_links | selection |
| `hrefs` | at_selection_hrefs | selection |
| `viewport` | at_selection_viewport | selection |
| `keyboard_geometry` | at_selection_keyboard_geometry | selection |
| `viewport_preferences` | at_selection_viewport_preferences | selection |
| `fold_env` | at_selection_fold_env | selection |
| `style_reads` | at_selection_style_visit | selection |
| `vector_sites` | at_selection_vector_ids over at_selection_vector_sites | selection |
| `test_identifiers` | at_selection_test_identifiers | selection |
| `sdui` | at_selection_sdui | selection |
| `field_insets` | at_selection_field_insets | selection |
| `content_insets` | at_selection_content_insets | selection |
| `textarea` | at_selection_textarea | selection |
| `growing_textarea` | at_selection_growing_textarea | selection |
| `field_policy` | at_selection_field_policy | selection |
| `secure_field_text` | at_selection_secure_field_text | selection |
| `field_handles` | at_selection_field_handles | selection |
| `field_submit` | at_selection_field_submit | selection |
| `field_completion` | at_selection_field_completion | selection |
| `app_drawers_requested` | at_selection_app_drawers_requested | canvas job |
| `app_canvas` | at_selection_canvas_entry then canvas | canvas job |
| `canvas` | at_selection_canvas | canvas job |
| `resident_canvas` | at_selection_canvas_entry then canvas_selection | canvas job |
| `drawing_worker` | at_selection_drawing_worker | canvas job |

The public textarea queries are re-exported from fields. The adapter
keeps the external core-plan re-exports at their Rust dependency boundary.
The K provider implementations used here live in the lead's vendor tree.
`coverage.csv` records evidence separately from this interface inventory.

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

## Reproduction

Source the lane environment and use this directory. The parent
environment script selects the local SDK for native K tests and sets
the offline Cargo target. Set RUST_TREE to the pinned Exact3 checkout
when running outside a lane. Use a separate AT_WORK for concurrent
runs. The harvest replaces the disposable Exact3 tree there.

* `./check.sh build` needs no Rust source. It runs the release Lean
  build, every test on the three native arms and the Wasm exports.
* `./check.sh` and `./check.sh verify` add the fresh bytewise Rust
  harvest, generated comparisons, buffer checks and the linked controls.
  Each checks the mutation input hashes, runs the original comparison
  against the new archive and executes the focused handoff assertions.
  A stale original sweep key stops reuse. The handoff sweep runs on
  changed inputs only. See [ownership.md](ownership.md) for scope.
* `./check.sh bench` prints and saves the raw alternating samples for
  20,000 image_roots calls. See research.md for allocation boundaries.

The standalone integration check copies the lead's selection rewrite
into the scratch build. It runs the selection filter, explicit ignored
suspension case, clock test binary, exact-macos and Apple tool library
on stock Rust and again with only selection replaced. The last suite
excludes the test that signals PID 1. The untouched Rust tests are
checked by SHA-256. A separate probe observes actual ABI calls, then
suppresses each in turn and requires a different answer. It also
perturbs the reply after each successful call and checks that substituting
the stock observation fails the dependence test. The root
checker links additional groups against a combined archive.

A matched stock failure is still a failure of the underlying test.
The receipt records both sides and leaves rung 3 unclaimed. An outcome
difference causes the check to fail after recording the comparison.

Physical source counts exclude the oracle, the adapter, test inputs,
shared sources and vendor files. See [REPORT.md](REPORT.md).

To repeat the independent macOS control after a timing failure, source
`../oracle/environment.sh`, set AT_WORK to its former value with
`/stock-repeat` appended, TMPDIR to that new directory and
CARGO_TARGET_DIR to its cargo subdirectory. Use its catalogue-cache and
test-products directories for EXACT_APPLE_CATALOGUE_CACHE and
EXACT_HOURLY_PRODUCTS. Run
`python3 -B oracle/integration.py repeat-dependent`. This saves a new
summary and leaves the first two outcomes in place.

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

For repeated windows use at_selection_image_page with eight zeroed
bytes retained across calls. The first seven hold catalogue ordinals
and byte seven holds the membership mask. Only the returned prefix
is valid. A short loan returns PLAN_NONE without writing. Overlap
windows by 30 bytes to preserve every possible split.

## Canvas request and refusal

The initial drawer probe starts at completion 0. A compile-only job
returns false without a request. Otherwise K writes the relative path
of the manifest, or returns its required capacity as a negative length.
The caller checks the exact path for a regular file once and resumes
with completion 1 for a file and 2 for every other outcome. K scans
the node column only on a file result. Final values are 0 and 1.

The colour query borrows one node and the usual expression columns.
The first colour-space property decides. A missing property and the
literal srgb succeed. A computed or unsupported colour returns the
complete UTF-8 refusal with its site, surface and colour. An undersized
loan receives no writes and the negative required size. K also parses roster bytes, checks arity, selects GPU fallback and
groups diagnostics. The host builds and invokes the requested worker.

## Control gates

Slider, Switch and DatePicker consume the same columns as native view
selection plus the canvas and all-controls flags. Select consumes the
exact-core-link display projection. The first two words count strings
and nodes, followed by the string boundaries in the combined UTF-8 and
code pool. Each node has three words for type, skip and binding count
and four words per binding for kind, ID, start and end. Skip is unused
here. The projection retains duplicate and overlapping binding spans.

## Required links

The caller lends the plan projection and every code range, including
the additional declaration arguments of a collection. Use pairs of
u32 offsets and lengths into pool. Sources and resources are string
indices. Slots are persist and optional owner pairs, with 0xffffffff
for no owner. Meta is the following twelve u32 values in order.

1. Format and router presence bits.
2. Counts of sequences, fetches, mutations and keyframes.
3. Counts of component definitions, route parameters, redirects, route
   guards, route splits and route windows.

Call at_selection_scan_required_links with account 0. Status 1 requests
account classification from the plan owner. Resume with the same
columns and 1 for false or 2 for true. A destination shorter than
eleven words receives status 2. Neither status writes any words.
On status 0 read the first eleven words in AtRequiredLinks field order.
Zero means absent. A present row is 1, raised to 2 for a requests row
that classifies accounts or a lists row with seek enabled. K makes
every decision, including whether to ask for classification.

## Ordered link rows and clock openers

at_selection_required_rows takes the eleven result words above and a
thirteen-byte destination. It returns the count of valid IDs in the
published prefix, or 0xffffffff without writing if either loan is short.
IDs follow apple/link_table.rs in declaration order. The requests
and lists entries each have a second optional row. Use the returned
ordinals to intern names. at_selection_opener returns 0 for clocked,
1 for wall, 2 for monotonic and 3 for the ordinary view opener.

## C and Swift registry output

The caller lends UTF-8 link names concatenated in input order, with
one u32 exclusive end per name. The product kind is 0 for ordinary,
1 for flat, 2 for projected and 3 for notebook. The remaining inputs
are the clock byte and the accessibility, account and border flags.
at_selection_emit_registry returns the negated required size without
writing if the loan is short. Retry with that many bytes. The first
four little-endian bytes give the header size. Read the header and
then the Swift string. A zero header size instead denotes a UTF-8
diagnostic occupying the entire payload.

The emitter preserves duplicates. Lists and list_seek follow the other
entries, with both partitions stable. K selects origin prefixes,
creation calls, accessibility publication, the router extension and
the complete error for the first unknown key. The caller retains the
input projection and releases the temporary frame after copying or
transferring the strings. See the byte entry points below for admission.

## Accessibility, styles and the grid

The role queries take bindings, the original code pool and the string
columns. Separator keys additionally need nodes and events. This query
requires both a key handler and a matching role on the same node. A
computed expression may name any role. K scans the original expression
for this decision, including every string token, without following a
derive as it does for a literal query.

Appearance, paint, native hints, colour scopes, scroll indicators, snap,
visual effects, appearance effects and label breaks take bindings alone.
Typography and text_styles also take nodes. Only an implicit heading
style on the same node can be suppressed. Unknown style IDs select no
metadata. The written byte at binding offset 11 is significant.

at_selection_registry takes bindings and the origin and router bits.
Bit zero of its result selects the UIKit border grid. Bit one returns
router presence. Origin constructors handle their own display scale.
at_selection_link_border_grid writes just the two grid fragments in
the same sized frame as the complete registry.

## Containers and fields

Pass the same sites projection as image_control_hit, including all
four classes of parent edges. inline_paragraphs also takes nodes.
accessibility_hidden additionally takes bindings. A node counts as a
container only if some node, region, component use or component slot
names it as parent.

alerts takes bindings and the code and string pools. prompt_fields
adds sites, nodes and the same scratch and status convention as image
hits. It includes the field itself in the ancestor walk. header_search
also takes derives and router presence. It starts above the field.
A dynamic field type might be search. The enclosing tag must resolve
to the exact header literal.

## Viewport, styles and SDUI

Each resource row contains four u32 words in order. They hold the
source string ID, type kind, first field and field count. The caller
flattens field name IDs in resource order, preserving duplicates.
viewport_preferences also takes the two string columns. fold_env
adds events, bindings, code and route split count. K inspects viewport
preferences on every type and fold geometry only on records.

Zero a three-word u32 cursor to start style_reads. True yields the
binding index, next instruction offset in this binding and string ID.
Pass the original binding ID, code range and string to the caller's
predicate. Stop at the first acceptance or when K returns false.
A loan shorter than three words returns false without writes. The fold
query uses this same iterator internally. Each binding restarts at
offset zero even if the preceding binding contained an invalid opcode.

sdui takes pairs of header name and value string IDs from the fetch
header ranges, bindings, code and both string columns. K compares the
name case insensitively, the media type exactly and the two surface
names as ASCII tokens in the authored semantic tag.

## Clock, app sources and press feedback

Use the core-plan bytecode provider's unchanged Tables projection.
clock borrows the words, string pool and instruction bytes. app_sources
takes words and strings and requests a u64 destination. A negative
length requests space for the count and every potential source. On
success the return value and word zero contain the count. Subsequent
words identify the selected strings in declaration order.

press_haptics takes the node, binding, derive, code and string columns,
then the provider's text and writable projection. It restores the
four scratch header words for a node argument. Start with a u32 work
loan of the projection length plus the code byte count and a u64 loan
of twice that size plus eight. Status 2 asks the caller to double the
loans and retry. Zero and one denote false and true.

### Sources from encoded bytes

at_selection_wire_sources accepts an immutable Format 7 image, u32
scratch and at least nine u64 result words. Start with no scratch and
nine result words. On PLAN_NONE grow both loans to at least the sizes
in result words zero and one and retry with the same bytes. Validation
and table projection can each require a retry. Keep the larger size
from earlier attempts. A size above the u32 ABI limit cannot be lent.

On success the status is zero. Word zero counts the selected names.
Each following word packs the start in its low 32 bits and the byte
length in its high 32 bits. Copy those ranges from the original input
before releasing it. Names retain source order. Neither the plan nor
a pointer to its private arenas escapes.

On a plan error keep the status, the first nine result words and the
original input together. Pass them to at_selection_wire_diagnostic.
It returns the required byte count and writes the complete UTF-8 message
when the caller provides enough space. PLAN_NONE rejects an invalid
error descriptor. The first nine words follow the plan codec's error
projection in table, row, field, x, y, code tag, PC, code name and
code value order. Only use descriptors returned by the decoder.

## UIKit kind refusals

kind_refusals borrows the same columns as native view selection, a
drawing flag, one temporary u32 per node and a byte destination. A short
temporary loan returns -1. Any other negative result requests that many
bytes, with no destination writes. A nonnegative result counts the
payload bytes. Each group starts with its NUL-terminated key, description
and guidance, then a little-endian u32 count and that many u32 node IDs.
Groups follow scene order. Their sites follow plan order. The drawing
flag removes only the Canvas group.

## Pinned headers

at_selection_pinned_headers borrows the ancestor table, original nodes,
bindings, derives, bytecode and strings. Reserve the ancestor table
length in words plus 15 words per binding as temporary storage. Status
2 requests more space. Zero and one denote false and true. The K query
uses the final direct SemanticTag on each node and checks every authored
PositionType in a section header. A nonliteral position may become
sticky. A nonliteral semantic tag cannot establish a section header.

## Vector sites and Tier 2 text

at_selection_svg_roots takes the node and binding bytes, derive ranges,
code, strings, theme rows and optional region parents. For n nodes lend
3n edge words, n+1 offsets and n words each for children, roots and
scratch. Lend three further work slices for geometry, all the same
length. On PLAN_NONE-1 enlarge all three and retry from the beginning.
PLAN_NONE indicates an invalid projection or insufficient fixed loans.
Only a successful count publishes that many root IDs, in plan order.
K owns a private stack of inherited paint and traversal state.

Supply the resulting IDs, the ancestor table and
the parent columns of nodes and of regions, component uses and slots.
Keep absent edges as PLAN_NONE. at_selection_vector_sites uses a private
mark byte per node, a separate output byte per node and the core-plan
ancestor stack. Zero publishes all bits. On 2, discard the result,
increase the short loan and retry. A bad root or node count returns 3.

The adapter calls at_selection_vector_ids with the same columns.
It returns the count of ordered IDs in the walk stack, -1 to retry
with a larger loan, or -2 for invalid input. Only the public set
conversion needs Rust collection storage.

Pass the marked node IDs in ascending order and the display projection
to at_selection_tier2_text_promotions. K writes the projection's skip
bits and output triples of node, property ID and reason ID. The return
value counts words. PLAN_NONE means no output should be consumed.
cp_display_dictionary supplies the original UTF-8 labels for Rust's
static-string interface. at_selection_needs_tier2_text takes the same
loans and returns zero, one or 2 for a failed projection.

### Box transforms

at_selection_uses_box_transforms takes node and binding records, event
bytes, the expression pool, string spans and text, record field counts
and ascending vector site IDs. Provide four scratch words and one stack
byte per pool byte. A short loan returns 2. Otherwise 1 selects the
transform hooks and 0 omits them. No scratch contents survive a call.

### Drawer roster

Pass the raw stdout of the worker to at_selection_drawer_roster with
one output name byte and three u64 words per input byte. These bounds
allow the entire decode in one call. The return value counts tuples.
For tuple i the three words at 3i are the start and exclusive end
in the UTF-8 name buffer and the argument count. The order, duplicates
and empty names are all preserved. Discard both buffers after -1 for
a short loan or -2 for invalid input. For diagnostics call
at_selection_drawer_error with the same input, the desired prefix,
one scratch byte per input byte and a destination. A positive result
counts all written bytes including the prefix. Zero means the parse
succeeded. On valid input an empty prefix needs neither name scratch
nor message storage. On -1 discard both buffers and retry with more room.

### Canvas admission

at_selection_canvas_entry accepts a resident bit, the compile-only bit
and the manifest reply used by at_selection_app_drawers_requested.
When resident is set, 2 calls the selector with the original target.
In application mode 0 publishes an empty list and 1 requests the
ordinary Canvas selection and publication. A larger positive number
requests a file probe on the supplied relative path. A negative number
requests that many bytes of buffer space in absolute value. Reuse the
same input until the operation completes. The caller owns and releases
the paths, worker handle and output loans. The published selection
streams together represent CanvasSelection.

After ./check.sh build, run python3 -B oracle/canvas_seeds.py with the
same environment to replay the five targeted changes in scratch.

at_selection_canvas_selection takes node and binding tables, derive
words, surface pairs of name ID and argument count, code, string spans,
text and the resident flag. Lend one scratch ID per node, a colour
buffer of 256 bytes plus twice the plan text length, a u32 row buffer
and message bytes. A row loan of 5 + 12 times the node count + 3 times
the number of referenced bindings covers the largest output.

Start with completion zero. Only -3 requests the worker roster. Resume
with 1 and the contiguous decoded names, exclusive u32 ends and u64
arities, or 2 and the error in names with empty columns. On -1 check
the columns and grow the ID or row loan. On -2 grow the colour loan.
A nonnegative result gives the message bytes required. Retry when it
exceeds capacity. Keep the same completion for every retry.

Once complete, the first two row words are the entry count and undrawn
bit. Each triple contains a tag, key and exclusive byte end. Consume
in order, preserving each of the four independent streams. For instance,
a GPU diagnostic has no position in the list of refusals. Tag 1 selects
a plan name ID. Tag 2 appends a refusal for the
site. Tag 3 supplies the optional single refusal. Tag 4 writes a GPU
diagnostic for the site. The last two carry no extra newline.

### Drawing worker

Pass a fresh pair of zero words to at_selection_drawing_worker with the
explicit target presence flag and event zero. Request 1 raises the file
limit. Reply with event 1. Request 2 reads the environment key of length
state[1]. Reply 1 for a present OS string or 2 for absence. Requests
3, 4 and 5 build with the default, explicit or hourly path respectively.
Reply 1 for a worker path or 2 for the carrier error. Consume the path
on terminal 0 and the error on terminal 6. Discard both state words.
A short key buffer returns its negative required length without another
file-limit request. A state shorter than two words returns -1. An
unexpected completion or a repeated terminal call returns -2.

### Canvas fetch and final result

Start at_selection_canvas_fetch with two zero words, event zero and
empty bytes. With a result below -2, reserve -result-2 bytes and repeat
the same call. The state stays put. A result of -1 or -2 rejects the
state or event. Take state[1] bytes of output for each request.

| Return | Operation or result |
| ---: | --- |
| 1 | Probe the given app-relative manifest path. |
| 2 | Request the drawing worker with the original target handle. |
| 3 | Execute the worker at the app root with the given argument. |
| 4 | Decode stdout with at_selection_drawer_roster. |
| 0 | Publish the accepted tuples. |
| 6, 7, 8 | Return the manifest, host or child error in the output. |
| 9 | Prefix the parser diagnostic with the returned bytes. |

Reply 1 for success and 2 for failure with the error bytes. A subprocess
that ran but failed uses 3 with raw stderr. K counts exactly the
UTF-8 bytes after replacement before publishing any of them. Retry
a short loan with the same stderr and unchanged state. Retain stdout through the
parse and all buffer retries. On operation 9 pass the bytes to at_selection_drawer_error
as the prefix. The worker and subprocess handles never enter K.

For at_selection_canvas supply the contiguous refusal text and exclusive
u32 ends, the optional single refusal bytes and a separate presence bit.
Zero selects the drawer list, -1 rejects an invalid range and a positive
result is one plus the required error length. Discard a short output
and retry the same selection. No fetch is repeated during publication.

## Gesture conflicts

at_selection_pan_conflict takes the node index, product flag and borrowed
transform columns. It returns bit 0 for a native gesture, bit 1 for a
reorder handle and bit 2 for a competing pan. Value 8 means that the
index is invalid or the expression scratch is short. Canvas competes
with every local pan. Other products require a gesture, a reorder handle
or a height or transform drag binding. at_selection_gesture_carried_style
recognizes styles that may follow the moving layer.

## Admission and text promotion

at_selection_style_scope writes one byte per site. Bit 0 excludes the
authored SVG subtree and bit 1 marks sites where a glyph promotion
affects Hyphens and TextBoxTrim. The caller lends the display projection
and its pool, site and parent tables, boundary parents and binding bytes.
It also lends one ID and one mark per node, the ancestor stack, promotion
triples and the result bytes. The query returns 0 on success, 2 for
short storage and 3 for inconsistent counts. The adapter publishes
only a successful result.

## Drag handles

at_selection_invalid_handles consumes the original site table, nodes,
bindings, code and event bytes. Lend seven words per node, a byte for
each occurrence of an event and up to two output words per node.
Each output pair contains the original site and property ID, 75 for
heightDragFor and 76 for transformDragFor. The return value counts
output words. PLAN_NONE rejects the loan without publishing a list.

## Style refusals by product

at_selection_style_requests consumes nodes, bindings and the site masks
from at_selection_style_scope and at_selection_pan_conflict. It emits
triples of site, binding index and flags. Bit 0 requests gesture handling
and bit 1 supplies the glyph conflict. Call at_selection_stamp_answers
to produce one carried byte per triple. at_selection_style_rows takes the requests,
answers, tier and product flags and the invalid-handle pairs. It emits
ordered site and code pairs. Codes below 65536 are style IDs, 65536
means pan and the two remaining codes are 65536 plus a handle property
ID. Both calls return a word count or PLAN_NONE. Publish only the
successful prefix. The adapter maps style bits to the pinned field spellings.

at_selection_style_catalogue takes the binding bytes and request triples
and emits one byte per request. Bit 0 is image-enabled UIKit support,
bit 1 is heading-only support and bit 2 is basic scene support. A short
output, partial triple, unknown style bit or invalid binding index returns
PLAN_NONE. Discard partial bytes on failure. The caller lends this column
to at_selection_presentation_flags. No Rust style predicate participates
in the adapter.

at_selection_presentation_flags accepts the core-plan bytecode tables,
their text and code, the request triples and the low three catalogue
bits per request. Lend one work word per table word, a byte per text
byte and a destination byte per request. Start the u64 value loan at
twice the sum of table words and code bytes plus eight. Double that
loan after PLAN_NONE on validated input with the other sizes satisfied.
Discard partial results on retry. K walks guarded alternatives and
parses timings, numeric rotations, axes, touch action and corner shape.
The returned bytes feed the stamp classifier.

at_selection_stamp_answers receives plan columns, a sites table, the
request triples and two columns of classification inputs. Per request,
bits 0 through 4 are image-enabled UIKit, heading-only, basic scene, presentation and
planar rotation. Per string, bits 0 and 1 report a fixed theme value
and a Web metric of unset. The K classifier reads the direct expression,
written flag, gesture bit and conflict bit itself. Lend the site table
length plus 15 words per binding for facts, 8 plus four words per binding
for the display view, one word per binding for packed keys and an
ancestor stack. Start with twice the site table length plus four words
for the stack. PLAN_NONE on a validated request and correctly sized
columns calls for a larger stack. Discard partial answers on retry.
The adapter owns and releases the loans once the result is copied.

### Theme and metric words

at_selection_theme_words takes the plan's string spans and text plus
five u32 words per theme declaration in source order. Lend the name,
value and role string IDs, kind and number of slices. One result byte
per string reports a fixed literal in bit 0 and an unset Web metric in
bit 1. A result of PLAN_NONE indicates a malformed column length or a
short output loan. The first declaration of a name wins. The colour
grammar accepts hex and light-dark pairs. Other kinds exclude sliced or
role-based values and parse a finite scalar, length or nonempty shadow.
A neutral-only style metric has an implicit Web value of unset.

## Native catalogue

at_selection_native_hints reads nodes, bindings, code, string spans and
text. It takes one byte per route in order, the K foreground blur
answer and the K press-haptic answer. The second tab root selects the
catalogue independently of property hints. The query shares cl_layers
with box transforms for the background-image decision.

at_selection_foreground_blur borrows the core-plan bytecode tables,
name bytes and instruction pool. Supply one work word per table word
and two u64 slots per table word and code byte, plus eight. On result
2 discard scratch and increase the loan. A result of 1 means at least
one style filter could require foreground blur. A result of 0 means no
filter, or only closed outcomes whose lists are empty or contain one
zero-radius blur. Non-string and open outcomes conservatively select 1.

## Origin collections

The caller keeps the admitted collection, name and clock entries alive
until the last call returns. Pack the following facts into bits 0 through
6 in order. They are mapped fields, composite key, served order, projected
order, paging, notebook write stamps and presence of a served declaration.
at_selection_origin_kind returns 0 for flat, 1 for projected and 2 for
notebook. at_selection_origin_recipe returns the constructor ID in the low
byte, feature set in the next byte and entry mask above them. The feature
IDs 1, 2 and 3 select no additional features, projected-order and
notebook-write-stamps. Constructor IDs follow the kind order.

Pass the declared name bytes and candidate kind to at_selection_origin_check.
Zero accepts. A positive length publishes the complete refusal. On -1
discard the output and retry with a larger buffer. An unknown kind returns
-2 here and PLAN_NONE from the recipe. at_selection_origin_suffix takes
the wall and elapsed clock flags. A negative result requests that many
bytes in absolute value. Success returns the total size of a little-endian
u32 header length, the C declaration and the Swift binding. Append each
piece to the corresponding string from the registry.

## Ordinary links from plan bytes

Give at_selection_wire_links the original immutable image, separate
u32 work and byte index buffers, and eleven u64 result words. Start
with empty buffers. On PLAN_NONE grow work to at least word zero and
the byte index to at least word one, keeping the larger capacity from
any earlier attempt. A short result returns PLAN_INVALID. Decode errors
use the nine-word at_selection_wire_diagnostic convention above.

Status zero publishes the same eleven values as
at_selection_scan_required_links in AtRequiredLinks field order.
The ordinary reader supplies its own account decision. The origin
reader includes write arguments after the ordinary code pairs.
The node and binding loans expire when the query returns. Only the
eleven integers survive a successful call.

## Ordinary registry from plan bytes

Call at_selection_wire_registry with the same data, work, packed and
eleven-word result loans as at_selection_wire_links. Add an independent
byte buffer for the result. PLAN_NONE has the same two scratch sizes.
PLAN_NONE minus one asks for a frame of at least result[0] bytes.
Preserve all earlier buffer capacities across retries. On status zero,
result[0] is the number of frame bytes, result[1] is the router bit and
the first four bytes of the frame are the little-endian header length.
The header precedes the Swift source. Zero header length indicates
a diagnostic payload. Other plan statuses use the nine error words
and at_selection_wire_diagnostic. The reader releases every private
arena before returning. The ordinary swift wrapper just drops the bit.

## Origin envelope reader

Pass the original immutable EXCL bytes to at_selection_wire_origin.
Lend separate buffers for normalized plan bytes, u32 scratch, a u64 map,
a message and two result words. Begin with empty buffers and retry with
the same input when the status is PLAN_NONE. The first word then
selects normalized bytes (0), scratch words (1), map words (2) or message
bytes (3). The second word gives the requested capacity in those units.
On status 1 the first word gives the UTF-8 refusal length. On success
the two words hold the collection kind and declaration facts. Discard
all work loans after the call. K owns the reader, the order of checks,
the sites, the normalized body and the diagnostic. A refusal may borrow
the declaration name from the envelope and a source name from the inner
plan. Both loans survive through formatting.

## Origin registry

Use at_selection_wire_origin_registry with the same work loans and
a separate byte slice for the packed string index. Growth selector 4
names that slice. The message loan carries either the complete refusal
or the successful frame. The first four bytes of a success give the
little-endian C header length. The remaining bytes after the header
are the Swift source. Result word zero is the frame length and word
one is the router bit. Reject short result arrays before doing any work.

This entry selects a constructor directly from an admitted envelope.
It does not check a previously selected constructor against the input.
The normalized inner plan supplies the ordinary code units. Write-site
arguments follow them for link and elapsed-clock selection only. The
account check and never_wakes inspect the ordinary units alone.

## Admitted plan queries

at_selection_classify_account and at_selection_clock_entries take the
core-plan bytecode projection, its name bytes and the original code.
For classification also pass two u32 words per fetch (the start and
length of its header range), and two per fetch part (name and value
string IDs). Only referenced headers count. For clock entries pass
the declaration's argument offset and length pairs separately. The
low three bits represent wall, elapsed and wake. Callers lend these
columns for one call. No query retains an address or changes a plan.

at_selection_origin_facts takes a core-plan word projection and text
bytes, the app ID and collection name, the original order bytes, one
byte per write operation and seven u32 words. Their order is key ID,
authority, served presence, served source ID, second key ID (PLAN_NONE
if absent), field pointer count and paging presence. They are borrowed
from one admitted collection. The low seven bits report mapped fields,
a composite key, served order, projected order, paging, notebook write
stamps and served presence. PLAN_NONE is an invalid loan or allocation
failure. The adapter supplies no decoded order, account or stamp decision.

at_selection_typed_links takes the original link columns and both
string views. The core-plan projection supplies ordinary units. Lend
write arguments as separate offset/length pairs. K includes them only
for a collection. It looks up account sources and credentialed headers
only if a request link is required. On success the eleven result words
match at_selection_scan_required_links. A loan shorter than eleven
returns 2 without writing. This entry never asks the caller for an
account decision.

The decoded entry points take their code ranges and account result
from the plan provider. plan_units_each_unit publishes PlanCode rows in
schema order followed by collection arguments. K copies only the
offset and length of each range into the existing scan buffers. The
ordinary prefix alone feeds the wake and account checks.

### Mutation builds

After ./check.sh build, run python3 -B oracle/matrix.py partitions
in this directory with the same AT_WORK to verify the split builds.
The complete sweep does this before mutating each file. The runner
keeps the same comparison object and every vector in every trial.
It rebuilds the changed file and all consumers. A second archive
contains the independent exports. The preflight checks that the two
export sets are disjoint, their union equals the intact archive and
the unmodified pair gives the original answers. The compiler still
sees complete K declarations for every dependency.

### Style callbacks

For an external visitor, start at_selection_style_visit with three
zero cursor words and accepted=false. Status 2 requests one callback
using the same binding, position and string ID as at_selection_style_reads.
Pass back the callback's Boolean with the unchanged cursor. Return 0
means exhausted and 1 means matched. Return 3 rejects a short loan
or success before the first request. The caller supplies the callback
and K decides whether to request another operand.

After the native matrix is compiled, run python3 -B oracle/visitor_seeds.py
to check all three changes against the full library.

### Published link names and origin arguments

For required_rows, at_selection_link_keys takes strictly increasing
declaration IDs in 0 through 12. It returns a byte count and publishes
one exclusive end per key. Concatenate without separators. Discard both
loans on PLAN_NONE, which indicates invalid ordinal order, unknown
ordinals or short storage. An empty list is valid and returns zero.

For OriginCollection::constructor and features, pass the full result
of at_selection_origin_recipe to at_selection_origin_arguments. Zero
means invalid. A negative answer gives the required byte count negated.
Neither failure edits the loan. A positive answer counts the constructor
and zero or two NUL-separated argument fields with no trailing NUL.
The caller owns both buffers. The Rust adapter interns the returned
bytes to satisfy the original static reference lifetimes.

### Typed code ranges

at_selection_code_pairs takes a row count for each code-bearing table
in schema order and a flat loan of offset and length pairs in row order.
Those tables are slots, derives, args, actions, timers, sequences,
regions, surface_args, bindings, route_guards and resource_pages.
K reads the schema tags, builds temporary plan rows and calls the same
plan_each_code as the decoded input path. The result counts u32 words
in table, field, row order. PLAN_NONE means short output or malformed
columns. The caller retains the input and output loans. The temporary
cells, descriptors and range arena end with the call.

### Clock and style spellings

at_selection_opener_text takes a code from at_selection_opener and a
writable byte loan. at_selection_style_label takes a schema bit or the
sparse pan, height drag or transform drag ID, one writable word and a
byte loan. It returns the dense slot in the word. In both functions zero
rejects an unknown ID or missing slot, a negative length requests more
space and a positive length publishes exact UTF-8 bytes without a
terminator. Discard unpublished bytes. The adapter interns only K output
and compares every later call with its stored bytes.
