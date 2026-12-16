## For the lead

### Audit follow-up on 31a620780c

Window and lazy selection now share web_active_walk for transitive
item, index and capture queries. The standalone ABI joins the frame
walk in resources/heading.lsrk and plan_code_project from
sources/vendor/plan/code/page.lsrk. No change to types is required.
The test drivers use these same peer implementations.

For list_window_lazy.rs the remaining host queries are route_arm
(including an unmatched route guard), is_component_region and the baked
arm map. Supply these alongside slot owner ordinals in the plan view.
The Rust pitch cache caller still orders the shell and pitch requests.
The group no longer requests a typed page view or navigation decision
from Rust. Form, drawing and world predicates are unnecessary on the
recyclable node types. For list_window.rs the old request for
active-access sets is also resolved. CSS dimensions and route panes
remain. The grouped and drag providers listed below are unchanged.

At 85642efddd the GROUPS.tsv assembly reports nine rt declarations from
bindings versus routing, and web_split_stack in split versus history.
Neither side of these conflicts is in windows. Excluding bindings, its
viewport consumer and split left 39 groups with 696 sources. Both
targets passed the Lean certification gate with 44,825 approvals
out of 63,943 sites and zero entry diagnostics. This result covers
only that subset.

### Previous agreements

The 17:45 CET decision is implemented. WebWindowItems and
WebWindowRuntime import unchanged with WebWindow and WebWindowSelection.
Use web_window_items(window, mask, margin, item_only) for the additional
row flags and web_window_runtime_fields(window, mask, margin) for the
selection extension. Both preserve the supplied handles. Key both rows
to the same window within the caller's generation. Zero margin means
absent. Page options are absent, false and true at 0, 1 and 2. First
and last row refer to start and end. The adapter uses one borrowed
margin at a time and keeps pitch and port as raw f64 bits.

The vendor refresh requested after 47c72920b is implemented. Please
lift the windows hold. The group now uses the same color/types.lsrk,
color/platform.lsrk, color/common.lsrk, color/parse.lsrk and num/utf8.lsrk
as edits. The new color code also takes the upstream num/js.lsrk.
All color and num K files in this group match their upstream modules.

At b6a8643bd7 the 39-group join including windows verified on native64
and wasm32 with Lean. Use oracle.join.assemble with GROUPS.tsv order,
omitting styles, modules and css. The latter imports styles/escape.lsrk,
so dropping styles alone brings it back through the peer resolver.
The full 42-group build still reports conflicts with styles' motion
declarations. No independent windows conflict remains. The web types
file still imports separately from the joined motion types.
The six-group join (embed, facts, sanitize, lower, expressions and
windows) had already checked on the previous vendor set.

Windows uses web_plan_children_index and web_plan_children from facts
and plan_code_decode in the same compilation unit. It needs a borrowed
slot and guard view, constant and finite alternatives for each binding
code and scope, and a plan-owned cache for the window and drag rows.
See index.lsrk, pitch.lsrk, lazy.lsrk, height_drag.lsrk and grouped.lsrk
for current wire layouts. Each invocation currently gets one immutable
plan generation with u32::MAX as the absent raw plan index in index.lsrk.

## Update 6 check against 549c1a092f

All 42 groups now assemble. Both targets fail verification on an
images import. nodes/bytes.lsrk imports web_assets_url_for from
images.lsrk. Staging picks images/vendor/contract/lower/assets/images.lsrk
which calls cl_text and cl_same. The desired definition is in
images/paths.lsrk. Please resolve the module alias in the shared
assembler or have nodes use the corresponding staged source.

I verified the combined module containing windows with Lean on
native64 and wasm32. Use GROUPS.tsv order excluding styles, css,
modules, history, nodes and projection. The peer resolver reintroduces
history, giving 37 groups and 571 source entries. Each target has
36,422 approved sites of 52,545. The larger selection without nodes
still needs webnodes.lsrk for projection. A separate six-group probe
now needs edits for web_part_rule and web_edits_part. The exact
diagnostics are in oracle/failures/join.json.

WindowIndex and the scratch plan hold destinations for K-owned
WebWindowsLink, WebWindowsEntry, WebWindowsTarget and WebWindowsWord
rows. No changes to the shared records are requested. The outstanding
provider requests are scoped typed style values, display and transition
alternatives and the typed page view and its captured reads.

### Shared plan view against 03cc742837

Windows now imports shared/plan_view.lsrk by name and links the lead's
shared/adapter/plan_view.rs by path. There are no local declarations of
the shared view. The standalone assembler reads shared/order's plan_view
source directly, just as it reads facts/plan.lsrk. A sibling symlink
was refused by the K loader. In the combined build the lead resolves
the import.

list_window.rs now receives typed view rows for its parent links, child
index, handler remapping, action arity, style tags, margin, descendant
properties and reach summary. The view lacks the owner, unsettled and
type columns for plan_is_literal, so the adapter lends the five-word
derive rows defined by plan/code. It also lacks resolved CSS dimensions,
active item/index access at an expression depth and route pane membership.
WindowIndex receives component flags, baked arm ordinals and route-input
ids separately, as in facts. These other owners still prevent completion.

grouped.rs consumes the view's raw ordinals and literal strings. K
queries containing nodes and separator properties and builds the
ordered adjacency program. The shared view has no lowered expression
values. In particular props::literal first lowers an expression, so
web_view_literal alone cannot replace it for nonliteral image sources.
The row needs web_expr_constant and web_expr_finite with scope and
the lowered string result, plus projected style and census facts.

list_window_lazy.rs now uses shared handler events, binding queries
and the view's arm and region columns. The missing facts are the page
view for a subject, the four scoped active-access sets, slot owners
and the form, drawing and world admission bits. Slot owners are
currently a separate one-based slice. The shared Code struct gives
initializers but does not expose a slot's owning arm.

height_drag.rs imports web_view_up, web_view_binding, web_view_literal,
web_view_handler and web_view_baked_arm. It needs scoped finite CSS
values, active inclusion and length liveness, gesture facts, projected
style names and easing text. These are outside the shared view. The
adapter still constructs a ranged diagnostic using provenance.

### Verification on the shared plan view

At 03cc742837 with windows at ed6e3fbcc8, oracle.join.assemble accepted
all 42 directories in GROUPS.tsv and added shared as a peer. The
691-source unit verified with Lean on both targets, 43,842 approvals
of 63,098 checks. This resolves the images import failure recorded
above. The separate web/motion crate is outside that selection. The lead
confirmed at aa4e82d684 that no group remains held.
The windows color and num vendor hold no longer applies.
