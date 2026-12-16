# Stable K services from contract-lower

## Consumer requests

| Crate | Operation | File to vendor and call |
|---|---|---|
| contract/cli | Plan lowering | [shared/cli_result.lsrk](shared/cli_result.lsrk) with [cli_plan](shared/cli_plan.lsrk) and [cli_app](shared/cli_app.lsrk). At phase 13 use cl_cli_build_begin for apps, wrappers, assertions or route pages. Complete the checked operations, admit and encode the builder, then call cl_cli_build_publish. It sends cl_cli_plan_reply through cl_cli_app_reply. Read the byte range with cl_cli_result_find. |
| contract/cli | Sites | [shared/cli_sites.lsrk](shared/cli_sites.lsrk) with sites_ops and document. Begin the mapped lease with cl_cli_sites_begin. Use cl_cli_sites_node, cl_cli_sites_style and cl_cli_sites_link for source identifiers, provenance and folded tokens (link kind 10). cl_cli_build_publish seals it. Use cl_cli_sites_find and cl_cli_sites_lookup on that generation and plan. |
| session | Forma role vocabulary | Vendor [shared/forma_roles.lsrk](shared/forma_roles.lsrk) alone. Use cl_forma_role_bytes with forma_edit_names and forma_edit_resolve. Retain the completed index with ClFormaRoleIndex. |
| semantics/difftest | AttrTarget | Vendor [shared/edit_tags.lsrk](shared/edit_tags.lsrk), types.lsrk and the generated edit_ops.lsrk. Use cl_edit_attr, cl_edit_handler, cl_edit_style, cl_edit_tag and cl_edit_descriptor. |

See [phase 13](#phase-13-with-a-checked-file-and-a-private-plan-builder)
for the sibling modules and body requests. The caller supplies live
declarations, lowered bodies and source spans. A completed plan and
its mapped lease must share a generation. Do not send a second reply
after publication.

### Session role table and snapshot

Import ClFormaRoleIndex, cl_forma_role_size, cl_forma_role_bytes,
cl_forma_role_open, cl_forma_role_bind, cl_forma_role_find and
cl_forma_role_drop. Lend cl_forma_role_size() bytes. A short loan
returns 4294967295 without writing. The 750-byte table has 44 entries
in kernel schema order. Each has a one-byte system flag, four-byte
little-endian UTF-8 length and that many name bytes. There is no header
or separator. Keep the initialized prefix with the parse, head buckets
and row storage. Pass these exact role bytes to both Forma operations.

Open one index per live design generation. After forma_edit_names,
bind the result count with the actual row capacity in u32 words and
the nonzero names handle used by SesDesign. Each declaration uses
eight words. Retain the index with the design snapshot. Resolve only
after cl_forma_role_find returns the same nonzero handle, using the
initialized row prefix. On replacement, barrier or release call
cl_forma_role_drop, release the returned owner once, and discard the
index. A stale release returns zero. The session owns the path, the
host and the declaration storage.

### Difftest tag lookup

Run `python3 -B oracle/consumer_services.py DEST` from contract/lower.
Copy the three files edit_tags.lsrk, edit_ops.lsrk and types.lsrk from
DEST as siblings. The generator selects the production tag functions,
including the state-prefix parser and the style catalogue. Import
ClAttrTarget from types.lsrk. cl_edit_attr looks up the original
attribute name. Both tag and payload are 4294967295 on a miss.
A handler has tag 3. cl_edit_handler performs that check directly.
Keep the separate testId condition in the difftest visitor.
cl_edit_style strips a recognized state prefix for the style predicate
passed to the checker. cl_edit_tag looks up an element name. To read
the catalogue bytes, pass a present attribute payload or element tag
ordinal to cl_edit_descriptor with 512 writable bytes. See the
[tag descriptor format](tags/README.md).

## Expression occurrences

Vendor [shared/occurrences.lsrk](shared/occurrences.lsrk) unchanged.
Copy it next to the consumer. Import each record and function you name.
All handles are local to the same lowering generation. The reserved
absent handle is `4294967295`. The two record layouts below are fixed.

| Record | Fields in order |
|---|---|
| `ClOccurrence` | `generation: u64`, then `node, parent, scope, ref_kind, ref_id, type_id, inference, inferred_type, previous: u32` |
| `ClInference` | `generation: u64`, `head: u32` |

The job creates `var rows: Arena[ClOccurrence]=arena_new(0)`. Keep it
private to that generation and invocation. The arena index names a
specific visit. Two visits to one syntax node may have different IDs.
The caller supplies syntax and type handles from the owning crates.
The service retains no Rust references and computes no foreign types.

| Function | Contract |
|---|---|
| `cl_occ_add(edit rows:, generation:, node:, parent:, scope:)` | Append one visit. A present parent must precede it. Returns its ID or the absent handle on stale generation, bad parent or capacity failure. |
| `cl_occ_find(rows:, generation:, scope:, id:)` | Check all three keys before using `rows.at(id)`. A miss returns the absent handle. |
| `cl_occ_resolve(edit rows:, generation:, scope:, id:, kind:, target:, type_id:)` | Install the reference kind, ID and optional type once. A duplicate or miss returns false. |
| `cl_occ_begin(generation:)` | Create the empty inference chain for an outer visit. |
| `cl_occ_infer(edit rows:, edit memo:, scope:, id:, type_id:)` | Fill an entry once. State 0 means unrecorded, 1 means recorded failure (absent type), 2 means inferred (including type ID zero). |
| `cl_occ_clear(edit rows:, edit memo:)` | Clear the chain on either outer exit. Keep resolved references. False signals a broken chain. Discard the private generation on that failure. |

Node, scope, reference kind and reference target must be present. The
arena and chain have a single writer. Pass the same memo to nested
visits. Do not retain an arena loan across a host request. The
[sibling tests](shared/occurrences_test.lsrk) show the direct imports.

## Checked expression bodies

Vendor [shared/typed.lsrk](shared/typed.lsrk) with `occurrences.lsrk`,
`types.lsrk` and the expressions group's production join. The helper
`stage_expressions` in [oracle/shared.py](oracle/shared.py) stages this
join as `expressions.lsrk`. It uses the group's manifests and the
original Plan assembler. See [the consumer](shared/typed_test.lsrk).

`ClTypedBody` holds `generation: u64`, then `scope, occurrence, type_id,
start, length, fragment, code_id: u32` in that order. The job owns the
body arena and the parallel byte arena. Use one pair per generation.
Only expose verified results to the builder.

* `cl_typed_emit` takes the visit arena, generation, scope, occurrence,
  checked type ID, first free local, fragment flag, five-word postorder
  rows and child edges. The visit's node is the row index in this
  projection. Pass mutable scratch, body arena and byte arena. A name
  must match the resolved reference and type. Scope and type must be
  present and locals must fit u16. False selects an entire body with
  Return. True emits one instruction after any operands have been
  emitted by the caller. A successful result indexes the body arena.
  Failure returns the absent handle and publishes no range.
* `cl_typed_find` checks generation, scope, occurrence and body ID.
  Use the returned handle only on a hit. The range identifies exactly
  the new bytes even when another occurrence already emitted code.
* `cl_typed_commit` takes the same keys, mutable bodies and the
  admitted builder code ID. It refuses a fragment, a missing body,
  a stale key or a second commit. The ID must be present.

This service accepts resolved operations supported by `cl_expr_code`
or `cl_expr_fragment`. It depends on the checked producer for type,
string and reference IDs and on the live builder for admission.

## Function names

Vendor [shared/functions.lsrk](shared/functions.lsrk) alongside the
unchanged [base byte map](vendor/base/table.lsrk) as `table.lsrk`.
Use a generation-local arena of `ClFunctionEntry`, an append-only name
pool and a zeroed slice of u64 pairs for the index. The stable entry
layout is `generation: u64`, then `start, length, first_decl, first_body,
last_decl, shared_body: u32`. The two u32 fields of `ClFunctionRef`
are `declaration` and `body`. They are handles into the owner's tables.

* Call `cl_fn_add` once per declaration in source order. The declaration
  and raw body must be present. Supply the rewritten body at the same
  ordinal or the absent handle past the paired prefix. Returns a stable
  index for the exact bytes. Duplicates retain the first raw pair and
  replace only the last paired declaration and rewritten body.
* `cl_fn_find` looks up an exact byte range and returns an entry ID or
  the absent handle. An entry alone does not establish a paired body.
  Use `cl_fn_select` with that ID and source 0 for the file, 1 for the
  lowerer. A missing pair, unknown source, stale generation or invalid
  ID yields two absent handles.
* `cl_fn_index` rebuilds from an existing arena. Use it with a fresh
  buffer of at least two words per distinct name. Keep the old buffer
  until success. A full table refuses a new name without appending a
  row. Rebuild with more space and retry that declaration.

[The consumer tests](shared/functions_test.lsrk) cover collisions,
unpaired tails, duplicate byte ranges and failed rebuilds.

## Ordered binding batches

Use [shared/bindings.lsrk](shared/bindings.lsrk) with Plan's private
records and operations. [stage_bindings](oracle/shared.py) places
`vendor/plan/types.lsrk`, `schema/wire.lsrk`, `schema/rows.lsrk`
and `generated/typed.lsrk` from that same vendor directory before the
service in one module, `bindings.lsrk`. Import `ClBindingBatch`,
`cl_bind_begin`, `cl_bind_push`, `cl_bind_extend` and `cl_bind_read`
from this module. The cursor holds `generation: u64`, then
`first, count: u32`. The job owns the mutable `Arena[u64]` of Plan
cells. Always use the current cursor with its original arena.

* `cl_bind_begin` starts an empty list in the given generation.
* `cl_bind_push` appends one admitted code range. Supply the generation,
  kind (0 property or 1 style), u16 ID, offset, length, written bit and
  cell limit. Use false for implied rows. Plan may relocate the table
  if another batch appended to the arena. Only use the updated cursor.
* `cl_bind_extend` consumes complete five-word rows (kind, ID, offset,
  length, written as 0 or 1). A malformed slice length fails before any
  append. A failing row retains its predecessors. The difference in
  counts gives the accepted prefix.
* `cl_bind_read` reads a batch-relative index into at least five words
  of output. Use the same generation. It returns false for a stale
  generation, missing row or invalid backing range.

`first` is a cell offset. `count` is in rows. The live Plan builder owns
attachment to a node. See [the tests](shared/bindings_test.lsrk) for
interleaved tables, failure and high offsets.

## Theme entries and tuple values

Stage [shared/theme.lsrk](shared/theme.lsrk) with the frozen lower
`types.lsrk` and `vendor/forma/types.lsrk` named `forma_types.lsrk`.
Use the owning modules for `ClThemeEntry` and `FormaKind`.
`ClThemeStore` has `generation: u64`, then `entries, words, modes: u32`.
Keep it with one job's private `Arena[ClThemeEntry]` and `Arena[u32]`.
Use a common intern pool for names, roles and values.

Import `ClPool`, `cl_pool_begin`, `cl_pool_add`, `cl_pool_find` and
`cl_pool_text` from [pool.lsrk](shared/pool.lsrk). Stage base
[checksum](vendor/base/checksum.lsrk) and [text](vendor/base/text.lsrk)
as siblings. Start one pool with the job generation and two empty
arenas, bytes of type `Arena[u8]` and spans of type `Arena[u32]`.
Keep both private. Pass the same header and arenas throughout the job.

* Add each string before publishing its ID. Empty strings are valid.
  Equal UTF-8 bytes get one zero-based ID. Failed additions return
  4294967295 and leave all existing strings intact.
* Find takes a byte slice and returns its ID or 4294967295 on a miss.
  The lookup checks all bytes even for equal hashes. Pass a present
  ID to text to copy the value and return its byte length. A short
  destination receives no writes and the return is 4294967295.
* The [theme consumer](shared/pool_test.lsrk) resolves an alias,
  checks for a mode-dependent value and copies a constant. Keep IDs
  in their originating pool. Release both arenas with the job.

* `cl_theme_begin` starts with one mode and no entries. `cl_theme_add`
  takes a present name, optional role, default value, Forma kind (0
  through 8), inherited bit, span and ordered tuple values. Each text
  ID except the role must be present. The returned row index preserves
  declaration order. Failed writes leave the two arenas unchanged.
* `cl_theme_find` returns the first name or role match. Use the absent
  handle for an empty query. `cl_theme_count` returns the number of
  tuple values on an entry, zero for a constant.
* `cl_theme_value` takes the row and a zero-based mode. A mode past
  that row's tuple count returns the default. Use 4294967295 as the
  mode to select the default explicitly. An absent row, stale store
  or generation mismatch yields the absent handle.

Keep these arenas immutable after publication. `store.modes` gives the
largest tuple count with a minimum of one. See [the consumer tests](shared/theme_test.lsrk).

## Design inputs and token cache

Stage [shared/design.lsrk](shared/design.lsrk) with lower's frozen
`types.lsrk`, Forma's `types.lsrk` as `forma_types.lsrk`, and the
params group's production library as `params.lsrk`. See
[the staging code](oracle/shared.py). Import `ClNoted`, `ClTokens`,
`FormaDesign` and `FormaFolding` from their owners when naming them.
`ClDesignState` holds `generation: u64`, `source: ClNoted`, then
`parsed, merged, fold, flags, phase: u32`. Lend only the same job's
designs, folds and cache to the service.

* `cl_design_note` takes IDs for design text, nonempty package list
  and inline theme, with 4294967295 for each absence. In phase 0 use
  `cl_design_prepare` with the parsed design and motion merge handles
  and parameter presence. A missing parsed ID for present app text
  records a parse failure. Skip the motion merge in that case.
* Phase 1 requests a motion fold. An absent merged ID here means a
  default design with parameters. Call `cl_design_motion` with the
  admitted fold ID or an absent ID for refusal. In phase 2 ask
  `cl_design_reuse` for the variable fold. On a miss use a separate
  variable merge with the original inputs and inline theme rules.
* Use `cl_design_publish` once with a present name table handle, even
  for an empty table. Phase 3 exposes the cached `ClTokens` row via
  `cl_design_cached`. Repeated completions fail.
* `cl_design_probe` appends an independent Forma design for an override
  probe. Supply present handles for the new params and token tables.
  Other tables are shared read-only with the merged design.

[The examples](shared/design_test.lsrk) cover absent, failed and
successful inputs and a probe that preserves the original design.

## Style declarations

Import [shared/classes.lsrk](shared/classes.lsrk) directly. Each
`ClClassSource` holds `generation: u64`, then `declaration, span, raw,
kept, omitted, end: u32`. Keep the job's source, attribute ID and
handle arenas private. Use a single canonical span table per job.

* `cl_classes_add` takes present declaration and span handles, then
  the raw, kept and omitted lists of present attribute handles.
  Preserve ordering and repeats. It returns a zero-based source ID or
  the absent handle, with no partial row on refusal.
* `cl_classes_bind` maps a one-based name handle from the existing
  style index to a source ID. Insert handles consecutively. Rebinding
  replaces both lists. Parameterized styles need only a raw source
  row. Discard the unpublished index if binding a new handle fails.
* `cl_classes_find` returns the current source for a handle.
  `cl_classes_span` returns the first source with that span, including
  replaced and parameterized declarations.
* `cl_classes_attr` takes a source, part (0 raw, 1 kept, 2 omitted)
  and relative ordinal. The absent handle ends the list. A stale
  generation, bad source or invalid part also yields absence.

[The tests](shared/classes_test.lsrk) show replacement with an empty
omitted list and retention of the original source.

## Component expansion and original literal owners

Vendor [shared/expansion.lsrk](shared/expansion.lsrk) and
[vendor/base/table.lsrk](vendor/base/table.lsrk) as siblings. Import
`ClExpansionOwner` and the operations below. Use a fresh arena and
zeroed u64 slots for each purpose and generation. Allow at least two
slots per distinct key. The absent handle is 4294967295.

* `cl_expansion_add` indexes a context and a subject. It preserves
  the first original occurrence per owner and expression. For thunks
  supply the instance, canonical span, component, structural expression
  ID and original syntax ID. The result is a stable link ID. On failure
  the arena and index retain their prior contents.
* `cl_expansion_find` returns the head of the corresponding list.
  Follow `next` in encounter order to visit distinct pairs.
* For class ownership use file, class name, owning component, absent
  expression and declaration ID. `cl_expansion_sole` returns the
  component only when there is a unique owner.
* For original literals use file and span as the key. Supply all style
  sites in component and member bodies. `cl_expansion_carried` takes
  spans mentioning a variable in value position and in let initializers.
  Any foreign initializer precludes carrying the row.

[Tests](shared/expansion_test.lsrk) exercise these three uses.

## contract/cli

From this crate run `python3 -B oracle/cli.py "$LANE_ROOT/scratch/lower-cli"`
with a new destination directory. Vendor the resulting sibling files
unchanged. All four services share the same frozen [types.lsrk](types.lsrk)
and [fields.lsrk](vendor/base/fields.lsrk). Add `--check` to compile
one consumer of all six CLI modules and run 83 cases on native and
Wasm. The 32 direct cases include four complete Plan byte comparisons.
Another 48 groups cover 690 comparisons with Rust. Three more cases
compare the code ranges and complete wire bytes for checked expressions
against the Rust lowerer. Omit `suite.*` and build outputs when vendoring.

The four [builder responses](oracle/cli_bytes.tsv) come from
[exact-plan at the Rust pin](oracle/cli_bytes.rs). The fixture uses
the same constructor, delayed theme entry and query parameter. Boolean
bodies exercise interning on the two temporary paths. For the three
[checked responses](oracle/cli_checked.tsv), [contract-lower](oracle/cli_checked.rs)
lowers two assertions and the CLI empty pages list. The [consumer](oracle/cli_checked.lsrk)
builds the literal input leases and runs them through publication.
The generator selects entire K declarations from the producing
groups and their dependencies. Never concatenate the generated helpers
into the aggregate lower build, which includes those bodies already.

| Requested operation | Files beside types.lsrk and fields.lsrk | K entry points |
|---|---|---|
| Plan lowering | [shared/cli_plan.lsrk](shared/cli_plan.lsrk), [shared/cli_app.lsrk](shared/cli_app.lsrk), [shared/cli_result.lsrk](shared/cli_result.lsrk), [checked.lsrk](vendor/contract/types/shared/checked.lsrk), [records.lsrk](vendor/plan/shared/records.lsrk), [builder.lsrk](vendor/plan/shared/builder.lsrk), generated `lower_ops.lsrk` and `effects_ops.lsrk`, [tables.lsrk](vendor/plan/shared/tables.lsrk), [rows.lsrk](vendor/plan/shared/rows.lsrk), Sites siblings | `ClCliBuild`, `cl_cli_build_*`, `cl_cli_result_find`, `cl_mark_compiled_effects`, `cl_selection_program`, `ClPlanLowering`, `ClCliApp`, `cl_cli_app_*`, `cl_cli_plan_begin`, `cl_cli_plan_reply`, `cl_cli_plan_finish`, `cl_cli_plan_find`, `cl_cli_plan_warnings`, `cl_cli_eval_*`, `cl_cli_routes`, `cl_cli_delete`, `cl_cli_row_identity` |
| rows::Row | [shared/cli_rows.lsrk](shared/cli_rows.lsrk), generated `rows_ops.lsrk`, [table.lsrk](vendor/base/table.lsrk) | `ClRow`, `ClPlace`, `ClCliRowKey`, `ClCliRow`, `ClCliPlace`, `cl_cli_row_add`, `cl_cli_row_find`, `cl_cli_row_error`, `cl_cli_row_styles`, `cl_cli_row_controls` |
| Sites | [shared/cli_sites.lsrk](shared/cli_sites.lsrk), generated `sites_ops.lsrk`, [document.lsrk](vendor/contract/syntax/shared/document.lsrk) | `ClCliSites`, `ClCliNode`, `ClCliStyle`, `ClCliLink`, `cl_cli_sites_begin`, `cl_cli_sites_node`, `cl_cli_sites_style`, `cl_cli_sites_link`, `cl_cli_sites_publish`, `cl_cli_sites_find`, `cl_cli_sites_lookup` |
| params::Resolver | [shared/cli_params.lsrk](shared/cli_params.lsrk), generated `params_ops.lsrk` | `ClParamToken`, `ClCliResolver`, `ClCliFold`, `cl_cli_params_new`, `cl_cli_params_resolve`, `cl_cli_params_names`, `cl_cli_params_lines`, `cl_cli_params_fold` |

Import each named record directly from its defining file, including
nested records. All these layouts and entry points are fixed. Reserve
4294967295 for absence. A generation identifies a single check with
its immutable inputs. Release the private results on any failure.

[The mapped consumer](oracle/cli_handoff.lsrk) uses all four interfaces
in a single generation. It resolves a packaged parameter, records the
four physical padding rows, and uses the admitted Plan result to seal
the source links. A pending result and another generation with the
same low 32 bits must both fail to expose the linked locations.

### Checked apps and temporary plans

Use one [job](shared/cli_plan_test.lsrk) per app or wrapper. Supply the
checked handle and flags for mapped sites (1), instances (2), unexpanded
definitions (4), inline tier (8), chrome (16), accessibility (32),
asset root (64), retention stop (128) and origin (256). Scenario wrappers
use web defaults. Dispatch the job's phase and submit one matching reply.
A stale or out-of-order reply leaves the job unchanged.

| Phase | Request and reply value |
|---|---|
| 1, 2 | Refuse typed holes, then missing provenance when required. Phase 2 always refuses. |
| 3, 9 | Check inline initially or after selective expansion declined. Supply the new checked handle. |
| 4, 10 | Carry original variables. A nonzero reply to 4 requests carry on the replacement view. |
| 5, 11 | Apply `cl_lower_chrome`. |
| 6, 12 | Apply `cl_lower_a11y_merge`, with `cl_lower_a11y_merge_with_templates` for selected components. |
| 7 | Check bundled assets. Retain refusals while continuing the other checks. |
| 8 | Prepare components. Absence requests fallback when unexpanded definitions remain. |
| 13 | Lower to the private builder. On success supply the validated plan handle. |
| 14 | Call `cl_cli_plan_finish` with asset errors followed by builder and unnamed-control refusals. The split counts asset rows. |
| 15, 16 | Published or refused. Only a published plan can be retrieved by `cl_cli_plan_find`. |

`cl_cli_plan_warnings` orders the ranked prefix, keeps up to twenty
and appends the remaining notices in encounter order. Its output and
the refusal output hold ordinals into nine-word diagnostic rows. Use
ID start/end, message start/end, source, line, column, end column and
occurrence. For displayed messages call `cl_cli_app_warnings` with the raw and
displayed rows in matching order and one shared byte store. Supply
one order word and nine scratch words per retained notice. The
result lists source ordinals after stable deduplication. Append
termination warnings after that call.

`cl_cli_routes` selects the first pages field per route, skipping external
calls. Lend four words per field (route, name offset, byte length, external).
`cl_cli_eval_begin` takes counts and a twelve-word preset. For assertions
and selected route expressions use `cl_cli_eval_step` with one RHS flag per
item, a zeroed five-word cursor, three words per result and one per error.
The high word requests left (1), right (2), bake (3), finish (4), discard
(5), absent (6) or invalid (7). Submit code or error handles with reply
1 or 2 after initial reply 0. `cl_cli_eval_code` emits actual Plan bytecode
from the [expression projection](expressions/README.md).
`cl_cli_eval_reply` handles declaration, bake and final validation.

Use [the transform tree](transforms/tree.lsrk) and four-word attributes.
`cl_cli_delete` returns the traversal step above a recipe length, or all
ones on failure. The generated `lower_ops.lsrk` includes the
[swipe operations](transforms/swipe_rows.lsrk) to walk lists, instantiate
literal rows, order and remove attributes, and compute warnings.
`cl_cli_row_identity` marks matching ID expressions in the fourth
attribute word on a private copy. Expressions use triples and one
offset per attribute plus the final end. Typed wrappers are transparent.

These operations require the checked-generation producer, declaration
and view lowering, the Plan builder and its admission result. A job
alone cannot turn an arbitrary Contract source file into a plan.

### Row sources

Start fresh arenas for [rows and places](shared/cli_rows_test.lsrk)
and a zeroed u64 table with at least two words per distinct name and
value pair. Intern names, typed structural values and font environments
within one generation. Kind 0 is a plain literal, 1 a choice arm and
2 a whole row such as a computed value, font family or shorthand.
Supply a type handle exactly when supplying a computed handle.
`cl_cli_row_add` returns the occurrence ID. Each occurrence keeps its
own attribute, written bit and source spans. Find the representative
with `cl_cli_row_find` and iterate from `row.places` through `next`.
`cl_cli_row_error` maps its refusal span back to a source occurrence.

`cl_cli_row_styles` accepts the bare name and [preorder value triples](tags/valued.lsrk).
It emits one byte per physical StyleId. `cl_cli_row_controls` uses the
[control traversal](design_rows/control_roles.lsrk) and [host diagnostics](design_rows/diagnostics.lsrk).
Supply attribute, leaf, class, element, target and role slices with
5, 3, 4, 8, 6 and 3 words per row respectively. Element words are
the tag bounds, attribute bounds, line, first positional expression,
parent and exclusive end of the positional expression range. Supply
an empty range for a button with no positional arguments. Output triples hold
warning kind, source span ID and cumulative message byte end.

### Mapped sites

For [the sites lease](shared/cli_sites_test.lsrk), keep one lowering
generation's immutable `ClSites`, source table, syntax spans, origin
payloads and compiled plan alive until the last reader releases it.
Use the same interned span indices for the nodes, links and extents.
The span table is an `Arena[CsAstSpan]` from the unchanged syntax
document module. Source zero is valid. The app design can be present
even for a source without a home path.

* `cl_cli_sites_begin` takes the generation, sites and source table
  handles, source count, optional app design source ID and the
  `ClCaptureSites` mode of the job. A reserved mask means the lease
  cannot be published. Begin with empty node, style and link arenas.
* `cl_cli_sites_node` appends a frozen `ClNodeSite` in plan order.
  Keep its instance, caller, component, button, look and other handles
  on the original sites table. Use `cl_cli_sites_style` for each winning
  physical row of that node in order, then its omitted triples.
  Supply the recursive origin handle, outermost-first tag path and
  optional authored span and spelling. Omitted triples take the applying
  span as written and the dial name as name. The origin and path are
  ignored for these triples. Start at `first` and read `bound` styles
  followed by `omitted` triples. Kinds 3, 4 and 5 mean authored,
  class and default. Kind 0 identifies an omission. A folded base can
  supply a written span while retaining kind 5. The class application
  location is the owning node's span and end.
* `cl_cli_sites_link` adds source-linked span pairs. Use kind 1 for
  writes keyed by action and instruction, 2 for regions, 6 for theme
  links keyed by token and link ordinal, 8 for component uses, 9 for
  declaration extents keyed by first span and 10 for folded tokens
  keyed by declaration and use ordinal. Pack the first of two IDs in
  the high 32 bits. Use dense plan indices for regions and uses.
  Keep one link per kind, key and source. Both endpoints must belong
  to that source. The checked producer supplies the token traversal
  and folds. This map retains their locations and original order.
* The checked builder seals the private lease at phase 41. When using
  the standalone Sites interface instead, pass the admitted result of
  `cl_cli_plan_find`
  to `cl_cli_sites_publish` together with the generation, plan node,
  use and region counts and the recorded region owner count. Zero
  seals the lease. A positive diagnostic length comes from
  `cl_sites_check_regions`. The reserved result means an invalid job,
  mismatched table or short diagnostic buffer. Verification mode
  suppresses caller records even if the plan contains uses.
* Check `cl_cli_sites_find` against the generation and plan before
  borrowing any published arena or reading the returned sites ID.
  `cl_cli_sites_lookup` returns the first matching link index by kind,
  full key and source ID. A missing or stale result is reserved.
  Discard the private job on failed construction. No append is
  accepted after publication.

### Parameter batches

Pack declarations and identities as in [params/NOTES.md](params/NOTES.md).
Keep the same bytes and slot buffer together for the entire generation.
Reserve five u32 words per bucket, with 1 + 8 per parameter + 2 per
component identity buckets. A failed admission invalidates the batch.
`cl_cli_params_resolve` writes declaration ordinal, diagnostic byte
length and membership into three words. Status 0 means found, 1 unknown,
2 capacity, 3 ambiguous and 5 invalid. Membership includes tokens and
ambiguous short names. `cl_cli_params_lines` emits four words per source
entry with the first line for each token distinguished from duplicates
(status 4). Allow two additional scratch words per declaration.
`cl_cli_params_fold` retains the declaration, chooses the default owner,
and returns binary64 bound bits or the range diagnostic length. Status
3 here means an absent attribute. See [the tests](shared/cli_params_test.lsrk).

### Phase 13 with a checked file and a private Plan builder

[The checked builder](shared/cli_result.lsrk) uses the same job for
an app (0), scenario wrapper (1), assertions (2) or route pages (3).
[The consumer](shared/cli_result_test.lsrk) shows the direct imports,
storage, call order and failure checks. The provider owns the checked
file and all its stores. Keep the builder, output tail, code ranges and
optional sites lease private until the final lookup succeeds.

1. Once the outer job reaches 13, call `cl_cli_build_begin` with its
   current checked handle, the checked provider's u32 revision, its
   sealed seven-word file, the private builder ID, kind, stop mode,
   terminal flag and output arena. The revision is independent of the
   job's u64 generation. A fallback can change the handle before this
   call. Phase zero rejects the input. Only apps accept terminal output.
2. With the same generation and builder, use `cl_cli_build_reply` for
   each requested body operation in the table below. Supply the actual
   operation's completion and error status. While lowering, use
   `cl_cli_build_code` for a checked zero-local expression. It looks up
   (occurrence, scope) in the checked entries and selects the typed
   expansion, falling back to the authored occurrence if absent. Lend
   the five-word postorder rows and edges from the expressions group
   indexed in that domain. Keep the code pool, body index and links
   with the builder. The returned ID indexes the private PlanCode
   ranges, including when two expressions share one compiled body.
3. For temporary plans first use `cl_cli_routes` where applicable and
   `cl_cli_eval_begin` for the selection and shared function bodies.
   Return absence for an empty selection. Use an unmapped web job with
   ordinary stop mode. The first request is declaration of shapes (10).
   At 11 call `cl_cli_build_eval` once with the selected items in order,
   one right-side bit per item and four words per pair of sides. Each
   side supplies the checked occurrence and either an earlier lowering
   error ID or u32 max. Use zero right-side bits for pages. Supply three
   output words and one error word per item. A positive return gives
   the ordered error count. Zero leaves triples of selection ordinal,
   left Code ID and optional right Code ID. Keep the route name, pattern
   and span at the selected ordinal. Complete text baking (35) only if
   requested. Temporary plans skip the app body, effects, surface and
   selection program.
4. At 37 call `cl_cli_build_admit` with the populated Plan builder and
   its stores. It flushes delayed strings, validates the builder and
   retains the first PlanError on refusal. Zero admits, 1 refuses and
   5 signals a wrong job or store. The builder is consumed by finish.
   For an app or wrapper, complete compiled effects (38) before encoding.
5. At 39 call `cl_cli_build_encode`. It refreshes the Plan loan, sets
   the app surface to gui or terminal, and writes the binary Plan.
   A short output or loan returns 2 with both tails restored. Retry
   with sufficient space. Status 5 rejects a mismatched job or store.
   After zero, complete the selection program (40) when requested.
6. At 41 call `cl_cli_build_publish` with the same checked file, output,
   sites lease, owner count and diagnostic buffer. K checks the input
   again and seals mapped sites against the actual Plan table counts.
   A positive diagnostic length refuses the job. A reserved result
   leaves the request pending. Return codes for a wrong lease or short
   output are reserved. On success it answers the outer phase 13 and
   leaves the result private. Never submit an additional phase-13 reply.
7. Merge diagnostics with `cl_cli_plan_finish`. Only then call
   `cl_cli_result_find`. Its high word is the Plan byte offset and its
   low word the byte length. All ones means unavailable. Use the same
   offset and generation for the Sites lookup. Discard the private
   output and sites together on any failure, including late refusals.

[The callback consumer](oracle/cli_steps.lsrk) uses the generated
effects_ops.lsrk and sites_ops.lsrk siblings.

* At 38 use cl_mark_compiled_effects for each module substitute. Pass
  the checked root source membership as used. Zero leaves the string
  alone. A reserved length requests more JSON scratch. Intern the
  returned bytes with plan_builder_str and apply plan_modules_replace
  on the original module row, preserving all other fields. Use the
  same pool and text arenas for the subsequent Plan loan.
* At 40 use cl_selection_program with the mapped bit and pending and
  completed counts. A zero result is done. Results 1 through 4 request
  a private builder clone, one declaration, finish and publication.
  Results 5 and 6 discard the failed builder or propagate a compile
  error. cl_selection_step orders the winner, guards and inputs.
  cl_selection_guard rewrites the result leaves for one candidate.
  The row, unwritten and choose operations share those expression rows.

The checked producer must supply real expansion, type and expression
rows. The callback owner still supplies the populated declaration and
view builder, compiled effects and selection program. A reserved Code
or evaluation result requires discarding the private attempt.

### Checked-app builder requests

The checked builder drives this protocol internally. A caller that
already owns the finish and encode operations can create a private
[ClCliApp](shared/cli_app.lsrk) with `cl_cli_app_begin`. The stop
mode is 0 for ordinary compilation, 1 for retention, 2 before the
view, 3 on the first refusal. A phase of 0 rejects a mismatched job
or stop mode. Dispatch each requested operation once on the same
builder. For `cl_cli_app_reply`, `ok` means the operation completed
and `errors` indicates collected diagnostics. Only phase 37 takes a
plan handle. A failed operation, early stop or successful completion
answers the outer job's phase 13 directly. Discard the private builder
on failure. A successful response leaves the plan pending until the
outer job checks all refusals.

| Phase numbers | Operations in order |
|---|---|
| 1–4 | Fonts, sounds, color profiles, theme |
| 5–11 | Decorations, atoms, styles, anatomy, keyframes, shapes, origin |
| 12–18 | State slots, routes, derives, resources, module sources, mutations, actions |
| 19–23 | Root initializers, derive bodies, resource arguments, placeholders, route guards |
| 24–28 | Action bodies, mutation modes and continuations, module events, tools, timers and sequences |
| 29–32 | Root check, host transforms, selected component definitions when present, view nodes |
| 33–36 | Child initializers, component bodies, text baking, retained icons |
| 37–41 | Finish and admit the plan, mark effects, set surface, selection program, check regions when sites are captured |

`cl_cli_app_root` consumes the preorder transform tree. A zero high
word gives the element ordinal. Other high words identify an empty
view (1), a wrong node count (2), a root region (3) or malformed
input (5). The low word selects the offending site or absence.

`cl_cli_app_init` schedules each state before and after the view.
Owner codes 0, 1, 2 mean root, instance and arm. The high word
requests skip (0), root (1), early instance (2), late instance (3),
arm (4) or refusal (5). The low word is the ordinal or owning arm.
`cl_cli_app_writes` merges checked effects and local writes in slot
order. Supply one bit per slot in u32 words and one output word per
unique slot. See [the app cases](shared/cli_app_test.lsrk).

## Component and view traversal

Stage [views.lsrk](shared/views.lsrk) as a sibling. Import ClViewRow,
cl_view_add, cl_view_find and cl_view_next. Each file and expansion
mode has a private arena in component order. The syntax producer supplies
one item per append, including the root list for every component.
Use the transforms tags for Element, Use, Children, When, Each, Match,
MatchArms, Empty, Hole, Let, WithStyle, Section and Slot (0 through 12).
A list has tag 13. Supply its length in width. For MatchArms supply the
number of arms. All other arities are derived. Each nonleaf has one list
except When and Match (two in source order) and MatchArms (one per arm).
Keep empty lists. The root source is the component ID. Other source and
scope IDs borrow the live syntax and checked generations.

Append with cl_view_add in preorder. K computes the parent, ordinal and
exclusive limit as children arrive. Refusal returns the absent ID with
no partial edit. A zero limit means the item is unfinished. Publish only
after the last root has sealed. Find the first matching sealed root with
cl_view_find, then start cl_view_next with the absent cursor. Feed back
each returned ID until absent. With lists false the walk yields only
nodes. With lists true it includes list events and their scopes. Use
descend false to skip the previously returned subtree. Bound a subwalk
by passing that node or list as root. The [tests](shared/views_test.lsrk)
walk both ways and exercise all variants.

## Local bindings and value scopes

Stage [locals.lsrk](shared/locals.lsrk) beside occurrences.lsrk and
types.lsrk. Keep the ClValueScope and ClLocalName arenas together.
Use cl_locals_push with an absent parent at a root and a checked
scope ID per frame. Supply the live local count before binding and
pairs of interned name and type IDs. Mode 0 extends the lexical
environment. Mode 1 sees only the inline function's parameters.
Mode 2 reserves both callback slots even for a shorter parameter
list and disables motion for the body. An invalid pair, short
allocation or count above 65535 leaves both lengths unchanged.

A successful append returns the frame ID. Use cl_locals_cursor to
project the frozen ClLocalScope for expression emission. Resume the
parent frame on exit. cl_locals_find returns a name row or the
absent ID. cl_locals_resolve publishes a hit to an unresolved
ClOccurrence in the same scope using reference kind 10. Ask the
checked provider for nonlocal names and region depth. Start a new
local root at a foreign scope boundary that can shadow these locals.
[Tests](shared/locals_test.lsrk) cover slots, visibility and refusal.

## Diagnostic messages and span origins

Stage [messages.lsrk](shared/messages.lsrk) with types.lsrk and the
vendored base/text.lsrk. Import ClDiagnostic from types and ClMessage,
cl_messages_add, cl_messages_find and cl_messages_write from messages.
Use one row arena and one UTF-8 byte arena per invocation. Pass a live
origin handle and five span words in source, line, column, end column
and expression order. The returned row index identifies this occurrence.
A failed append rolls back both text ranges. cl_messages_find returns
the original syntax span handle or the absent ID. cl_messages_write
checks both capacities before publishing the byte prefix and nine words
per row in ClDiagnostic order. Keep the split between ordinary and fatal
rows and pass the batch to cl_merge_refusals for stable selection.
[Tests](shared/messages_test.lsrk) include invalid UTF-8, repeated
coordinates and both short buffers.

## Measures and font stacks

Stage [font_store.lsrk](shared/font_store.lsrk) with types.lsrk.
Import ClDeclaredFont from types. Use fresh ClMeasure and u32 arenas
on every design bind, including an empty one for no design. Give
cl_measures_add an interned name, the Forma tag, inheritance and
the CSS IDs in tuple order. At bind include the default first.
Inherited, color, duration and easing entries are excluded. Rows
store first-seen values at first through first + count exclusive.
cl_measures_find takes the interned trimmed name.

Keep a separate ClFontStack arena and packed u32 face arena per
generation. cl_font_store_add takes the original name handle, key,
Plan stack ID, cache and declared flags and pairs of upper weight
and italic bit. Intern the ASCII-folded member or the exact raw
list for key. Seed generic members before declarations, then admit
installed members and cache lists. Use cl_font_store_find in that
namespace. The absent font.faces marks nondeclarations. Only pass
declared rows to cl_font_store_face for type token checks. Styles
0, 1 and 2 mean normal, italic and unknown. Each append rolls back
on failure. See the [consumer](shared/font_store_test.lsrk).

## Named classes and inherited attributes

Stage [filters.lsrk](shared/filters.lsrk) beside classes.lsrk. Run
stage_inherit from [oracle/shared.py](oracle/shared.py) to select the
production inheritance operation and its dependencies as inherit_ops.
Import ClClassSource and cl_classes_bind from classes. Use cl_filter_declare
with raw attribute IDs, the design_rows projection (literal start,
length, style start and count), dial triples, style bytes, five work
words and disjoint kept and omitted scratch. Set capture to save
omissions. On success bind the returned source to its one-based
class name handle. Failures leave the shared arenas unchanged.

Use cl_filter_class on a resolved handle for the named class arm.
Pass a table of interned names indexed by attribute ID and the
element's explicit name IDs. Return the ordered attribute IDs whose
names are absent on the element. Use raw before binding and kept
afterward. A missing class, invalid ID or short destination returns
the absent count. Discard scratch on failure. Ternary choices still
need the styles arm merge. See [the tests](shared/filters_test.lsrk).

## Checked jobs and regions

Stage [checked_job.lsrk](shared/checked_job.lsrk) with types, locals,
occurrences and typed. Use stage_expressions from oracle/shared.py
for the expression assembler. Import ClJob and ClTyping from types.
A ClCheckedJob owns the active region stack and the outstanding body
ID of one invocation. Keep one set of private ClCheckedRegion, lexical
frame, visit, body and byte arenas per checked job. The syntax, checked
file, shapes, lowerer, private Plan builder and optional sites handles
come from their owners. Use a fresh generation for a fallback.

* Open with cl_checked_open. Push a lexical snapshot with cl_locals_push
  and enter its owner and assembler with cl_checked_enter. A region ID
  stays unique through return. cl_checked_active rejects stale access.
* Resolve visits under the active ClTyping. cl_checked_emit compiles
  with that region's scope and local count. Give the resulting complete
  body to this builder. cl_checked_admit requires the matching builder,
  generation, region, visit, body and a valid code ID. No nested entry
  or region exit is allowed until admission or abandonment.
* cl_checked_leave restores the previous region. Use cl_checked_finish
  after the private builder has produced a validated result. An absent
  result aborts outstanding work and drops capture and site access.
  Release the arena set together. The diagnostics survive either outcome.

The [tests](shared/checked_job_test.lsrk) lower and admit a resolved
local load and reject stale, duplicate and cross-builder completions.

## Retained design scans

Stage [scans.lsrk](shared/scans.lsrk) with types and scan_ops from
stage_scan in oracle/shared.py. Import ClDesignScan, ClTyping and
ClLowerCapture from types. Use one ClScanOwner and one private
ClRetainedScan arena per validated expansion. cl_scan_open starts
empty. Intern structural equality for declared fonts and file
observations, ordered views and carried attributes separately.

cl_scan_request calls the design group's reuse decision. A lite
pass returns zero and preserves the offer. Full passes return
bits for typing, reuse or grouping, and optional row publication.
Keep the returned state.ticket and obtain a fresh binding against
the requested design even on reuse. For a fresh scan provide the
read, grouped row and leftover IDs to cl_scan_bind. A reuse keeps
the original read, typing, rows and leftovers. Both retain the scan.
A stopped pass leaves capture.rows and capture.left alone.

Call cl_scan_find before using an ID. A changed input invalidates
the old snapshot on request. Call cl_scan_drop on abandonment or
final release. Only the matching generation and ticket may consume
the offer. Release backing tables when their row ceases to be live.
A capacity refusal leaves the pending request intact for retry.
[Tests](shared/scans_test.lsrk) exercise all three invalidations,
lite and stopped scans, stale completions and double release.

## Style checks

Import ClTyping from types.lsrk and ClStyleCheck, cl_style_check_open,
cl_style_check_value and cl_style_check_reply from shared/style_check.lsrk.
For sibling builds use oracle/shared.py stage_style_check to select
style_ops.lsrk from values plus its dependencies. The joined build
uses those same declarations directly.

* Open one check per attribute with the job generation, context,
  typing, font loan, attribute ID, original span, row bytes and
  ty.is_string(). Keep name, rows and loans fixed through replies.
  Phase 0 requests the value at index 0 (original) or index minus one
  in style_results (known strings only). Pass its span and preorder
  kinds to cl_style_check_value.
* Zero accepts. A high word of 1 through 7 refuses with the values
  diagnostic in dst. All ones means invalid input. All ones minus one
  means short dst. Both leave the cursor available to retry.
* Phase 1 waits for the high-word request. For 10 resolve design pins.
  For 11 check the measure alternatives, then the original value using
  the returned syntax and task masks, including token error rewriting.
  The provider owns these decisions and their diagnostics. Reply with
  success or failure for this generation and index. Supply the immutable
  style_results reply tags, in order, for a string gap row.
* Phase 2 accepts and phase 3 stops at the first rejection. Preserve the
  span on that check. A false reply return rejects an out-of-order call.

## Checked scope walk

Stage [lexical.lsrk](vendor/contract/types/shared/lexical.lsrk) from
contract-types unchanged beside occurrences.lsrk and scope_walk.lsrk.
The checked generation is a non-reserved u32, widened to u64 in
lowering. Never truncate a larger job ID. Use a single spelling and
type owner for the lifetime of the walk.

1. Use ct_scope_create with 3 + 4 words per frame (including the root)
   and 4 words per binding. Keep frame zero empty. The checked provider
   populates a component child via ct_scope_child and ct_scope_edit.
   Call cl_walk_open with that ID and start an empty ClWalkFrame arena.
2. Feed cl_walk_step the operations from cl_warnings_count_plan.
   Supply pairs of spelling and type IDs at entry. Ops 0 and 1 require
   an empty stack, 2 pops, 3 finishes the action exit and 4 pushes an
   empty region. Each takes an empty input. For node let (58), expression
   let (59) and statement let (60), enter after visiting the initializer.
   For each (61) pass the item and optional numeric index. For a some arm
   (62 or 63) pass the unwrapped type. Pass arrow parameters (65),
   file function parameters (66) and action parameters (67) in order.
   Filter wildcard names before passing match arm locals (68).
   The inference provider supplies the Unknown ID where Rust falls back.
3. At a hole (54), call the type provider in walk.scope with walk.action.
   For a name, cl_walk_resolve records the actual CtResolution in a
   fresh occurrence. The lookup excludes frame changes in siblings.
   A false step refuses the projection. Restart with larger loans if
   needed. Treat op 2 on an action and the following op 3 as one exit.
   Use ct_scope_resolve directly for a lookup without publication.

## Checked facts

Use [facts.lsrk](shared/facts.lsrk) with occurrences.lsrk and the
unchanged siblings checked, checked_shapes, inferred and ternaries in
[vendor/contract/types/shared](vendor/contract/types/shared). See the
[producer contract](../types/EXPORTS.md). Use one non-reserved u32
generation for the syntax document, checked header and lower visits.
Reserve each occurrence once before sending it to the checker.

* cl_facts_match requires a sealed successful check for the original
  file, expansion and type table. Retain the checked buffers until the
  last visit is done. A rejection remains available via ct_checked_refusal.
* cl_facts_resolve publishes a present reference and type against the
  exact visit and scope. cl_facts_coercion looks at the expression's
  actual type, including for non-name expressions. Its codes are 0
  unchanged, 1 ToString, 2 failed inference, 3 invalid and 4 absent.
  Unknown has a real type ID. Use ct_ty_find for structural access.
* cl_facts_field uses declaration order. The high word is the VM field
  index and the low word the checked type. The three top u64 sentinels,
  descending, mean absent, invalid and operand overflow.
* For one outer inference call ct_ternary_create, ct_ternary_visit,
  ct_ternary_edit then ct_infer_recording_ternaries in contract-types.
  cl_facts_ternaries transfers a closed result to an empty ClInference
  chain. Each visit has its own ID even for repeated syntax. Failure
  entries have inference 1, successful entries 2. Clear the chain with
  cl_occ_clear at either outer exit. A failed transfer rolls back its
  own writes. A second transfer cannot displace an active chain.

The checker still supplies the inferred answers, component scopes,
purity and external references. A table of projections does not check
a source file by itself.

## Syntax document index

Vendor [document.lsrk](vendor/contract/syntax/shared/document.lsrk)
from contract-syntax unchanged. Its [lease and field order](../syntax/EXPORTS.md)
also govern [syntax_index.lsrk](shared/syntax_index.lsrk). Stage those
siblings with occurrences.lsrk. Keep the initialized buffers and the
two document arenas live and unchanged while borrowing a revision.

1. Open a CsAstLease with cs_ast_open and attach the parsed root using
   cs_file_publish or cs_file_finish. Use a generation between 1 and
   4294967294 for both the checked and syntax owners.
2. Run cl_syntax_index once in an empty ClSyntaxUse arena with the
   actual root. On success, rows are attributes and expressions in
   preorder, one per use. parent names the nearest retained ancestor,
   end skips the whole subtree. Use cl_syntax_find before reading a row.
   Duplicate attributes remain in order. written, name and value refer
   to the resolved body. span and node still refer to the authored use.
3. For each lowering visit call cl_syntax_visit with its expression
   index, lexical scope and enclosing visit or 0xffffffff. Feed the
   resulting ID to the checked provider. To read literal bits or the
   operator use cs_expr_read with the **original node**. Use
   cs_expr_children for immediate children and cs_ast_text for bytes.
4. Stage edits by ID and commit via cs_ast_commit. Reindex into a fresh
   arena after committing. Use a new checked generation before checking
   an edited document again. Retire the borrowed index and outstanding
   visitors before releasing a document.

## Anatomy projections

Import ClControlPart and ClSlotChain from types. Use anatomy_store.lsrk
with anatomy_ops.lsrk staged by oracle/shared.py stage_anatomy from
the anatomy group's parts and snapshot modules.

* cl_parts_register takes the declared part IDs, the group's authored
  mark triples and the current declaration's group bits, one per group.
  The caller also supplies the component, mark span, button identity
  and whether earlier component diagnostics flagged this mark. Only
  eligible parts enter the job's arena. Keep span equality IDs separate
  from expression visit IDs.
* cl_parts_decide takes an editable loan of the active library button
  pairs in node, error order. A remaining count of 0xffffffff refuses
  malformed input. Retain the returned prefix after swap removal. Emit
  pending if present, then format conflict 1 (control drawn bare) or
  2 (non-control drawn native) at the retained mark, using the instance's
  actual reason. The first matching declaration wins.
* cl_chains_project takes IR entry triples and token keys in anatomy's
  snapshot format. Supply a component and ordered node range ID per
  entry. It creates ClSlotChain rows in an empty arena. The high word
  counts chains, the low word counts token/chain pairs. On all ones
  discard both scratch slices. On success retain the index prefix for
  cl_anatomy_slot_check_slots, including chains with no keys.

## Role overrides and vocabulary

Use role_store.lsrk and the role_ops sibling selected by
oracle/shared.py stage_roles from design, vocabulary and kernel schema.
The spelling table determines the ID. Caller-supplied aliases and
canonical names use the same resolver.

* Use one ClRoleOverride and byte arena pair per design generation.
  After admission and successful folding call cl_roles_add. The high
  word is the schema ID and the low word the canonical spelling size
  in dst. High all ones with zero size means an ordinary token. Both
  words all ones means failure. Neither publishes a row.
* Iterate all overrides in bind order, or call cl_roles_find from zero
  and then each hit plus one. cl_roles_read copies the declaration
  name without the Exact prefix and leaves CSS system names intact.
  Use the span on the matching row, including duplicate overrides.
* For a checked StyleId call cl_roles_words once for Exact and once
  for CSS. Each returns a byte count of NUL-terminated schema names,
  zero for an ineligible row, or all ones for a short buffer.

## Package and inline source locations

Import ClThemeOrigin from types and ClSourceMap, cl_source_map_open,
cl_source_map_line and cl_source_map_span from source_map.lsrk.
oracle/shared.py stage_source_map selects the design group's real
packages, origins and bind declarations as origin_ops.lsrk.

Open a map with the job generation, File (0) or Inline (1), the
source or span range ID and exact counts of package sources,
parameter defaults and inline spans. Keep these loans unchanged.
Each saved span row has six words, the original ID followed by source,
line, column, end column and expression. For a merged line, encode
with cl_source_map_line. A missing band or spill returns 0xffffffff.

cl_source_map_span writes the five words for cl_messages_add.
Its high word is 0 for default, 1 for a file point, 2 for a parameter
default and 3 for an inline span. The low word retains the original
span ID for 2 and 3. For 0 and 1 allocate the new point in the job's
span store. All ones refuses the request without writing to dst.
For line references in a message call cl_package_unband from origin_ops.

## Region, SVG and thunk publication

Stage publish_ops.lsrk using oracle/shared.py stage_publish. It selects
the components and graphics decisions. Keep each private builder and
all of its loans on one generation.

* cl_publication_region starts a when, each or match schedule, kinds
  0 through 2. Read action and issue the corresponding provider
  request in [components](components/README.md). Reply with its handle
  via cl_publication_reply. Use a valid unit handle for a completed
  effect. All ones aborts the transaction. Only action zero publishes
  the handles. A rejected stale reply makes no change.
* cl_publication_svg consumes expansion and thunk owner triples and
  bucket lengths in registry format. Order needs one word per owner,
  registry one more. The first registry word is the maximum bucket
  size. The remaining initialized words are the sorted distinct arm
  tags used by the [graphics visitor](graphics/README.md). Keep
  replies on this same tree. On status 3 evaluate dst[0] once and
  retry with its reply. Status 1 publishes the count and payload,
  0 declines hoisting, 2 needs scratch and 5 rejects the projection.
* cl_publication_thunk uses the components cache and depth stack.
  Provide one type slot per thunk, four state words and a new arena
  of ClThunkReceipt per builder. Enter with op 0. Status 3 requests
  compilation with the installed owner and instance. Use op 1 only
  after the private builder admits the code, derive, unsettled arm
  and optional site. On error cancel with op 2. Status 1 makes
  state[3] the zero-based receipt ID. Status 0 declines sharing or
  acknowledges cancellation. Retry or cancel an active body on 2.
  Discard an invalid transaction on 5.

## Builder admission for expressions and bindings

Use [shared/admission.lsrk](shared/admission.lsrk) with
[checked_job](shared/checked_job.lsrk), [typed](shared/typed.lsrk),
[bindings](shared/bindings.lsrk) and the published Plan modules
[records](vendor/plan/shared/records.lsrk),
[builder](vendor/plan/shared/builder.lsrk),
[rows](vendor/plan/shared/rows.lsrk) and
[tables](vendor/plan/shared/tables.lsrk). Stage the four Plan files
unchanged under their basenames. After stage_bindings and
stage_expressions, run stage_admission from [oracle/shared.py](oracle/shared.py)
to import the identical Plan records in the assembler and use Plan's
row and table siblings for bindings. See the [direct consumer](shared/admission_test.lsrk).

* `cl_admit_code` takes the checked body arena, emitted bytes, generation,
  scope, visit and body ID, then the active builder's mutable byte pool,
  body index and links. Use Plan's `Arena[PlanText]` for the index.
  A completed body goes through `plan_builder_code` once. The result
  is a PlanCode and its offset becomes the committed code ID. Identical
  bodies share an offset. Fragments, stale keys and repeat commits
  return the reserved offset.
* For a body emitted by `cl_checked_emit`, call `cl_admit_pending`
  with the checked job, regions, bodies and bytes, generation, builder,
  region, visit, body and the same three builder stores. It checks the
  active scope and releases the pending body only after successful
  interning. This completes admission. Do not commit the body again.
* `cl_admit_bindings` reads one ClBindingBatch and its private cells,
  checks the generation and code ranges against the builder pool and
  calls `plan_builder_bindings` with the ordered PlanBindingsRow values.
  Pass the mutable tables, cells and capacity from `plan_builder_new`.
  Use the returned PlanRange exactly once to attach that range.
  Do not append those bindings again through a node constructor.
  A reserved start signals failure. Discard the private builder after
  a builder failure since Plan may have appended a prefix.

Use the same generation for all stores. Plan owns string and type
reservation and final validation. See [Plan's interface](../../plan/EXPORTS.md)
for `plan_builder_str`, the type constructors and `plan_builder_save`.

## Forma inputs to the design owner

Use [stage_forma](oracle/shared.py) to stage the vendored
[parser](vendor/forma/shared/forma_parser.lsrk) and the Forma
[design](vendor/forma/shared/design.lsrk),
[fold results](vendor/forma/shared/folding.lsrk) and
[materializer](vendor/forma/shared/materialize.lsrk) in a single
`forma_inputs.lsrk` sibling. Copy [Forma types](vendor/forma/types.lsrk)
as `forma_types.lsrk`. This keeps the lower and Forma modules named
`design.lsrk` distinct. See the [provider contract](../../forma/EXPORTS.md)
for scratch dimensions and row layouts.

1. Parse the application first and materialize it into a fresh design
   arena. Append admitted packages with their source IDs and line bands.
   Resolve component aliases in the input book. Supply the original
   and merged indices to `cl_design_prepare`.
2. Select overrides in the same book. On a zero materialization result
   keep the previous byte end and arena length. On success use the new
   parameter and token offsets for `cl_design_probe`. Preserve the source
   book and the materialized bytes for the lifetime of those indices.
3. For each checked design and probe, write values or diagnostics to a
   separate folds buffer. Pass the checker outputs to `forma_probe_fold`.
   On admission use the appended folding index for `cl_design_motion`
   or the corresponding probe response. A refusal has no folding index.

[The consumer](shared/design_test.lsrk) checks package line bands,
app precedence, an override's source, short storage and reuse. Its
duration value is a supplied checker response.

## Quiet row checks

Use [shared/row_check.lsrk](shared/row_check.lsrk) with the frozen
`ClRow`, `ClTyping` and `ClBroken` from [types.lsrk](types.lsrk).
[stage_row_check](oracle/shared.py) selects `cl_rows_service` and its
dependencies from design_rows into `row_ops.lsrk`. Keep one
`ClRowCheck` per selected row per design, including the lazy before
batch. The context owns the checked design, font declarations,
attribute, source spans and diagnostic storage.

Call `cl_row_check_begin` with the context and row ordinal, the row,
its computed typing or default scope and shapes, the tag target, the
inherited verdict and the ancestor and physical counts. Keep the
same name, ordered ancestor font IDs and physical StyleIds until
publication. Pass these to `cl_row_check_next` in phase 0. A return
of zero is an immediate pass. All ones refuses the request. Otherwise
reply exactly once with the generation, serial and operation using
`cl_row_check_reply`. Supply 4294967295 as error on success.

| Operation | Input and completion |
|---|---|
| 8 and 9 | Resolve the ancestor or element ClFonts at input with font_use. Return the element's use list ID for 9. Use a valid ID for an empty list. A failed read defers this row. |
| 10 | Visit leaves of the attribute at input. Reply with one for all numbers or zero otherwise. |
| 2 and 3 | Resolve tokens_named for type or family. Family uses no font list. One means named, zero defers the row. |
| 4 | Expand the component at part, then check its literal with the single StyleId at input. Stop on the first failure. |
| 5 to 7 | Check the attribute at input with all physical rows, using its computed type and typing, literal number or literal string respectively. |

For a component, token or style error return the diagnostic ID and
its physical span ID below 4294967293. Phase 2 means pass, 3 deferred,
4 failed. In those phases use `cl_row_check_publish` with a verdict
array initialized to all ones and a private broken arena. It emits
the span or reserved verdict expected by `cl_rows_review` and appends
a `ClBroken` for a diagnostic. Short capacity leaves both outputs
unchanged. Phase 5 is sealed. See [the cases](shared/row_check_test.lsrk).

## Component signatures and thunk comparisons

Stage [shared/equality.lsrk](shared/equality.lsrk),
[occurrences](shared/occurrences.lsrk), [expansion](shared/expansion.lsrk)
and [base table](vendor/base/table.lsrk). Use `stage_equality` in
[oracle/shared.py](oracle/shared.py) to select the component group's
signature and thunk functions into `equality_ops.lsrk`.

* `cl_shape_classes` compares full ordered type signatures. Follow
  [the type projection](components/oracle/adapter/type_rows.rs)
  for preorder kind words, arities and canonical names. Pass an
  exclusive token end and one output word per signature. Repeated
  ends represent empty signatures. K returns the first matching ID.
* `cl_equality_begin` binds a `ClEquality` to a generation, document
  and revision. Supply triples of instance, canonical span and owner
  in thunk order, four u64 scratch words per thunk, and one u32 each
  for predecessor and class. Keep these arrays private to the job.
  While status is 1, compare the expressions of the two original
  thunks at left and right with the syntax provider. Echo the pair
  and lease to `cl_equality_reply`. The provider must implement full
  Expr equality including nested spans. K chooses the next candidate
  and assigns the class. Replayed and stale responses are refused.
* At status 0 use `cl_equality_finish` with the original triples and
  computed classes. Result zero seals the job at status 3. Read the
  predecessor column as one-based links, zero for the first entry
  and 4294967295 to skip a duplicate in its owner. Result 2 requests
  capacity and 5 means invalid input. Discard failed output.
  [The tests](shared/equality_test.lsrk) cover collisions, duplicate
  chains, distinct owners, empty signatures and stale answers.

## Component identity and contextual naming

Import [component_names](shared/component_names.lsrk) with
`stage_component_names` from oracle/shared.py, shared types and
vendor/base/text.lsrk. Keep the arena, canonical UTF-8 bytes, exclusive
ends by ID, package order and export IDs together for one file generation.

* Call `cl_component_names_add` in checked component order. Pass
  4294967295 for a missing identity. Empty text has a real interned ID.
  The result is the ordinal or 4294967295 on invalid input or allocation
  failure. A successful row stores the exact anatomy flags from
  `cl_check_anatomy` (1 library, 2 slot, 4 parts).
* `cl_component_package` returns the first package ID whose bytes plus
  slash prefix the identity. No match or a stale reference returns
  4294967295. Package membership is independent of export status.
* `cl_component_def_name` writes the base spelling with context bit 1
  for a11y and bit 2 for popover. It returns the length or 4294967295
  on failure. Discard a failed destination. The [tests](shared/component_names_test.lsrk)
  include the component group's sixteen context vectors.

## Asset byte and row windows

Import [asset_windows](shared/asset_windows.lsrk), types.lsrk (ClRequest
and ClCompletion) and vendor/base/text.lsrk. The storage owner retains
the original data for the lease. A window is a read on this stable
storage, including private output ready for its consumer. Perform short
file reads and retries before offering the window.

1. `cl_window_begin` takes the generation, last issued serial for the
   handle, logical length, range start and size. For bytes use stride
   zero and select binary or UTF-8. For packed u32 rows the three
   lengths count words. Use the row width in words as stride. Start
   and size must be aligned. An empty range finishes immediately.
2. `cl_window_issue` takes available page capacity in the same units.
   On 1 dispatch state.request once, op 3 with flags 0 binary, 1 text
   or 2 packed words. Return 7 needs a larger page. Never reuse a
   serial in the same handle generation.
3. `cl_window_offer` takes the echoed completion, exact page and an
   empty slice for the other payload. At 2 lend just the first
   state.used units at request.offset. A split scalar is requested
   again at its first byte. Keep all pending output private.
4. `cl_window_release` echoes generation, serial and page ID. At 0
   request another window. At 3 publish a completed result. Cancel
   in offer or release (4). A provider failure returns 6 with error.
   Invalid operations return 5. Mismatched replies leave the request
   outstanding. A terminal phase 5 rejects malformed input. Drop the
   provider loan on every terminal path.

The [tests](shared/asset_windows_test.lsrk) cross the u32 boundary,
finish at u64 maximum and split a four-byte scalar at each interior
position. Consumers requiring an entire SVG, WAV or other contiguous
unit still need their own streaming algorithms.

## Asset declaration indexes

Stage [asset_catalog](shared/asset_catalog.lsrk) with font_store.lsrk,
types.lsrk and vendor/base/table.lsrk. Keep the names, generation,
ClResolved, ClTarget and ClFontStack arenas, the two ordered lists
and an even-length u64 index together. Allow two words per unique
(kind, ID) pair plus spare capacity.

* Call `cl_catalog_build` on a private candidate with the empty text ID,
  all written names, resolved icons, one export bit per resolved icon,
  target and font rows, empty used list and a copy of prior refusals.
  For a clear start a new generation with empty icon and refusal lists
  and the new targets. For replacement rebuild from the final maps.
  Publish only a live result. Discard failed candidates in full.
* `cl_catalog_find` returns the first matching ordinal or 4294967295.
  Kinds 0 and 1 address resolved names and nonempty SF names. Use 1
  with the suffix ID for an sf/ reference. Kinds 2 and 3 address
  used and refused spellings, 4 a target. Kind 5 uses the folded
  member ID and 6 the exact list ID. Kinds 7 and 8 select just
  declared fonts by folded and original ID respectively. Preserve
  the original map iteration order when importing existing stacks.
* After appending stacks with `cl_font_store_add`, call
  `cl_catalog_fonts` before lookup. Discard an invalidated candidate
  on failure. The original ClDeclaredFont and face range stay in the
  stack arena. Keep file observations alongside the font snapshot.
* Use `cl_catalog_mark` with the matching list. Refusals append even
  on a repeat. Literal uses append once. Use 4294967295 with the used
  list for a computed source. Call `cl_catalog_kept` for each resolved
  row in order. The [tests](shared/asset_catalog_test.lsrk) include
  duplicate exports, a cleared generation and separate cache lookups.

## Asset reads and publication

Import [asset_read](shared/asset_read.lsrk) with types.lsrk. Use
`stage_asset_read` in oracle/shared.py for the existing assets group
operations. Allocate ten u64 job words and an empty ClAssetPage arena
per read. Keep these private with the ClAssetRead value until release.

1. `cl_asset_read_begin` takes a unique nonzero read generation, path
   ID and package root ID. Use 4294967295 as the root only for an
   admitted ordinary path. Package reads run the assets confinement
   checks. At status 3 dispatch exactly the current ClRequest.
2. Echo the generation, serial, handle, count and data ID in ClCompletion
   to `cl_asset_read_reply`. Open supplies a nonzero handle on success.
   Metadata supplies the first and second identity words. Supply the
   canonical path ID on resolving a package file, then the actual path
   and root spellings on resolving the root. A nonempty read supplies
   the retained page ID. Error codes are 0 success, 1 missing,
   2 interrupted and 3 other. The provider retains the actual error.
3. On 3 execute the next request, including cleanup. Continue through
   the matching reply even on cancellation. A stale completion returns
   5 and leaves the pending operation intact. The first failure wins.
   Status 1 reports a failure (reason 1 missing, 2 leaves, 3 failed),
   4 reports cancellation. Release every private page on either path.
4. Only status 0 permits `cl_asset_publish`, once. On success transfer
   the page ledger with its backing loans to the output owner. The
   length is in bytes. Use page offsets in order, then release all
   loans. A storage failure also requires release of the incoming
   page that could not be retained. [Tests](shared/asset_read_test.lsrk)
   exercise interrupted reads, cancellation, stale replies and errors.

## Checked paths and route guards

Import [route_lower](shared/route_lower.lsrk) with stage_route_lower
from oracle/shared.py. The sibling uses contract-types' real
ct_routes_expand_path, exact-route, the attribute guard functions and
the tags stream. Keep one immutable checked file, scope and builder.

* Call cl_route_path with the typed argument, kind and route loans in
  [the type provider's order](../types/routes/oracle/path_input.rs).
  Retain the output bytes with the new ClRoutePiece arena. A zero high
  word succeeds and the low word is the byte count. All ones needs
  capacity. A high word of 0xfffffffe refuses malformed input. Otherwise
  preserve the diagnostic bytes and site packed by the provider. For
  high word 8*i+6, infer argument i (the value for a named argument),
  update its carrier and display range and retry. Discard failed
  candidates before touching the builder.
* Process successful pieces in order. Kind 0 interns the indicated text
  range. For 1 compile the original positional argument, for 2 compile
  the named value. Input zero belongs to the route literal. Use
  cl_route_encoding with the expression compiler's actual string/enum
  and string ID flags. Apply bit 1 for ToString, 2 for EncodeRouteSegment,
  4 for EncodeURIComponent and 8 for Concat after the first piece.
  The stored ops use the type checker's carrier.
* For each route call cl_guard_begin with capacity for two schedule
  words per row and one plus three ledger words per scheduled pair.
  At phase 1 compile the ancestor condition named at schedule[cursor]
  and give its actual code range to cl_guard_code. This advances over
  duplicates only after interning. At 2 pass guard_root_resources
  replies and the borrowed field streams to cl_guard_resources.
  The returned length includes four words for hold slot index,
  pending offset, local-field flag and label byte length, then Plan
  resource ordinals. All ones refuses or needs capacity. At phase 3
  apply route_guard_full to state.row and acknowledge exactly once
  with cl_guard_committed. Phase 0 finishes. Status 5 rejects a
  mismatched operation or invalid chain. Abort on compiler or builder
  failure. See the [consumer tests](shared/route_lower_test.lsrk).

## Termination warning callback

Import [term_emit](shared/term_emit.lsrk), types.lsrk, messages.lsrk
and vendor/base/text.lsrk. stage_term_emit in oracle/shared.py supplies
the warning ID writer from term. Use cl_emit_warnings once on a
successful cl_termination_check_warnings result with the original
scratch words and text. Pass a root row followed by the spans in
the order of the 18 mapped and checked tables. Each row has six words
for the original handle, source, line, column, end column and expression.
Offset 0 or 1 refers to root. Offset 41 starts the other spans.

Keep the findings, u64 site cells, messages and byte arenas in the same
generation. Each ClTermFinding contains a ClTermSite and message index.
Use the payload offset for the site ID and, only for tag 3, read the
handler ID from the next cell. The message owns both texts and the
original span identity. The callback preserves the term group's order
and deduplication. On false all four outputs keep their previous lengths.
[Tests](shared/term_emit_test.lsrk) include both warning IDs, mapped and
fallback sites, handler pairs, invalid links and interrupted batches.

## Written parameter ranges

Vendor [shared/param_ranges.lsrk](shared/param_ranges.lsrk) with the
CLI parameter siblings. ClParamLine retains the resolved ClCliFold,
including its ClParamToken, range status and source ordinal. Seed one
byte per canonical name with the resolver hits and authored parameter
names. Pass (design name, word read) pairs to cl_range_reads. For each
resolved line in order, cl_range_line takes those word IDs and triples
of nonzero Forma design probe handle, line and column, base before whens.

Start cl_range_begin with the input generation. cl_range_next returns the
number of chosen handles and their owning line indices, zero at completion
or u32 max on refusal. Supply that prefix to Forma and call cl_range_reply
once with the generation, serial and fold status. Dependent lines run
alone. Independent lines run together by value ordinal, retrying failed
batches one at a time. Pass each finding and its original ClParamValue to
cl_range_error. It retains kinds 1 (forma-param-range) and 2
(forma-range-unit) in stable source order. The caller retains declaration
errors and owns the referenced messages and probe designs.

## Checked thunk index

Use [shared/thunk_index.lsrk](shared/thunk_index.lsrk) with the component
signature and equality siblings above. Copy the syntax [document](vendor/contract/syntax/shared/document.lsrk)
and [expanded](vendor/contract/syntax/shared/expanded.lsrk) files, and
copy [syntax equality](vendor/contract/syntax/shared/equality.lsrk)
unchanged as syntax_equality.lsrk beside lower's equality.lsrk. Run
stage_thunk_index in oracle/shared.py for the sites coordinate index.

Call cl_thunk_index with a sealed CsExpandedView, its original lease,
entries, thunk arena and the document cells, ranges, edges and text.
Keep the u64 job generation and document ID with the result. For n
thunks, reserve 4n coordinate words, n or more index words, 3n triple
words, n class words and n predecessor words, all u32. Use the same
4n u64 slot reservation as cl_equality_begin. Return 2 requests space,
5 means invalid input. Discard scratch on failure.

On zero, predecessors are one-based links per instance and span.
Zero starts a chain. A reserved predecessor skips an equivalent
expression for the same owner. Class IDs stay private to that pass.
The four span coordinates exclude the private expression occurrence.
Owners retain distinct arm IDs. [The cases](shared/thunk_index_test.lsrk)
open a syntax file, add and publish real thunk rows and exercise these
comparisons, short buffers and invalid views.

## Folded state sources

Use [shared/fold_sources.lsrk](shared/fold_sources.lsrk) with types.lsrk
and fold_ops.lsrk from stage_fold_sources in oracle/shared.py. Allocate
one Arena[ClFoldSource] per element and generation. Call cl_fold_write
for each expanded longhand in checked (1), then disabled (2) order.
Keep the interned longhand ID separate from the written row bytes.
The base ID refers to the written name and span. Class choices come
from the state-prefixed written name. Use u32 max for absence.

Each write records the frozen ClFold and one predecessor. Its parts ID
indexes the current history entry. For mapped rows the selection ID
indexes the same entry. For an unmapped row a supplied base selection
is carried through. A metric removes written attribution while retaining
the earlier selection. The low action bits preserve the base (1) and
written row (2). The yes ID denotes the longhand value (32) or selected
class choice (64). The no ID denotes an existing selection (4), written
base (8) or unwritten span (16). With bit 4 set, a predecessor gives
the earlier selection in this history. Without a predecessor this
ID refers to the external base choice.

cl_fold_latest returns the most recent contribution to a name.
cl_fold_heads returns the surviving longhands in final order.
cl_fold_parts returns the full contributing chain in source order.
Both list functions return a count, or u32 max for invalid or short
scratch. For cl_fold_select lend the chosen branches, their candidate
and input lists and the false branch expression to the sites selection
walk. The new condition precedes both input lists. [The tests](shared/fold_sources_test.lsrk)
cover source suppression, class overrides, repeated rows and rebasing.

## Folded parameter probes

Vendor [shared/param_folded.lsrk](shared/param_folded.lsrk), the frozen
[types.lsrk](types.lsrk), [folding.lsrk](vendor/forma/shared/folding.lsrk),
[checksum.lsrk](vendor/base/checksum.lsrk) and
[table.lsrk](vendor/base/table.lsrk) together. The params group owns
the following buffers for one checked design generation.

* Pass the intact `FormaFoldings` book and its byte loan to
  `cl_folded_index`. Select the exact design and override probe IDs.
  Provide two u32 buckets per value or icon in the selected fold.
  A zero header means absent, refused or short. Only finished probes
  are eligible. A short bucket loan is unchanged. For a refused probe
  read the diagnostics with the Forma error accessor.
* Keep the returned `ClParamFolded`, the buckets and the book together.
  `ClFolded.tokens` and `ClFolded.icons` are starts in that loan.
  `cl_folded_find` selects the first matching value by name and tuple.
  Use tuple u32 max for icon membership. A miss returns zero. A hit
  returns the exact Forma row offset, including the original numeric
  bits, kind and CSS. No text conversion precedes the range comparison.
  Release the index with its generation.
* For each `folded_in` call, use one immutable UTF-8 pool for parameter
  and override names. Pass (byte start, byte count, span ID) triples
  to `cl_folded_overrides`, with two u64 words per distinct override
  or more. Give it private storage, discard that table on false and
  retry with enough slots. A duplicate keeps the first span.
  `cl_folded_site` takes the same pool, table, a parameter name range,
  the default span and a written span or u32 max. Its low word is the
  chosen span. Its high word is one when the parameter needs range
  checking and zero when the separate written-value pass checks it.
  All ones indicates an invalid lookup. The written span takes priority.

The [probe cases](shared/param_folded_test.lsrk) include an interleaved
icon, shared names, collisions, negative zero and duplicate overrides.
The upstream Forma producer still has to check the materialized design.

## File token caches and row candidates

Import [file_tokens.lsrk](shared/file_tokens.lsrk) with types, design,
the syntax document loan and their dependencies. Run
`stage_file_tokens(work)` in [oracle/shared.py](oracle/shared.py) for
the token_ops sibling. It selects the original declarations for
params, tags, state parsing, Forma, base cursors and style admission
from the same production sources as the combined library.
[The consumer](shared/file_tokens_test.lsrk) shows both params calls.

* Call `cl_file_tokens_new` once for an authored file and its carried
  rows handle. Use the same nonzero generation for the syntax lease
  and design state. The cache and byte arena belong to this job.
  Both lazy handles start at u32 max. Initializing one leaves the
  other untouched.
* At design phase two, call `cl_file_tokens_names` with declaration
  pairs in design order and the matching Forma kind bytes. Each pair
  has two little-endian u32 lengths followed by key and value bytes.
  Provide two selection words per declaration and temporary space for
  the resulting pairs. The params operation selects original ordinals,
  skipping param names. An eligible motion fold zips the two inputs.
  A fresh check with different counts preserves names with empty kinds.
  Failure publishes nothing and rolls back appended bytes.
* After publication use `cache.at(file.source.tokens)` for the designed
  and parsed flags. `cl_file_tokens_read` copies the saved pairs into
  scratch and returns the length or u32 max. Give only that prefix to
  `cl_var_tokens_rewrite` and `cl_var_tokens_refusal`. For the latter,
  `cl_file_token_kinds` takes the original attribute and tags expression
  loan. Its result has the same length convention. It strips one syntax
  state, handles motion and fonts, then selects the kinds admitted by
  any physical row. The keys follow Forma order with empty values.
* Pass the used triples from `cl_var_tokens_scan(own: true)` and the
  same syntax document to `cl_file_tokens_own`. Reserve two u32 buckets
  per triple. Retain the initialized buckets, cells and entries unchanged
  for this file. `cl_file_literal_find` returns the first matching span
  node or u32 max. Line, start and end column and source identify a
  span. Changing occurrence alone keeps a match. Discard these loans
  on a generation or revision change.

## Element attribute callback

Use [element_attrs.lsrk](shared/element_attrs.lsrk) with the original
syntax document and contract-types checked siblings. The
[example](shared/element_attrs_test.lsrk) opens the syntax tables and
publishes a file before reading a component view.

1. Supply the view's node IDs in order, for example from repeated
   cs_component_view calls. Give `cl_element_begin` empty request
   storage, a live document and either an empty checked slice for a
   plain view or the seven-word sealed checked loan for its expansion.
   Phase one means the entire traversal succeeded. Its count covers
   Element attributes only, in preorder. Use arguments stay outside the
   callback. Each row has its parent, local ordinal and full CsAttrView.
2. Keep the entries, links, cells and text pools alive. Supply each
   `cl_element_reply` in order with the current lease and index.
   A changed value needs a separate syntax Attr, with the original name,
   site and written flag. Use u32 max for unchanged. Supply zero or more
   pairs of syntax span node and job string ID. A refusal ignores all
   its proposals. Failed allocation rolls back only the pending reply.
   Keep the private fallback arena until the whole pass is committed.
3. Give `cl_element_publish` a copy of the input lease and an empty
   destination arena. On success phase two exposes the accepted rows
   and their fallback ranges. Only a nonzero changed count produces a
   new document revision. Retain the same expansion and type handles
   with the new entry table. The original entries remain available.
   Use separate attribute IDs per occurrence and private replacement
   IDs. The writer refuses conflicting aliases and uses the syntax
   owner's cycle check. Distinct attributes can share an expression.
   The caller still selects carried candidates, computes replacement
   bodies and deduplicates fallback spans across accepted attributes.

## Parameter source parts and scoped text visits

Use [param_visit.lsrk](shared/param_visit.lsrk) with the syntax
document, [occurrence index](shared/syntax_index.lsrk) and its
occurrences dependency. For a sibling build call stage_param_visit
in [oracle/shared.py](oracle/shared.py) with the scratch directory
and the library from params/oracle/join.py. It selects the original
word scanner, token spelling, scope formatter and byte helpers into
rewrite_ops.lsrk. The production join already supplies those bodies.

1. For one image source lend the action prefix returned by
   [cl_params_parts](params/parts.lsrk), the same syntax revision and
   the source expression's occurrence index to cl_param_source_parts.
   Use an empty Arena[ClParamPart]. Each result names one complete
   subtree by a half-open occurrence range. A data subject is a
   computation. Symbols can carry values. The view walk skips URLs.
   Set everything for the all-reads walk to receive URLs as data.
   Bad lengths, invalid branch actions and interrupted appends leave
   the result empty.
2. At a literal or template text call cl_param_at with that part,
   the current occurrence, the component ID and the inherited bits
   from [cl_params_visits](params/visits.lsrk). Bit zero permits a
   value and bit one marks a quoted hole. Flags hold the left and
   right glue bits and initial quote at bit eight. A stale selection
   returns generation zero. For a plain default or option use
   ClParamAt with its original span, value true, quoted false and
   zero flags.
3. Pass cl_param_visit the matching generation and component, the
   effective identity, concatenated declared names and their exclusive
   byte ends. An explicit empty identity stays empty. Supply a hits
   buffer for the quote and two words per match, a private output
   buffer and an Arena[ClParamIssue]. The returned length selects the
   replacement text. On 4294967295 discard the scratch bytes. Earlier
   issues survive and the failed visit publishes none.
4. Keep each original literal with its issues. Use cl_param_message
   with the display name and original text, a place buffer and a
   message buffer. Emit the value issues in encounter order as
   forma-param-unknown, then the computation issues as
   forma-param-scope, at their saved spans. Each output is a byte
   length or 4294967295. See [the cases](shared/param_visit_test.lsrk).

## Collection diagnostic arguments

Import ClCollectionArgs, cl_collection_args and cl_collection_report
from [collection_args.lsrk](shared/collection_args.lsrk). Stage
collection_ops.lsrk with stage_collection_args from oracle/shared.py.
Use [messages.lsrk](shared/messages.lsrk), types.lsrk and base text
beside it. The parent already contains both source groups.

Pass the packed cl_check_collection or cl_col_axis refusal, generation,
row flag, inferred key kind and keep-mounted kind to cl_collection_args.
For later template, nested and inset checks use codes 27–34 from
[the collection formatter](collections/refusals.lsrk), with the
zero-based authored attribute ordinal in the high word when relevant.
The caller owns one pending record per refusal. Skip a successful check.

cl_collection_report accepts six span words per site. Supply the syntax
ID followed by the five ClDiagnostic coordinates, first for the container,
then the key, then every authored attribute. Supply concatenated attribute
names and exclusive byte ends in that order. Also pass the tag, key type
display bytes and a private message scratch slice. The selected ID and
text go into the job's ClMessage and byte arenas with the original span.

* Missing bounds and template errors use the container. Typed reorder
  errors use the key. Attribute errors retain the exact occurrence.
* Edge events use cl_vocab_collection_edge_refusal. The remaining
  messages use cl_col_refusal. The [consumer cases](shared/collection_args_test.lsrk)
  compare all 34 public IDs against the group adapter mapping.
* Success returns the message index and consumes the pending code.
  On 4294967295 discard the scratch contents. Both arenas and the
  pending record retain their previous values for retry.

## Active element and target

Import ClElementScope, ClTargetFrame, ClTargetChoice and the
cl_target functions from [element_scope.lsrk](shared/element_scope.lsrk).
Stage types, pool, base text and checksum. Use stage_element_scope(work)
in oracle/shared.py for element_ops.lsrk, which selects the original
attributes, controls and tags operations for the sibling consumer.

* Begin with the job generation and builder ID. Use one empty
  Arena[ClTargetFrame] per scope. Enter with the active parent
  (4294967295 at the root), element, surface instance, fonts,
  ClTyping, tag and control IDs from the job's pool, and the admitted
  binding range. Use 4294967295 for an absent control. A failed
  enter leaves the parent active and returns the absent ID.
* Pass the active ID and the borrowed tag and control bytes to
  cl_target_current before reading the frame. Use an empty control
  slice when absent. On success the frame lends its element, instance,
  fonts, typing and binding range to typed_value and check_style.
* cl_target_select first dispatches the six special binding routes,
  then calls the valued target catalogue on its expression triples.
  A missing frame in the reply means failure. Action zero is unknown,
  1–6 are the cl_attrs routes, 7 selects a descriptor and 8 is an
  empty style reset. ClAttrTarget.payload holds the catalogue ordinal.
  Call cl_tags_entry to read its bytes again. Apply the attribute
  group's inherited filter and title override at their normal stages.
* cl_target_handler re-reads the selected event into the event loan.
  It runs the early control-specific checks before action lookup.
  cl_target_placeholder uses the same resolved control for field
  checks. The group operations retain their result conventions.
  Leave only the active frame. Its parent becomes current again.
  Keep frame IDs and their pool private to the job until release.

## Layout and style host traversal

Import cl_host_targets and cl_host_walk from shared/host_rows.lsrk,
alongside shared/views.lsrk. For direct imports use
`stage_host_rows(work, service_source())` from oracle/shared.py
to stage host_ops.lsrk. The production join uses the group sources.

* Give cl_host_targets the name bytes and the first three words per
  target from cl_icons_targets. It appends each name and Target::described
  after start in the shared text loan. Allow origins scratch for the
  concatenated origin strings of the largest target. The returned end
  bounds text and each output quartet holds name and description bounds.
  The input may be empty. Reserve 4294967295 as the failure result.
* Call cl_host_walk on a sealed ClViewRow component. For element
  source ID i, elements[4*i..4*i+4] holds tag byte bounds and the
  half-open range of own attributes. Supply the original five-word
  attributes, expression triples and class ranges for cl_control_roles_all.
  Details have four words per original attribute in that order. Give
  the two word offsets in the separate tags expression stream, line
  and written bit. Both projections use the same UTF-8 loan.
* Lend index scratch for the view width including lists and ids for
  the largest expanded element. On success the high word counts nodes
  and the low word counts projected attributes. An all-ones result
  invalidates every output. Take five words per node, seven words per
  attribute and one SVG containment byte per node. A branch has empty
  tag bounds. List events have no output node. The attributes retain
  original span IDs, including duplicates. Pass the resulting prefixes,
  tag expression words and span coordinates to cl_style_hosts_undrawn.

## Collection origin job

Use shared/origin_job.lsrk with types.lsrk and the unmodified
contract/types/shared/checked.lsrk. For an isolated import use
`stage_origin_job(work, service_source())` from oracle/shared.py.
The production join uses collections directly.

1. Open a ClOriginJob with cl_origin_open after selecting a single
   declaration. Use the same sealed CtFileLease, builder, origin
   handle and private tables through the last completion. Use
   4294967295 for an absent partition, callback or subject ID.
2. cl_origin_prepare takes the collections read and sorted write
   tables, one subject ID per write, and the original statement events
   and span words. Lend 2n+1 read index words, three stack words per
   nesting level, exactly 3+2w slot words for w writes, nine work
   counters, drafts and at least four bucket words. Failure leaves
   the job unpublished. On code 1 use slots[0] for the refusal span.
   On success use slots[1] for Add and job.named for the outcome count.
3. cl_origin_named returns the write ordinal above the interned result
   name in first-use order. The all-ones value means missing. Keep both
   slot planes with the sealed tables. cl_origin_read writes the subject
   instructions. cl_origin_draft returns the type ID below a fresh bit.
   On u64 maximum minus one keep drafts, double the bucket count and
   retry with a fresh zeroed index. On maximum discard the attempt.
   Drop the job on a failed append to the builder.
4. Call cl_origin_finalize with the generation, builder, serial and
   completion 4294967295. Status 3 lends the same private Plan to the
   pending callback exactly once. Complete with zero for success or a
   nonzero error handle. A cancellation during a loan also waits for
   this reply. Status 1 publishes job.refusal, 4 discards the job and
   5 rejects a stale or repeated request. Only zero admits the header.
5. cl_origin_header consumes the six window words and the order and
   authority selection once. Lend eight output bytes and nine work
   counters. Use the result with Plan's checked CollectionPlan operation
   when published. No encoded account is available from the header alone.

## Dataset binding writer

Import shared/dataset_writer.lsrk and the same Plan records and
ClBindingBatch as the binding pass. For standalone imports use
`stage_dataset_writer(src, work, service_source())` from oracle/shared.py
with the staged bindings, records, rows and tables siblings.

* Give cl_dataset_bindings a fresh meta buffer and no prior replies.
  Call cl_dataset_write_begin on status 3, or 0 for an empty row.
  Retain its selected key bytes and immutable order throughout the call.
  Keep a fresh body, label and patch arena with the writer. Revision
  identifies the checked type table. Generation, builder and scope
  identify the lowering job.
* In phase 1 call cl_dataset_write_key with the Plan's string pool.
  The result is the attribute to compile or 4294967295 on failure.
  In phase 2 emit that expression on the writer's PlanAsm and body
  with the same labels and patches. Leave off Return and retain the
  updated assembler. Call cl_dataset_write_reply with the actual type
  ID. Status 3 requests another key, 0 permits finishing, 1 preserves
  a compile error or invalid scalar, 5 rejects a stale reply.
* In phase 3 call cl_dataset_write_finish with the same private
  builder's code pool and element batch. It writes NativeProps, fixes
  label references, appends Return and interns the body. The result
  names the admitted Code. Phase 4 has already attached property 219.
  Phase 0 drops the private attempt. Publish the entire element batch
  once with cl_admit_bindings and use plan_builder_node_attached to
  consume its range.

## Vocabulary and style hints

Use shared/hints.lsrk and the frozen types sibling. For isolated
imports generate hint_ops.lsrk with
`stage_hints(work, service_source())` from oracle/shared.py.

* cl_hint_tag returns the original tag descriptor for a builtin or
  module. Zero means absent. cl_hint_open returns the data or module
  note when applicable. It asks transforms for the module predicate.
* cl_hint_refusal takes the original name and five span words.
  Lend payload of at least four bytes plus the name, two diagnostic
  buffers and storage for the combined message table and output.
  It creates the synthetic written Boolean, calls both lint providers
  and removes duplicate hints. A returned length of 4294967295 means
  failure. Discard all scratch on failure.
* cl_hint_class accepts the same style, name, text and expression
  triples as cl_styles_class_check. It resolves placeholder, CSS and
  active migration requests directly. Lend separate hint and output
  space. Zero accepts. Kind 4 in the high word reports a refusal
  with ID, NUL and message in the low word's byte range. An all-ones
  result invalidates the loans.

## Scale columns

Use shared/scale_batch.lsrk with types.lsrk and the scale_ops.lsrk
sibling from `stage_scale_batch(work, service_source())` in
oracle/shared.py. The main library already joins those definitions.

* Start cl_scale_new on the current design generation. Declare each
  name with cl_scale_declare. cl_scale_lookup borrows this prefix for
  cl_scale_values. The prefix is immutable after the first tuple.
  Lend a fresh batch for each token, one stable byte buffer and an
  empty Arena[ClScaleValue]. Drop them together.
* Use cl_scale_input with the same generation, a span ID and kind
  0 for other, 1 length, 2 box shadow or 3 text shadow. Pass the
  original UTF-8 bytes to cl_scale_by_column. Each successful call
  adds one row. The range source to columns holds the authored value
  and columns to end holds the column pairs. Each pair takes eight
  length bytes plus both strings, including the initial tuple pair.
  A false return leaves the arena and committed prefix unchanged.
* Lend request space for the input, four plan words and one reply per
  fold. Allow one fold for a length or input bytes divided by eight
  for a shadow. Add six bytes per fold to the input size for expr
  and 64 per fold for css. Size scratch for the larger of expr plus
  32 and css. Discard these temporary buffers after the call.
* cl_scale_distinct returns a count of range pairs relative to
  data.tail(batch.declared). cl_scale_location writes the first
  matching tuple's host list. A row with status 1 failed a fold
  and status 2 failed the shadow codec. Its column is zero-based.
  Pass the row to cl_scale_message with paint space for its invalid
  text. The message ID is forma-kind for a length and
  forma-base-expression for a shadow. Zero bytes means no refusal.
  A query result of 4294967295 means invalid input or short storage.

## Keyframe names and timing tokens

Import shared/frame_names.lsrk with the unchanged Forma folding
and Plan records and builder siblings. Generate motion_name_ops.lsrk
with `stage_frame_names(work, service_source())` in oracle/shared.py.

* Use one cl_frame_names per generation and private Plan builder.
  Pass cl_motion_load the immutable Forma book, bytes, design and
  probe of the checked motion input. Keep the token buffer through
  substitution. Lend its first size bytes to the params and graphics
  readers. A short buffer leaves the handle unpublished.
* Use cl_motion_reserve before lowering each declaration. Retain the
  same name storage and three words per declaration until the job
  ends. Zero reserves the declaration. A positive diagnostic length
  reports a duplicate. All ones refuses the request.
* Pass cl_motion_admit the outstanding span, original generation and
  builder, cl_svg_declare_keyframes result and rendered bytes. Cancel
  after an earlier diagnostic. Status 1 drops that declaration, 2
  requires discarding the private builder and 3 leaves a pending
  request for a corrected reply. Status 0 commits the Plan row and
  publishes the name and property mask. Keep names through end and
  decls through three times count for cl_svg_motion. cl_motion_find
  returns the property mask or all ones for an unknown name.

## Motion substitution and sites

Use shared/timing_sites.lsrk with types, the syntax document, the
shared syntax index and occurrences. Generate timing_ops.lsrk with
`stage_timing_sites(work, service_source())` from oracle/shared.py.

* cl_timing_begin takes the published syntax lease, builder ID and
  byte size of the immutable timing table. Start three empty arenas
  for ClTimingEdit, ClMotionSite and token offset words.
* Call cl_timing_visit in source order for each ClSyntaxUse attribute.
  Lend the same entries, cells, ranges, edges and text used to build
  that index. A component name string ID denotes a read-only argument
  with variable names already resolved. Otherwise pass 4294967295.
  Lend one offset word plus the number of timing tokens and output
  space for all rewritten text, including temporary argument text.
* A failed visit restores all three arena lengths and the committed
  byte bound. Each edit addresses its occurrence and either the
  template part node or 4294967295 for a string. The edit borrows
  the half-open byte range start to end. A site's tokens field points
  at its count, followed by that many pair offsets in the timing table.
* Bind cl_timing_publish to the admitted plan and original lease
  before releasing the source revision. Publish replacement bodies
  through the params edit batch. Keep the original site, span and
  token tables alive while consumers read the plan.

## Atom style state

Use shared/atom_rows.lsrk with types.lsrk and atom_ops.lsrk from
`stage_atom_rows(work, service_source())` in oracle/shared.py.
Give each declaration a paint ID, a state loan of 13 words plus
four per paint row, byte storage and a measurement arena. Retain the
committed prefix when growing either loan. Use cl_atom_begin once.

* Call cl_atom_prepare with a ten-word plan and output scratch. The
  high word is 1 after successful storage, 2 for a pending color
  check, 3 for a parser diagnostic. The low word is the byte count.
  All ones refuses storage. For a color request, plan[1] selects
  the key suffix and plan[2] and plan[3] give the first ID and count.
  Preserve the same plan and payload until cl_atom_color consumes
  the result under the same generation, paint, attribute and span.
* cl_atom_measure returns a measure's source span. Fields 1 through
  3 store length in the high word and arena offset in the low word.
  Field 4 stores binary64 width bits. Field 5 stores the style bit.
  cl_atom_paint_rows lends the binary literal stream in state order.
* Call cl_atom_size to size the output of cl_atom_pack. On success
  pass the bytes to cl_styles_atom_insert. A width error retains
  the original width span. Phase 2 is a failed declaration, phase 3
  a packed one. Throw away the loans after registry publication.

## Vocabulary generation and editor checks

Import ClProfile from types.lsrk and the following operations from
shared/vocabulary_job.lsrk. The consumer in oracle/shared.py stages
vocabulary_ops.lsrk from the existing scanner and schema operations.

* cl_render_vocabulary takes tags.rs and two mutable byte slices.
  The first holds a candidate list and the second holds vocab.rs.
  With the pinned schema, lend 32768 and 17461 bytes respectively.
  A nonzero high word is the source line of the scanner error.
  The low word gives its reason (1 pattern, 2 capacity, 5 malformed
  or missing lookup). With high word zero, the low word gives the
  length or all ones on refusal. Only persist a successful result.
  The pinned schema supplies all defaults, hosts and image IDs.
* cl_editor_begin takes a generation, source and optional asset root
  (all ones for absent). Stage 0 parses, 1 checks types with tags::style,
  2 checks analysis and 3 lowers the checked program with the analysis
  and root. Use Web without site capture or a warning sink. Keep all
  three handles alive through the lowering reply.
* cl_editor_reply takes the same generation, source and pending stage.
  A successful reply supplies a live handle and no messages. An error
  supplies an absent handle and one message ID for stages 0 through 2
  or the ordered lower_all diagnostics for stage 3. Stage 4 is success.
  At stage 5 consume the first and count range from the diagnostics
  arena. Keep the text backing those IDs alive until display. On false
  the owner can correct the reply or enlarge the arena and retry.

## Owner operations verified at 31a620780c

* Use [component_lookup.lsrk](vendor/contract/types/shared/component_lookup.lsrk)
  beside lexical, inferred and checked. ct_component_begin reserves
  frame zero. ct_component_scope takes six counts in prop (including
  inject), slot, derive, resource, mutation and action order. Insert
  two synthetic pairs just before actions. Use ct_component_find
  and ct_component_child on that directory. ct_infer_occurrence
  returns a type, all ones for missing, 4294967294 for failed or
  4294967293 for invalid or conflicting data. Use the same scope
  when publishing a missing check.
* Stage [probe.lsrk](vendor/forma/shared/probe.lsrk) with
  [forma_probe_kernel.lsrk](vendor/forma/shared/forma_probe_kernel.lsrk)
  and Forma's existing design, folding, materialize, forma_parser
  and forma_types. Use the owner's [probe recipe](../../forma/EXPORTS.md#running-the-checker-for-lower).
  Pass the selected design and override probe IDs, materialized
  rows, bindings and vocabulary into forma_check_probe. On zero,
  grow storage and retry. A published error header has no fold.
  Use the previous length of the folding arena only upon success.
* Use the resolve entry in [api.lsrk](collections/vendor/kernel/style/api.lsrk)
  beside the consumer. ks_theme_table takes a distinct generation
  handle. ks_theme_put uses six words per row and borrows name and
  value bytes. Keep the thread ID and KsThemeBinding for the matching
  ks_theme_restore after ks_theme_bind. Use ks_theme_role_named or
  ks_theme_color with the actual profile table. ks_theme_color_reason
  gives the first failure. The parent stages this bundle once.
* [plan.lsrk](vendor/plan/shared/plan.lsrk) imports the same records as
  the builder. Keep the opened plan, declaration, sites and source
  data alive through plan_collection_save, plan_collection_save_paged
  or plan_collection_save_account. Supply the related text ranges,
  paging data or account partition for the last two. Follow the
  [owner's collection calls](../../plan/EXPORTS.md) and retain the
  ordered origin projection. An unsuccessful save publishes no bytes.

## Authored guard resources

Use [guard_names.lsrk](shared/guard_names.lsrk) with the syntax
document and guard_ops.lsrk staged by oracle/shared.py. The helper
takes the immutable CsAstLease, matching generation and revision,
the original Expr ID, and the six exact prefixes of the checked
postorder document. Use the authored File before substituting
expanded nodes. Supply a separate mutable u64 workspace and a
mutable byte destination. On a normal return, lend that many bytes
to cl_routes_guard_row as requested. The format is the attribute
stream with opaque kind, name length, zero value length and name
bytes. The names are unique in syntax order. Plan order belongs to
the group consumer.

All ones rejects a stale or invalid document, including a failed
document index. 4294967294 requests a larger work or output loan.
Neither refusal publishes bytes. The private syntax reader makes
the row-to-offset list first. Its bump cursor starts at 2 within
this call. Discard the workspace after use. The scope, resource
and derive traversal is the syntax owner's unmodified K code.

## Per-instance button decisions

Import ClTyping and ClControlPart from types, ClElementScope and
ClTargetFrame from element_scope, ClButtonDecision from anatomy_store
and ClInstancePart with cl_instance_part and cl_instance_part_find from
[instance_parts](shared/instance_parts.lsrk). Enter the target frame
with the actual occurrence, instance and ordered expanded attribute
range. Record the decision once in preorder before entering a child.
Supply the component, use ID (absent at the root), original node span,
native result and optional reason. Keep the original declarations and
the pending node and error pairs in the same generation. The log limit
counts decisions. A failed reservation leaves pending errors intact.

Use the returned row's decision.pending first. Then resolve decision.part
in the declared parts for the mark and the optional conflict. Lend only
the returned remaining pair count next time. A later instance may still
diagnose the same mark. Find a decision by generation, builder and frame
after leaving it. The caller owns all the borrowed stores until release.

## Checked calls

With ClOccurrence from occurrences, import ClCheckedCall,
ClCallArgument, cl_call_publish and cl_call_argument from
[call_edges](shared/call_edges.lsrk). Keep paired call and argument
arenas per expansion. Resolve the callee on the actual occurrence before
publishing. Lend ordered formal IDs from its declaration and direct child
argument occurrence IDs in caller scope. Capacity counts argument rows.
The call row holds resolution kind, callee, original span, body, caller
scope and argument range. Resolve the binding and argument by call ID
and zero-based ordinal. Unresolved calls, wrong children or scopes and
unequal arities publish nothing. An empty call is a real call with no
argument rows. This store does not compute a function summary.

## Retained row resolution

Use [scan_rows](shared/scan_rows.lsrk) with scans, ClDesignScan,
ClTyping, ClLowerCapture, ClRow and ClLeft. Keep the same expansion
generation across the scan owner, snapshot arena, grouped rows, range
directory and Left arena. Call cl_scan_rows_open once for the empty
context at index zero. On a fresh cl_scan_request append the grouped
rows, then call cl_scan_rows_commit in place of cl_scan_bind. Its limit
counts directory slots including zero. A failure leaves the staged rows
available for retry. Discard that suffix when cancelling a new pass.
On reuse, append nothing and supply the new binding. A stopped pass can
retain a scan without changing capture.rows or capture.left.

Resolve cl_scan_rows_find with the current ticket and scan ID. On success
its result indexes both the range directory and Left. Borrow the matching
Read via the range and the current Forma payload via state.bound. Call
cl_scan_row with a zero-based ordinal for the corresponding ClRow index.
Stale tickets, wrong generations, replaced scans and released handles
return CL_NONE. Grouped rows and all transitively referenced stores must
outlive the scan. Font checks still use the current design.

## Termination finding writer

[term_findings](shared/term_findings.lsrk) supplies cl_findings_write
after cl_emit_warnings. Pass first zero for a fresh batch or the previous
finding count for a new suffix. The output starts with the suffix count.
Each finding adds four u32 words in order, the tag, site ID, handler ID
(zero except for tag 3) and original span handle. Status 2 requests more
space. Status 5 rejects a stale generation, malformed site or invalid
message. Both leave the output untouched. Preserve the message and
payload arenas until the matching cl_messages_write has also succeeded.
