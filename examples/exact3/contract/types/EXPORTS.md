# Shared Contract type operations

Use the files below as siblings, importing each named type from
its defining file. Public record layouts stay fixed. The original
[handle schema](shared.lsrk) remains available to existing consumers.
No handle or byte range crosses its check's lifetime.

## Checked expressions from expanded K syntax

| Consumer | Operations | Files to vendor with the stores below | Lines waiting |
|---|---|---|---:|
| `contract/cli` | `ct_produce_begin`, `ct_produce_bindings`, `ct_produce_expression`, `ct_produce_checked` | [producer.lsrk](shared/live/producer.lsrk) and [computed.lsrk](shared/live/computed.lsrk) | 5,542 |
| `contract/analyze` | `ct_pattern_scope`, `ct_compute_occurrence`, `ct_pending_type`, `ct_advice_display` | The same pair plus [advice.lsrk](shared/advice.lsrk) and [component_lookup.lsrk](shared/component_lookup.lsrk) | 720 |

Stage those files as siblings of [checked.lsrk](shared/checked.lsrk),
[checked_shapes.lsrk](shared/checked_shapes.lsrk), [publish.lsrk](shared/publish.lsrk),
[inferred.lsrk](shared/inferred.lsrk), [lexical.lsrk](shared/lexical.lsrk),
[operands.lsrk](shared/operands.lsrk) and the syntax owner's
[document.lsrk](vendor/contract/syntax/2eb275736a/document.lsrk) and
[expanded.lsrk](vendor/contract/syntax/2eb275736a/expanded.lsrk).
Use one copy of each. The new operations write the existing seven-word
header, nine-word expression rows and seven-word refusal rows.

1. Finish expansion, including action roots if needed. Keep the active
   sealed view, document and all its arenas together. `ct_produce_begin`
   checks the lease revision and roots and returns 1 on success. Create
   the scope and shape stores for that generation. Use `ct_produce_name`
   for declaration and field keys. It returns the first document text
   range with that spelling, or 4294967295 on invalid input.
2. Install checked field types and parameters. Lend triples of canonical
   call name, namespace mask and checked return type for resolved calls.
   The mask bits are listed below. `ct_produce_bindings` computes states
   and derives in order in the newest component frame, including lifted
   state. For recursive declarations and context-dependent results use
   `ct_produce_expression` directly at each checker event with its type
   ID and namespace mask. K reads the expression body, span, reference
   and descendants and calculates purity and the external pages tag.
3. `ct_compute_occurrence` takes a syntax expression ID and scope and
   writes the subtree children first. Allow one order word and three
   walk words per expression. It handles scalar literals, identifiers,
   holes, some, primitive operators, equal-type ternaries, declared
   call results, named record construction and field access. It uses
   checked declarations. It does not validate general call arguments.
   A missing call declaration gives failed inference. Nested binders
   require explicit scopes. During the draft only `ct_pending_type`
   reads back a type ID. Missing, failed and invalid are 4294967295,
   4294967294 and 4294967293.
4. Pass `ct_pattern_scope` a normalized some pair or match pattern and
   its payload type IDs in order. Use the option item type for checking
   and Unknown for the analyzer's conservative bindings. Variant locals
   skip underscores. The return is a new frame, 4294967295 for short
   storage or 4294967293 for invalid input. Compute the receiver or its
   enclosing expression in that frame. Retain the frame ID for lookup.
5. `ct_produce_checked` inserts expansion refusals after `before`
   seven-word checker rows. Lend scratch and output space for both
   streams. Expansion code and message are syntax text range IDs.
   If the checker already merged or reprioritized diagnostics, pass
   its final stream to `ct_publish_finish` directly. Never insert the
   same failures twice. Only the final operation seals. Use
   `ct_checked_lookup` or `ct_advice_display` with the same occurrence
   and scope. Release with `ct_checked_release` after the last reader.

The expression, binding and finish operations return 0 for success,
2 for short storage and 3 for invalid inputs. Binding returns 1 for
failed inference. Computation or binding returns 4 when general
checker context is needed. An expression may successfully record a
failed type. Discard an incomplete draft before rerunning bindings.
A short finish leaves the draft open for a larger buffer. Do not
change the view revision while the lease is in use.

[The runnable example](oracle/test_live.lsrk) exercises both pattern
bindings and the CLI's actual retention and symbol readers. Run
`./check.sh live`. These operations cover selected inference paths
and checker events. The full-file driver still needs
[syntax services](NEEDS.md) and the remaining Rust checker.

## Existing checked event interface and Rust bridge

Use the [bridge](oracle/producer/bridge.rs) with the result of
`check_all` or `check_all_expanded`. It borrows the actual expanded
root, registered component and shapes. It projects states, derives,
provides, view expressions, route pages and their unbound operands.
[views.rs](oracle/producer/views.rs) enters loop, match, conditional
and let scopes before visiting their bodies. The loop key also sees
the item and index. The producer numbers sites in preorder. Use
`expression` with the active scope and occurrence for additional
sites, including context-dependent callback operands. Retain the actual check result and the returned storage
for every read. The [fixture](oracle/producer/main.rs) runs both
expansion modes, including a lifted child, effectful descendant,
external routes and a failed check.

In K, `ct_publish_begin` opens both stores. `ct_publish_type` interns
actual inferred types children first. `ct_publish_expression` takes
eight words in order, occurrence, lexical scope, expanded expression,
span handle, inferred type ID, reference kind and index, namespace
mask. A failed inference is 4294967294. The mask's low six bits
indicate a function, static data, shape, tagged enum, Plan builtin
or status call. The preorder walk gives variant (0 other, 1 name,
2 call), byte start and length. `ct_expression_tags` computes
assertion expression purity over the entire walk and the external
pages tag from the root. Component and statement purity are
separate CLI checks. `ct_publish_finish` preflights all refusals,
copies the seven fields of each `CtRefusalSite` in order and seals
the lease. A short refusal buffer is safe to grow and retry.

## Component and lexical scopes

| Consumer | Request | Files to vendor | Lines waiting |
|---|---|---|---:|
| `contract/lower` | `Scope` component lookup and inference | [component_lookup.lsrk](shared/component_lookup.lsrk), [lexical.lsrk](shared/lexical.lsrk), [checked.lsrk](shared/checked.lsrk) and [inferred.lsrk](shared/inferred.lsrk) | 4,242 |

Use `ct_component_begin` to reserve the empty frame. The directory
has a generation, component count and pairs of name and scope ID.
`ct_component_scope` accepts counts of props including injects,
slots, derives, resources, mutations and actions in that order.
Give one name and type ID per declaration. Insert two pairs before
the actions for the default resource and router slot, using all ones
for a missing name. K assigns reference kinds and indices and omits
shadowed synthetic names. `ct_component_find` returns the scope ID.

`ct_component_child` adds a lexical frame with rows of name, reference
kind, index and declared type. Pass the frame and occurrence ID to
`ct_infer_occurrence`. A name resolves in the active frame chain.
For a computed operand pass 4294967295 in place of the name. Publish
its check under that exact frame before sealing. A missing check
returns 4294967295, a failed check 4294967294, and an invalid lease
or conflicting type 4294967293. See [scopes.rs](oracle/producer/scopes.rs)
for the mixed checker callback. The complete bridge uses the four
files above, `publish.lsrk` and `advice.lsrk`. The CLI reader only
needs the storage files for the rows it reads.

## Handler advice

| Consumer | Request | Files to vendor | Lines waiting |
|---|---|---|---:|
| `contract/analyze` | `Scope` and `Checked` | [advice.lsrk](shared/advice.lsrk), [component_lookup.lsrk](shared/component_lookup.lsrk), [lexical.lsrk](shared/lexical.lsrk), [checked.lsrk](shared/checked.lsrk) and [inferred.lsrk](shared/inferred.lsrk) | 720 |

`ct_handler_target` resolves an action or action property in the
active scope and writes the reference kind, index, declaration
type, arity and frame. Only kind 4 needs the analyzer's action
arity check. Kind 5 is a property. All ones denotes unknown arity.
`ct_handler_parameter` reads one declared parameter ID by position.
It returns 4294967295 for a missing parameter and 4294967293 for
invalid input. Neither read changes a declaration.

The producer starts with three words, generation, count and used
bytes, with both counts zero. `ct_advice_record` appends an offset
and length per type ID and retains its canonical UTF-8 display.
The joined checker uses [ct_ag_display](algebra/ids.lsrk). An
identical retry succeeds. A conflicting rewrite leaves the first
spelling intact. A short destination returns 1.

Pass the argument or receiver occurrence and its frame to
`ct_advice_display`. Pass the name ID for an identifier and
4294967295 for a computed expression. It returns 2 and writes
the type ID, display offset and byte length on success. Status
0 means absent, 1 means inference failed and 3 means invalid.
A failed read leaves the answer untouched. In the
[loop fixture](oracle/producer/main.rs), `ResultRow(score=x + 1)`
displays as `ResultRow` and its `score` member displays as `number`.

## Files to vendor for lower and CLI

| Consumer | Rust request | K entry points | Files to vendor together | Lines waiting |
|---|---|---|---|---:|
| `contract/lower` | `Ty` | `ct_ty_find` and `ct_ty_coercion` return stable IDs, inference status and entity carrier conversions. | [shared/inferred.lsrk](shared/inferred.lsrk) | 5,790 |
| `contract/lower` | `Scope` | `ct_scope_child` and `ct_scope_resolve` support local and call frames, returning reference kind, ID and type. | [shared/lexical.lsrk](shared/lexical.lsrk) | 5,790 |
| `contract/cli` | `Checked` | `ct_checked_expression` exposes purity, external calls and typed expansions. `ct_checked_refusal` returns the source location. | [shared/checked.lsrk](shared/checked.lsrk) | 4,342 |
| `contract/lower` | `Checked` | `ct_checked_find`, `ct_checked_expression`, `ct_shape_find` and `ct_shape_field` share one lease for the authored file, references and ordered fields. | [shared/checked.lsrk](shared/checked.lsrk) and [shared/checked_shapes.lsrk](shared/checked_shapes.lsrk) | 3,146 |
| `contract/lower` | `infer_recording_ternaries` | `ct_infer_recording_ternaries` closes the outer walk. `ct_ternary_at` enumerates nested occurrences, scopes and success or failure. | [shared/ternaries.lsrk](shared/ternaries.lsrk) | 1,352 |

The counts reflect the five requests in the steering snapshot. They
overlap and can grow as consumers add files. [SEAMS.tsv](SEAMS.tsv)
lists the original waiting files. [test_handoff.lsrk](shared/test_handoff.lsrk) shows how to use
the five modules together. Each reader uses the spelling, occurrence,
scope and type IDs assigned on the same file generation.

## Type payloads

[shared/type_rows.lsrk](shared/type_rows.lsrk) supplies `CtTypeRow`.
The four words are `tag`, `start`, `count` and `aux`, all `u32`.
Offsets are absolute in the borrowed input. A returned word count
excludes uninitialized capacity.

| Operation | Contract |
|---|---|
| `ct_type_create` | Construct one row with a tag from 0 to 13. |
| `ct_type_edit` | Write a row at a word offset with four words available. |
| `ct_type_find` | Read a row at a word offset with four words available. |
| `ct_type_decode` | Pass a bounded start and byte length, plus editable word storage. Read the returned prefix only on success. Retry 4294967294 with more space. Discard malformed input on 4294967295. |

The payload is a preorder forest. Lengths, arities and limits use
little-endian u32 words. Tag 0 has an enum arity and length-prefixed
UTF-8 names, projected as tag 13 rows. Tags 1, 2 and 10 have a name.
Tag 1 adds a carrier byte in `aux`. Tags 3 through 6 mean number,
string, bool and unit. Tags 7 through 9 have one child for option,
list and bounded list. The last stores its limit in `aux` before its
child. Tag 11 has a presence byte in `aux` and, when present, an
arity and that many child types. Tag 12 means unknown. Named rows
use `start` and `count` for byte ranges. Containers use `count` for
arity. The encoder supplies valid UTF-8. A tag 13 byte in the input
is invalid. [Sibling tests](shared/test_types.lsrk) cover exact-fit
storage, nested and empty arguments, malformed counts and truncation.

## Stable types for contract/lower

Vendor [shared/inferred.lsrk](shared/inferred.lsrk) unchanged. It has
no sibling dependencies. Import `CtInferred`, `ct_ty_create`,
`ct_ty_intern`, `ct_ty_find` and `ct_ty_coercion`. The owner lends
a u32 table of 3 + 4 × capacity words and a separate u32 edge array.
Initialize once per generation. Preserve both prefixes when growing.
IDs are zero-based and immutable. Interning equal types returns the
original ID even at capacity. Edit the table only through intern.
An insertion returns 4294967295 for insufficient space or 4294967293
for invalid input. Never publish either as a successful ID.

`CtInferred` has seven u32 fields in order, `generation`, `status`,
`ty`, `tag`, `first`, `count`, `aux`. Pass the generation and ID to
`ct_ty_find`. Status 0 means absent (ID 4294967295), 1 failed
inference (4294967294), 2 present and 3 invalid or stale. Unknown
is a present type with tag 12. Use the same name IDs everywhere in
one generation. Tag 1 stores entity in `first` and carrier in `aux`
(0 string, 1 number). Tags 2 and 10 use `first` for a name. Tags 7
through 9 use a child ID and 9 also stores the bound in `aux`.
Tag 0 takes ordered member name IDs. Tag 11 takes ordered parameter
IDs, with `first` set to 0 for known arity or 4294967295 for a
wildcard. For vectors the result uses `first` and `count` as an
edge range. Unused inputs are zero and unused item slices empty.

`ct_ty_coercion(have:, want:)` returns 1 for canonical ToString
only at a number-to-string boundary with the same entity, 0 for
no conversion, 2 for a failed result, 3 for invalid or cross-file
input and 4 for absence. Type checking still decides assignability.
See [test_inferred.lsrk](shared/test_inferred.lsrk).

## Checked lexical scopes for contract/lower

Vendor [shared/lexical.lsrk](shared/lexical.lsrk) unchanged. It has
no dependencies. Import `CtResolution`, `ct_scope_create`,
`ct_scope_child`, `ct_scope_edit` and `ct_scope_resolve`.
Use u32 loans of 3 + 4 × frames and 4 × bindings. Both buffers
stay on the file generation that owns the spelling and type IDs.

1. `ct_scope_create` makes frame 0. Append declarations with
   `ct_scope_edit` at zero-based positions in source order. Reusing
   a position replaces that declaration. A false result changes
   nothing. A type ID must denote a present inferred type.
2. `ct_scope_child` takes a parent frame ID and kind (0 ordinary,
   1 region, 2 call). The new frame becomes the only editable frame.
   An older frame remains available for lookup or a sibling branch.
   The result is the new scope ID, 4294967295 for capacity, or
   4294967293 for invalid input.
3. `ct_scope_resolve` looks up a spelling ID from the supplied scope.
   It returns the first declaration in the innermost matching frame.
   The seven u32 fields of `CtResolution` are `generation`, `status`,
   `scope`, `frame`, `kind`, `index` and `ty`. Status 2 is a match,
   0 is unbound and 3 is invalid. Only read the last four fields on
   a match. Kinds 0 through 10 are Slot, Derive, Resource, Mutation,
   Action, Prop, Param, Item, Index, Bound and Local. For Item, Index
   and Bound the index counts intervening regions. For the others it
   is the declaration ID. Use `ct_ty_find` to read the type.

[The sibling tests](shared/test_lexical.lsrk) cover all eleven kinds,
a call nested inside a local, duplicate names, sibling isolation,
retyping, branch depth, exhausted buffers and stale generations.

## Checked file for contract/cli and contract/lower

Vendor [shared/checked.lsrk](shared/checked.lsrk) unchanged. This
module has no imports. The checker owns a seven-word file header,
nine u32s per expression and seven per refusal. Keep those loans,
the input document, expansion, types and name table alive together.
Give each new file check a fresh generation below 4294967295.
Publish only after populating all companion stores. Use the same
header and storage on every call. Copying a lease does not extend
the file lifetime.

| Phase | Functions and records |
|---|---|
| Begin | `ct_checked_create` records the generation, authored file ID, expansion ID and type store ID. A failed check may lack an expansion or type store. |
| Populate | `ct_checked_edit` inserts or updates a `CtCheckedExpr` by occurrence and lexical scope. `ct_checked_refuse` appends a `CtRefusalSite` in reporting order. Each returns false without modifying the store on invalid input or insufficient space. |
| Publish | `ct_checked_seal` closes the writer. `ct_checked_find` returns a `CtFileLease`. Status 2 denotes success, 1 a check with refusals, 3 a missing or stale lease. |
| Read | `ct_checked_lookup` returns the expression slot for an occurrence and scope, 4294967295 for absence or 4294967293 for misuse. Enumerate `ct_checked_expression` and `ct_checked_refusal` by zero-based slot. |
| End | `ct_checked_release` invalidates future reads and edits. Discard previously borrowed views before reclaiming storage. |

All fields are u32, in the following order.

* `CtFileLease` holds `generation, status, file, expanded, types,
  expressions, refusals`. The last two are counts. `file` always
  identifies the original file before expansion.
* `CtCheckedExpr` holds `occurrence, scope, ty, purity, external,
  expanded, span, kind, index`. Occurrences distinguish repeated
  syntax even at one span. `expanded` identifies the typed expansion
  occurrence. `ty` uses the inferred IDs above. Purity is 0 unknown,
  1 pure, 2 impure. `external` is 0 for no external call or the
  checker-supplied nonzero call tag. `kind` and `index` identify
  the resolved reference in lexical numbering. A missing reference,
  span or expansion uses 4294967295. An invalid read has that
  occurrence and type ID 4294967293.
* `CtRefusalSite` holds `code, message, occurrence, line, col,
  end_col, source_id`. The first two identify the diagnostic texts.
  Invalid reads use code 4294967295.

The writer takes checked facts. It does not run syntax expansion,
infer purity from a spelling or invent type IDs. The caller supplies
the checker results. See [test_checked.lsrk](shared/test_checked.lsrk).

## Shapes and field order for contract/lower

Vendor [shared/checked_shapes.lsrk](shared/checked_shapes.lsrk) and
[shared/checked.lsrk](shared/checked.lsrk) as siblings. Keep the
directory of 3 + 3 × shapes words and field buffer of 2 × fields
words on the same file lease. All words and record fields are u32.

During construction call `ct_shapes_create` with the open header.
`ct_shape_declare` returns a zero-based ID. It rejects duplicate
shape names and stale leases with 4294967293, or returns 4294967295
for exhausted capacity. Add fields in declaration order with
`ct_shape_edit`. A position below the count replaces a field.
Only the last shape can grow. A false result leaves the store intact.

After `ct_checked_seal`, `ct_shape_find` maps a name to a
`CtCheckedShape` with `generation, status, shape, name, count`.
Read positions from zero to count exclusive with `ct_shape_field`,
or get the first matching name with `ct_shape_lookup`. Both return
`CtCheckedField` with `status, position, name, ty`. Status 2 means
found, 0 missing and 3 invalid. A failed check exposes refusals
through the file interface and never publishes its shapes. Read
`CtCheckedExpr.kind` and `index` for resolved references and
`CtFileLease.file` for the authored document. See
[test_checked_shapes.lsrk](shared/test_checked_shapes.lsrk).

## Ternary memo for contract/lower

Vendor [shared/ternaries.lsrk](shared/ternaries.lsrk) unchanged.
The file has no dependencies. Use 3 + 4 × visits words, with one
buffer per outer inference on the active file generation. The
syntax lease supplies occurrence IDs, never pointer values. Distinct
syntax occurrences may have the same coordinates.

1. Call `ct_ternary_create` on entry to the outermost ternary. The
   outer slot is 0. Retain its occurrence and lexical scope.
2. Call `ct_ternary_visit` once for each visited nested ternary,
   passing the still-open parent slot, occurrence and current scope.
   Keep its returned slot. Grow and retry on 4294967295. Invalid
   state or input returns 4294967293.
3. On nested return use `ct_ternary_edit` once with the resulting
   inferred ID or 4294967294 for failure. End the outer call with
   `ct_infer_recording_ternaries` and the outer result ID. It returns
   the visit count, or zero for an invalid close. An outer failure
   marks open ancestors failed. Completed siblings retain their
   individual IDs. No unvisited branch acquires an entry.
4. Read `ct_ternary_at` in slot order. Every result is a
   `CtTernaryEntry` of seven u32s, `generation, status, slot, parent,
   occurrence, scope, ty`. Status 2 has an ID, 1 records failed
   inference, 0 is absent and 3 invalid. The root has parent
   4294967295. Use slots for a linear traversal. `ct_ternary_find`
   scans by occurrence and scope for isolated queries.
   `ct_ternary_results` counts failures or successes using the
   supplied boolean to choose one of two named K predicates.

The recorder consumes the inference walk's visit and return events.
It replaces the pointer-keyed memo. The checker remains responsible
for computing the condition, unification and branch type. See
[test_ternaries.lsrk](shared/test_ternaries.lsrk).

## Using the five files together

[The K consumer test](shared/test_handoff.lsrk) imports all five
files as siblings. It resolves a name in a child call scope, records
a nested result, reads its checked occurrence and compares that type
with an ordered field. Both stores use the same entity name ID and
different carriers. The test checks the conversion direction and
ends the lease. Run `laser test shared/test_handoff.lsrk --json`
or use `./check.sh joined` for native and Wasm.

## Diagnostic sink

Vendor [shared/refusals.lsrk](shared/refusals.lsrk) and
[shared/hole_store.lsrk](shared/hole_store.lsrk). Neither needs
another file. Each loan starts with a zero count. The file owner
retains the text and descriptor pools until publication. All
offsets, lengths and fields below are u32.

* `CtRefusalRow` has ten words in order, `id_at, id_len,
  message_at, message_len, line, col, end_col, source_id,
  expression, identifier`. Text ranges use byte offsets. The last
  two words are caller handles. `ct_refusal_create` reads a
  ten-word candidate. `ct_refusal_edit` replaces a live position
  or appends at the count. Reserve ten words per row.
  `ct_refusal_find` reads a physical row. `ct_refusal_cut` returns
  the number of rows removed. Publish the removed suffix before
  resuming writes. `ct_refusal_retain` takes one byte per live
  row, zero for removal and one to keep. It preserves order.
* `CtHoleEntry` stores `line, col, end_col, source_id, first,
  bindings, candidates`. Reserve seven words per site.
  `ct_hole_create` copies a four-word span and the three payload
  fields. `first` is a word offset into offset-length pairs for
  context, expected type, two strings per binding and one per
  candidate. `ct_hole_find` returns the lower bound in span order.
  Check it against the count and compare the site read by
  `ct_hole_read` before treating it as a hit. `ct_hole_edit`
  inserts or replaces. Status 0 means success, 2 means grow the
  loan and 3 means malformed input.

[lead/sink.lsrk](lead/sink.lsrk) adds diagnostic admission and
typed-hole checks to these two loans. Stage it with
[shared.lsrk](shared.lsrk) and [text.lsrk](vendor/base/text.lsrk).
Use `ct_sink_hole_present` before producing a lazy fallback.

## Types, Shapes and ComponentTypes

Stage [shared/catalog.lsrk](shared/catalog.lsrk) beside the original
[shared.lsrk](shared.lsrk). Use 29 + 9 × component capacity words.
The generation and component count precede one `CtShapes` and a
file-ordered array of `CtComponentTypes`. The stored words follow
the original records in declaration order. Retain every table
referenced by their handles for this generation.

1. `ct_types_create` initializes the shapes and resets the count.
   The list-maximum flag must be zero or one. Use all ones for
   absent optional handles.
2. `ct_types_edit` replaces a component or appends at the count.
   `ct_types_edit_shapes` replaces the shape handles. False means
   the prior prefix is unchanged.
3. `ct_types_find` returns `CtTypes` with the two directory offsets.
   Both are all ones on failure. `ct_types_shapes` returns
   `CtShapes` and `ct_types_component` returns `CtComponentTypes`.
   On invalid input each field is all ones. Valid shapes always
   have a boolean list-maximum flag and valid components have a
   name. Finish all edits before sealing the checked file.
4. `ct_style_attr` takes the resolved attribute kind from lower.
   The predefined K predicate accepts Styles (0), Flex (4) and
   Shorthand (5) when a style callback is present. Lower owns
   state-prefix removal and spelling lookup. This operation covers
   the standard callback. A custom host predicate still needs
   its own K function.

See [test_catalog.lsrk](shared/test_catalog.lsrk) for mutation,
capacity, stale-generation and style target cases.

## Source signatures, functions and tagged enums

Vendor [shared/signatures.lsrk](shared/signatures.lsrk) unchanged.
There are no imports. Give each map its own directory of 4 + 4 ×
capacity words and its own payload array. Use ordered spelling IDs
for keys, assigned in lexical order. Enumerate in that order after
construction. Tags and fields below are u32.

`ct_signatures_create` initializes a generation and kind. Use kind
0 for `CtComponentTypes.sources`, 1 for `CtShapes.fns` and 2 for
`CtShapes.tagged_enums`. The third and fourth header words count
entries and used payload words. Retain both prefixes across growth.

* `ct_signature_edit` inserts or replaces one key. Kinds 0 and 1
  store parameter type IDs followed logically by a separate result
  ID. Unify ordinary source uses before publishing a replacement.
  For account and runner sources, `first_only` retains the first
  signature. Function declarations never set that flag.
* For kind 2 pass alternating variant spelling and checked field-shape
  IDs in declaration order, and all ones for the result. Keep the
  shape directory alive. `ct_variant_fields` reads the pair at an
  index and returns `CtVariantFields(status, name, shape)`.
* An edit returns 0 on success, 1 when retaining the first signature,
  2 on short storage and 3 on misuse. Failure leaves all live
  entries intact. A changed arity appends a fresh payload. An edit
  of the same length replaces the old range in place.
* `ct_signature_find` looks up a key. `ct_signature_at` reads a slot.
  Both return `CtSignature(generation, status, kind, name, first,
  count, result)`. Status 2 is present, 0 absent and 3 invalid.
  `first` is a word offset, `count` counts parameters or variants.

See [test_signatures.lsrk](shared/test_signatures.lsrk) for the three
forms and exact-capacity edits.

The two-field `CtSignature` in the original `shared.lsrk` is a
descriptor. Import the row from `signatures.lsrk` in its own reader
module. For single-file assembly see [assembly.py](oracle/assembly.py),
which qualifies the reader's row as `CtSignatureRow` in that build.

## Checker driver

Vendor [checker.lsrk](shared/checker.lsrk) for `check_with_sites`.
Keep a separate three-word state for each active file. Call
`ct_checker_begin` with API 0 for ordinary checks (including holes),
1 for full expansion or 2 for verification, the mapping bit and the
component count. Verification always retains sites. Call
`ct_checker_next` with the pending operation and its reply count.
A mismatched or terminal operation returns zero without modifying
state. The operation table is in the K file. See the
[service adapter](oracle/checker_services.rs) for the requested
syntax, declaration, placement and comparison loans.

## Operator inference

Vendor [operands.lsrk](shared/operands.lsrk). Operators 0 through
12 follow syntax `BinOp` declaration order. Neg and Not are 13
and 14. `ct_operand_context` requests ordinary inference, enum
comparison or an unquoted-token check. `ct_operand_rule` takes
type tags from [inferred.lsrk](shared/inferred.lsrk). Use tag 6
for the unused right operand of a unary operation. The K file
lists all direct results and follow-up requests. `ct_operand_error`
formats operand advice from two byte displays. It returns zero
for an invalid code and all ones on a short output loan.

## Plan, route and syntax inputs

The [roster](inputs/roster.lsrk) uses the Plan wire ID. The high
word of `ct_plan_arity` is minimum arity and the low word is the
parameter count. `ct_plan_spec` takes a zero-based parameter
index or u32 maximum for the result. It returns bytes used,
maximum for retry and maximum minus one for a missing entry.

The [route readers](inputs/route_loan.lsrk) take the unchanged
region published by `route_table_check`. Keep it alive for every
read and discard it on failure. Kind 0 names a route and kind 1
names a parameter. Route IDs follow declaration order. Params
fields follow first use, each prefixed by a four-byte little-endian
length. A short reply leaves all destination bytes untouched.
Stage both modules with [providers.py](oracle/providers.py).

The [syntax reader](inputs/expansion.lsrk) imports document,
calls, expanded and expand_views from the
[9103dc16d5 snapshot](vendor/contract/syntax/9103dc16d5).
Use a normalized lease before expansion for service 3. Calls
borrow the same text and ranges as the file. For services 8–11,
supply fresh arenas, mutable document loans including text, and
an empty `edit errors: Arena[u32]`. Keep them for the lifetime
of this revision. On success, read `view.errors` in order via
`cs_expanded_error` and use the surviving root even when errors
are present. Service 11 takes
a nonempty slice of closed component IDs. Consume the view only
on status zero. Rebuild with larger scratch on 2. A 3 means an
invalid request and 4 means the syntax provider cannot expand this
view. The caller must keep Rust for the cases in [NEEDS.md](NEEDS.md).

## Recording nested ternaries

[branches.lsrk](inputs/branches.lsrk) owns one continuation word
per active parent. Begin `ct_branch_step` with two zero words and
the root tag. Lend the same stack back on each service reply.
When the reply is u32 maximum, grow the stack preserving its words
and retry the same request. Zero rejects the reply. Release the
outer stack after 20 or the first failing service. Discard open
borrows on failure. Only 14, 15 and 17 write a memo entry. The
[adapter](oracle/branch_services.rs) holds the corresponding Rust
object loans and the public pointer-keyed result map.
