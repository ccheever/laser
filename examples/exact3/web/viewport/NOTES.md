# Viewport integration

## For the lead

The shared Code tables and active decoder now drive the row gate
sequence and the handler, timer and mutation refresh checks. Direct
action reads use plan_code_iter. The recursive walk would also follow
LoadDerive and resource bodies, which viewport_refresh_action never
does. The plan view lacks timer action IDs, mutation then IDs, explicit
refresh IDs and platform source flags. We lend those columns separately.
For viewport_rows.rs the missing interfaces are the expression owner's
printer for a packed gate span in the live Plan, the baked resource
value printer and a specialization operation on that same mutable Plan
returning the caller's generic result. A code walk supplies none of
those operations.

For viewport_pointer.rs the shared node, binding and baked-arm queries
now feed K visibility. web_view_first_region yields only one child.
We need every child, so K walks all rows, omitting component regions
and children of excluded baked arms. Supply node surface presence,
component-region bits, slot and derive arm owners and derive.unsettled
alongside View. The remaining mutable Plan operation must install
literal expressions, split visible else arms and reassign the owning
arm and derive spans. Style Parts still needs theme-name tracking and
patch application with root-value and paired-shadow checks.

For viewport_list.rs we import web_view_containing_node and web_view_up,
web_view_binding, web_active_resource_inputs and web_active_walk. We
use the windows predicates in selection.lsrk (region policy 2) and
bindings/versions.lsrk for byte ordering, deduplication and navigation.
The shared tables need per-site pitch admission, per-slot owner and
leaf bits, active slot order, derive validation, resource pagination
and live markdown facts for the current root spans. The adapter lends
them separately. For each arm we still need bindings::codes in the live
scope returning ordered child spans and the navigation bit. Also need
derive::call with that scope, scope.values, shapes environment and a
census.view_functions.compute API interning the result on that same
publication. The active walker covers none of these provider calls.

### style-parts at 06dee02a0b (Update 7)

We agree with LEAD-NOTES: shared/style_parts.lsrk frees nothing in
viewport_pointer.rs, and this group does not import it. The Rust never
builds, reads or splits `Parts`. Lines 285–301 are the remaining style
Rust. For each written Style binding they call `render` three times, once
per derive sample (fine, coarse, none). The consumer is
web_viewport_pointer_emit op 21 in pointer.lsrk, which already receives
the three declaration texts. These four operations are missing:

1. **Patch.** `exact_plan_kernel_helpers::bridge::set_binding_style(&mut
   StyleProps, &binding, &Value, plan)` run under
   `exact_kernel_style::style::theme::recorded`. Requested K form:
   `web_style_patch(view: WebPlan, binding: u32, value: Slice[u8], edit
   patch: Slice[u8]) -> i64`. `value` uses exact-plan's canonical
   encoding (the same one as `web_expr_constant`). The result is the patch
   length, or a negative number when `set_binding_style` returns Err. The
   number of recorded theme names must come back with it, for example as
   `edit themed: Slice[u32]` with one word. The patch must hold the
   binding's StyleId and its `RowValue`. Owners are exact-plan-kernel-helpers
   and exact-kernel-style. No K port of either has landed.
2. **root_value over the patch.** styles' `web_styles_root(id, percent,
   reads)` exists. Its arguments come from `Dimension::has_percent` and
   from `LengthReads::of` over a Compare's CSS. Needed: a K function
   that derives them from the patch bytes in (1), or
   `web_styles_root_value(patch) -> bool`.
3. **paired_shadow over the patch.** `web_styles_paired(colors)` exists
   over pre-classified paint tags. Needed: `web_styles_paired_shadow(patch)
   -> bool`, which reads StyleId::BoxShadow's RowValue from the patch.
4. **declaration over the patch.** `styles::declaration(&StyleProps, id,
   &web::plan::Plan) -> Result<String,String>`. styles has
   `web_styles_print` and `web_styles_value` over unpacked (kind, x, y,
   text) words, and they read `plan.facts.motion.enabled()` and
   `motion_style_declaration` for transforms. Needed: `web_styles_declaration(patch,
   id: u32, motion: bool, edit dst: Slice[u8]) -> i64`, or the unpacking
   rule from patch to those words, so that viewport can make the call itself.

Once (1)–(4) exist, viewport moves `render` into K: it refuses a nonzero
theme count, root_value, paired_shadow, a missing trailing `;` and an
interior `;`, and it strips the suffix. The row still also needs the
mutable Plan operation in the paragraph above, which installs literal
expressions, splits visible else arms and reassigns arm and derive
spans. That operation belongs to the exact-plan owner, not to styles.

## Assembly

WebViewport can retain the field mask and
indices into the publication owner's row and sheet tables. The group's
order file is authoritative. Import WebSpan from types.lsrk, keep one copy
of the base 007 modules, and resolve web_escape_inline_script from sanitize.
The analysis and evaluation orders in vendor are separate libraries for
the Cargo experiment. Do not append them to the web module.

Stage peers with oracle/stage.py in a build directory. Keep the shared
view and walk separate from the viewport join and import through
peers.lsrk. The active reader needs its local base UTF-8 functions and
the version sort needs a local base_compare to pass as a function.
The staging step removes private base exports and exposes the existing
active index function for slot lookup. The frozen windows predicates
are private imports in the viewport library.

The integrated publisher still needs the bindings owner's ordered child
codes and pane bit per arm, the shapes input renderer, census interning,
expression and time code, and projection's style patch and declaration.
Several producers have
K slices, including the timer group's wall_time.lsrk. The Rust bridge
supplies the live inputs and applies returned deltas in the experiment. Keep it out of a K-only
publication path until those owners can supply the same inputs. Preserve
the order of the two region calls around census interning. Restore row
declarations after a successful specialization only. Apply visibility
and bake deltas to the same private plan generation in that order.

## Calling convention

Enter through web_viewport_emit. It validates the two UTF-8 buffers before
dispatching to the joined implementations, including the PLAN entry points
web_viewport_list_emit and web_viewport_pointer_emit. All scalar flags are
packed from bit 0 upward. For a nonnegative byte count, status[0] is 0 for
bytes or 5 for a domain diagnostic. Discard the private buffer on a negative
count. Grow it on -1, reject malformed UTF-8 on -2 and invalid tags on -3.
A hook replacement may briefly use more bytes than the final program.

| Operation | Inputs and output |
|---|---|
| 0 | development, startup, enabled, split transaction select adoption text |
| 1 and 2 | development, route split, flat scope and region ID select computation then call |
| 3 | development, flat view, containment, enabled and retirement text select DOM hooks |
| 4 | development, platform, enabled, window and retirement text preserve rows |
| 5 | drawings in bit 0 and enabled in bit 3 select transaction hooks |
| 6 and 7 | top predicate and stable cursor literals |
| 8 and 9 | topology field tag and optional value expression select read or validation |
| 10 to 12 | mask and callback select install, close or refresh |
| 13 | one comparison, input expression and constant bytes |
| 14 | mask with document in bit 10, whole-read mask and comparisons give the paint guard |
| 15 and 16 | declaration flags, source kind, field descriptors and decisions give admission or row |
| 17 and 18 | lifecycle flags, read mask, runtime and clock and pointer fragments give wire or helpers |
| 19 | pointer read, declaration and three selected keyword bits give subscriber |
| 20 | hide mask and site give visibility CSS |
| 21 | site, fine text, coarse length and concatenated coarse and none text give style CSS |

Comparison records hold six u32 words for field, operator, constant kind,
two payload words and the truth mask. Numbers use low then high IEEE bits.
Strings borrow a byte offset and length. A row header holds field count,
global, local and whole masks and gate length, then four words per field
for tag, type, name offset and byte count. The remaining words are comparisons.
See oracle/adapter for the positional flags for wire and admission.

## Evidence boundary

Every reached differential writer compares bytes or a diagnostic before
returning. All 194 copy publications and all 13 viewport cases run through
the bypass when the explicit control test is included. The byte ceiling is
still a failure. For the repeated fixture, compare both pages to the control
and replay all six ordered writer calls separately on each test backend. The missing browser package blocks the end-to-end comparison.
The retained byte corpus is a selection, and the mutation sample is bounded.
Shipping Rust stays until the integrated tests and performance gate pass.

## Paint input selection

The projection owner supplies optional painted reads. Call
web_viewport_paint_source first. Request 0 immediately emits the embedded
mount refusal, 1 uses analysis of the plan and 2 borrows the painted set.
For each field web_viewport_query returns 0 for skip, 1 for comparisons
and 2 for media. The bridge transfers analysis replies into the six-word
records used by the writer. It converts the external Rust Reads through
its public accessors because its fields are private.

## Region requests

web_viewport_region_action returns 0 to preserve the input, 1 to emit an
inline function or 2 to request an interned name from the census. The
native bypass now supplies ordered dependency values and scope names to
the shapes group's operation 54. Window selection, enabled and retained
are checked against the original entry points during capture.

## Row continuation

The publication owner lends resource columns to web_viewport_snapshot
before specialization and passes the resulting store to web_viewport_resume
with the specialization status. Each six-word record has a name, two
offset and length pairs and a reader bit. The last original declaration
wins even if specialization reorders or duplicates the resources. An
unsuccessful specialization returns without writes. The snapshot stays
private to a single attempt. The adapter copies the changed columns back
into the borrowed plan. web_viewport_refresh checks action instruction
pairs and web_viewport_row_request selects local, wall or projected work.
The native bypass links the timers group's wall-time K and adapter.

On resumption, K builds a linear probing table in a local arena. Growth
failure falls back to the reverse scan with the same last-name semantics.
web_viewport_gate requests the next expression and says whether to keep
its text. The host must return a failure even for a later expression.

## Pointer resource replies

An evaluator resource request now supplies its declaration arity, field
index and sample ordinal to web_viewport_resource. The returned bytes are
a complete evaluator record. Reuse the reply storage only after ce_drive
has consumed it. web_viewport_visibility reads the shared node, region, binding
and arm tables directly. A Prop Id or a nonliteral unlowered binding
precludes mounting. The private predicate tests still exercise the
older web_viewport_passive entry with preclassified binding bytes.

The bypass lends web_viewport_choices three encoded scalar replies per
derive in declaration order, or three empty slices for an unavailable
derive. Zero the initial end offset and presence bytes. Lend 3n+1 offsets,
n presence bytes and a growable payload. K validates the three replies
before appending. web_viewport_choice returns a half-open range in that
payload for a derive and sample. Finish using that range before growing
the payload. Discard the store at the end of lowering.

## For bindings

Use `web_viewport_enabled(platforms:,regions:)` as the viewport list bit in
scope_runtime. Pass the platform predicate for the current plan and the
ordered flag bytes described above. For example, an Each with no window
has byte 1, a windowed Each has byte 3. With platforms true, only the
first enables the list. WebPlan itself contains six handles. The owner
should compute the bit once on that generation and supply it to bindings.
No second plan scan is needed in scope_runtime.

## Wide fields and release order

An input of at least 1 MiB or 65,536 comparison rows selects the
segmented topology writer. Small calls still use web_viewport_emit.
For op 14 lend six-word records to web_viewport_groups in blocks.
Preserve the two aggregate words across blocks, then ask
web_viewport_guard_draft for the script. Byte 2 in the draft precedes
two ASCII digits, the field and input index. For each requested group
stream the original records in order to web_viewport_term. A mismatched
field produces no bytes. Op 13 uses field u32::MAX for a single term.

A zero byte in a draft refers to the input. Byte 1 refers to the
interior of a quoted string. Only drafts contain these instructions.
Keep full host offsets alongside string spans, cut at UTF-8 boundaries
and pass consecutive pieces to web_viewport_part. Reset sanitizer state
at each new string and retain it between pieces. Never interpret data
returned for a piece as another draft. The writer uses a 64 KiB input
chunk and two 393,218-byte scratch buffers at that chunk size. Rust
owns the final String and the six-word descriptor storage.

The pointer transformation lends plan.code plus packed Code spans for
every each_code occurrence and every derive body. The availability
array and two output slices have one entry per derive. K counts calls,
traverses derives from the last row to the first and discounts the
outgoing calls of each selected row. Apply successful replacements in
that same order. Rust still constructs literals and updates the live
Plan. The additional host arrays cost eight bytes per code occurrence
and eighteen bytes per derive before Vec capacity and allocator costs.

## For the lead, round 2

At aa4e82d684 the group join reports nine conflicting route declarations
between bindings and routing, plus web_split_stack in history and split.
See oracle/audit/round2/conflicts.json. The twelve groups in subset.json
verify together. The viewport adapter now reads shapes and timers from
the checkout. It uses web_shapes_json, the plan view and the wide
wall-time entry through the owners' bridges. No shared type change is
needed for those calls.
