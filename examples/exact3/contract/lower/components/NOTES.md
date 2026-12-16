# Component group

Use sources.txt after foundation, expressions, transforms and styles. All tables and scratch
belong to one generation. See README.md for the layouts and publication
rules. The adapter exposes install(lower) where lower is the staged src
directory. It uses cl_ffi::ffi for the generated bindings.

## For the lead

### Scope component lookup and inference for components.rs

The component_lookup provider now supplies the declaration frame,
synthetic name visibility, action child frames and scoped result lookup.
component_scope.lsrk uses the shared checked and inferred records.
The action and expanded style paths consume those frames. No new
fields are needed for declaration lookup.

For computed misses please expose the checked expression producer
keyed by generation, expanded visit and lexical frame. It must distinguish
absence from failure and retain the type table with ordered edges.
Two occurrences at the same span can require different answers.
Collection placement and type depth or nested option checks must refer
to the same Shapes generation. The Rust checker supplies these facts
today. A finished K consumer also needs component identity, action
captures, paginated resource indices and collection read sites with the
scope used for expression, action and style calls. The scratch copy
of contract/types exposes this private metadata to native consumers
through oracle/adapter/scope_metadata.rs. It builds no name map.

Selective expansion and the live Plan and site ownership requests
below still block promotion of the 1,455-line file.

### Checked names and shapes for components.rs

file_names.lsrk builds the shared ClComponentName arena once for the
successful checked order. It resolves package prefixes independently
from exact exports and returns anatomy flags, declaration ordinals and
contextual spellings. The adapter retains the returned spelling with
each prepared definition. The anatomy lane owns platform and export
checks. Entry would need to lend one canonical spelling table and
ClComponentName arena across anatomy and declaration to share that
allocation. The native entry supplies separate calls.

shape_runs.lsrk uses cl_shape_classes on canonical ct_ty_intern IDs
within one checked generation. Ordered children, enum spellings,
action arities and carriers are part of those IDs. Keep the type
table and its edges in one lease when supplying compound expressions.
Typing, selective expansion, checked bodies and live Plan and site
writes still need the producers below. No new fields are needed on
ClComponentName or the type equality interface.

### Plan, Design and Folding for components.rs

The lint consumer receives the checked FormaDesign and FormaFolding
as table loans. K requests the answer once and caches absence or a
checked projection, including tuple order and last family spelling.
The shared design motion fold cannot substitute for lint_folding.
The latter selects an inline theme first and adds filtered parameters
and stand-in profiles before checking. Please expose that checked
selection, including package aliases, the checked CSS values and the
live lint_scope_folded binder. The materializer writes supplied answers
and does not compute those values. The parent join also needs its
Forma input modules before direct full-file materialization is possible.

The Plan row consumer stages PlanComponentDefsRow, PlanArgsRow and
PlanComponentUsesRow and a use link with the original span and end.
Entry still needs to lend live string, type, arm, slot and action
stores and the single mutable sites lease through declaration, delayed
body and slot fills. The current CLI lease maps one use at a time.
Please include plan_builder_component_def, component_def_frame,
component_use, component_use_frame and component_slot with their
plan_builder_ prefixes in the parent's builder_sources roots. That
join currently selects code and bindings only. The published typed
tables are usable here but cannot append to a Rust Builder's private
interning maps. The host bridges returned rows into the live builder.

The shared SVG visitor now supplies constant children and hoisting.
The adapter borrows the graphics group's projection and materializer.
A specialized body sets its definition and instance on the SVG loan,
suspends the outer owner set and restores it before propagating errors.
Selective expansion and the live checked visitor remain outstanding.

### Shape classes for components_frames.rs

Root slot, action, resource and mutation projection now consumes
the first equal signature from cl_shape_classes. The empty action
signature, wildcard action and known empty action are distinct. Each
run uses one type generation, including the canonical spellings of
nested enum members and nominal types. This covers equality within
a projection. Entry still owns the checked payload loan and installs
the returned indices on its live Types value.

### Frame provider handoff

For components_frames.rs, families.lsrk applies cl_filter_class to
raw file attributes, cl_measures_find to family tokens and
cl_font_store_find to folded declaration keys. File face ordinals
are local to this pre-bind query. There is no Plan stack yet.
The named arm suppresses every attribute with an explicit name.
When the node has font-family the class is never queried.

The styles group still needs to supply a conditional class merge
that constructs Attr and Expr results for both arms. The fonts and
theme producers must return literal family leaves after constant
folding, CSS list parsing and generic-member classification. A lookup
table cannot derive those leaves. Please expose checked action
signatures and visits for each handler and scoped attribute, including
attribute_values, is_handler and action effects. The live adapter can
query inferred values for prop arguments and curried parameters with
a signature, but has no complete producer lease associating all such
visits with the original file, expansion, scope and site table.
The type projection keeps full constructor loans until K returns the
ordered equality classes. No object address supplies identity.

### Equality and sealed expansions for sharing.rs

equality_calls.lsrk uses ClEquality and cl_equality_begin, reply and
finish with a single immutable native expansion. K selects each
comparison, assigns representatives and chooses insertions. The
host supplies the complete contract_syntax::Expr result for the two
requested thunks. The live read path also needs the expression at
the use site, including nested spans. One document and revision are
local to this call. No comparison carries over to a second expansion.

To use cl_thunk_index without the native syntax callback, supply the
sealed CsExpandedView, original CsAstLease and its entry, cell, text,
range and edge buffers for the selected expansion. Preserve every
CsThunkView.expr and owner, including substitutions, slots and lifted
declarations. The native Expanded only provides Expr values. Its
Span coordinates omit the occurrence and the declaration span may
differ from the expression span. Reconstructing a synthetic syntax
document would lose that distinction. The lead's published callback
path supports this native case. No ClEquality change is needed.

### Sharing scope and builder loans

For sharing.rs, scope_reads.lsrk now resolves each occurrence in the
reader and owner via ct_scope_resolve. A region chain with empty levels
preserves Item, Index and Bound distances. cl_walk_step and
cl_locals_find suppress expression-local binders before the existing
region cut. The Rust Scope exposes lookup and region_depth only.
Please expose the original scope directory, frame parents and binding
ranges for both reader and owner, including active arm scopes. Until
then the live loan must obtain a terminal binding per distinct spelling.

subjects.lsrk uses cl_checked_emit and cl_admit_pending on the active
region for supported leaves. PlanText, links and code are private to
this checked job. The adapter translates the admitted bytes to Asm
and verifies the resulting Rust range. Please expose the same mutable
Plan builder, intern buckets, site lease and checked region through
the entry and expression visits so this range can directly name the
live Plan. Builder::code cannot accept a borrowed code range today.

publication_calls.lsrk uses cl_publication_region and cl_publication_reply
through the last service, then returns the arm handles. It also uses
cl_publication_thunk for enter, cancel, commit and hit. Each thunk
owns one result slot, including the derive, type, body and optional
site handles. The host lends checked Ty values by ordinal. plan_rows
uses plan_frame_cut from Plan code via base.txt. The live provider
still needs to assign Plan region, arm, derive and site handles under
one builder, install typed arm scopes, save route bindings and perform
origin-window association. Unit replies refer to effects inside that
private provider. A publication receipt cannot construct the scoped
expression, apply substitution or compile the thunk body.

### Checked producer handoff

For components.rs, providers.lsrk takes a list-preserving preorder loan
of the original component. It uses cl_view_find and cl_view_next with
the component child of cl_walk_open, cl_locals_find and nested checked
regions. The Each list sees its outer frame and its key sees the body
frame, including for an empty body. Name-only analysis has a private
root with a single Unknown type loan. The syntax producer still lends
scoped_operands, scoped_child_lists and attribute_values. The frame
stack here is for the read projection. Entry must supply persistent
checked component bindings and the builder's complete generation to
lower the bodies. The shared records do not implement selective
expansion, declaration installation or transaction publication.

The message store preserves the original Rust Span by ordinal across
diagnostic formatting. Rust keeps expression_id crate-private. The
original Span loan must stay live until syntax supplies the source
occurrence. documents.lsrk reads both full published CsAstLease files
and isolated expression or attribute fragments. The live adapter has
typed Rust objects, with no public six-buffer document export for
arbitrary expanded expressions. It supplies actual leaf fragments and
retains the foreign traversal for composite syntax. The full-file path
runs against the lead's original duplicate-attribute fixture.

checked_types.lsrk canonicalizes nested types and queries
cl_facts_coercion for the compiled value and the checked argument.
Each check borrows one scoped result and the two producer identities.
Both valid carrier codes retain the original component body as in
the pinned builder. A shared lease with every inference, action
signature, origin and builder assignment still needs the checked
producer. The earlier aggregate issue involving controls was
addressed in the parent manifest at 03cc742837.


### Published services

For components.rs, visits.lsrk imports ClOccurrence and ClExpansionOwner.
K resolves operand binders during each specialized view and derive walk
and indexes repeated places before choosing definitions. Each call owns
one private generation. The index still needs a checked equivalent of
contract_syntax::inline::expand_selective_sites that returns expanded
bodies, body_instances, instance parents, original owners and thunks for
the selected sites. A place index cannot produce these syntax trees.
Entry also needs the per-definition mapping set and Plan transaction
described below to persist the specialized body across builder calls.

For sharing.rs, thunks.lsrk uses ClOccurrence and ClExpansionOwner
twice, first requesting syntax equality within an instance, span and
owner, then selecting insertions from those equality classes. subjects.lsrk
uses cl_checked_emit for checked literal and reference region subjects
under the supplied locals and cl_admit_pending in the checked job. The missing service is a checked expression visitor
that emits postorder nodes with resolved handles, shared-expression
substitution and inline fn budget for arbitrary subjects and lazy
thunks. Also needed are origin-window projection and publication
of arms, regions and
derives into the live builder. The standalone adapter translates the
K bytes via Plan instructions because Builder::code accepts only Asm.

For components_frames.rs, class_rows.lsrk resolves the one-based
file style handle through cl_classes_find and enumerates part 1 with
cl_classes_attr. The file provider here is the raw last declaration,
so it keeps every ordinal. The frame read set uses ClOccurrence plus
ClExpansionOwner to coalesce identical name reads at a span within
each origin. The missing providers are the checked attribute_values
walk and handler classification, class::rows conditional expansion
and fonts::font_uses for literal folding and family list parsing. A source and attribute index alone cannot
produce the conditional Attr values or interpret font stacks.

No frozen record change requested. Entry must keep the checked type and
syntax generations alive for each request. Supply selective expansion,
conditional class rows and parsed family members, scope and expression equality,
and the Plan and site builder for the same generation. Keep declaration
and body publication private until the builder succeeds. The expression
group's general checked visitor is still partial. Its postorder code
path alone cannot lower an arbitrary shared expression. The standalone adapter calls cl_styles_fold mode 3 through the
same graph and link projection as styles. It also consumes the transforms
accessibility walk and cl_expr_overrides. Keep the shared helpers only
once in a joined build. The caller must retain occurrence IDs through
the last requested body and discard all staged results on failure.
For the live declaration swap, entry needs a mapping set tied to the
reserved component definition, including its scope, slot and action
names and their borrowed type rows. The Rust adapter still holds that
set across visits. No K store of the corresponding live builder handles
is available here.

### Update 6

The compiled directory now imports ClCompiledDef and ClRange from the
frozen file. Keep the fields as published. The group installer retains
a read-only component-view iterator for class.rs and the styles overlay.
A mapping handle is absent during in_declaration. Its payload must stay
in the same entry generation as the builder. The syntax producer still
needs to expose the body_instances of each successful selective pass
and the ordered diagnostics of a failed one. See repro/components.lsrk.

The sharing registry needs the current checked scope and syntax reader
for each CsThunk.expr, with an expression compiler
for that owner. Frame checks need a checked CsComponent view walk with
inline::attribute_values and class and font queries. The frame adapter
loans type constructors and ordered children. Use the checked type IDs and
cl_shape_classes within the same generation. These three
requests affect 1,455, 806 and 772 lines respectively, each counted once.

### Parent join on 549c1a092f

oracle/groups.py::assemble rejects groups/vendor/color/common.lsrk
against warnings_content/vendor/color/common.lsrk. The former has a
COLOR_RIGHT_TIE branch for NaN inputs at line 97 absent in the latter.
Please align those vendor snapshots in the owning groups before the
next aggregate run. The components group imports neither copy.

### Parent join on 6c8b588dd5

The parent assemble step rejects controls/vendor/color/common.lsrk.
Its hash starts with 7b1893e2919f and matches the reviewed group copy
groups/vendor/color/common.lsrk. The canonical copy starts with
d123af911ed8. Please review the controls aliases or refresh its vendor
snapshot. The standalone group uses no color copy.

The components sources at e29380213c also build in the lead's combined
library at 0d7ce79bf2, which includes the expansion service. That
separate scratch build used 458 paths and passed the release Lean build.

### Parent join at 03cc742837

The aggregate with the new components, sharing and frame consumers
built as a release static library with Lean. The parent joined 559
paths and resolved the previous color alias differences.

### Parent join at aa4e82d684

The combined library with these components consumers and the vendored
Plan unsettled module built with 595 source paths. The release build
reported 33,131 Lean approvals in 52,585 sites.


### Parent join on 9103dc16d5

The 639-path source from oracle/groups.py::assemble fails with LSR0102
in collections/session.lsrk and collections/metrics.lsrk. The former
needs plan_builder_empty, plan_builder_new and plan_bindings_of from
vendor/plan/shared/builder and tables. The latter needs ks_scale_lookup,
ks_style_value_new, ks_style_value_set and ks_style_validate from
vendor/kernel/style/linked. Please stage those reachable declarations
in the parent. Account for svg_trim, ks_scale_evaluate and ks_shadow_link
when joining the linked kernel source. The components group defines
none of these symbols.

A scratch-only diagnostic joined the missing reachable definitions
and used private names for those three differing helpers in the linked
module. That release build passed with 37,364 approvals of 59,368
sites. This does not change the parent recipe or its failed result.

### Parent join on 6af607bf61

The current 720-path join resolves both builder functions. Five LSR0102
names remain in collections. Please include plan_bindings_of from
vendor/plan/shared/tables and ks_scale_lookup, ks_style_value_new,
ks_style_value_set and ks_style_validate from vendor/kernel/style/linked.
The linked closure now differs at ks_fx_begin, ks_fx_paint, svg_trim,
ks_scale_evaluate and ks_shadow_link. A scratch join that included
the missing declarations and gave the five differing helpers private
names built with 43,773 approvals in 71,266 Lean sites. No change was
made to the parent.
