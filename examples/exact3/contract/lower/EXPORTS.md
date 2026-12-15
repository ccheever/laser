# Stable K services from contract-lower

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
