# Contract syntax exports

Import the following stable interfaces from the named file in
[shared](shared/). Each parser entry owns a separate session. Do
not share a live token loan or document IDs between files.

## Cross-crate requests

All paths below are relative to shared/. Counts overlap. An operation
marked partial can still refuse work with status 4.

| Consumer | Lines waiting | Stable K entry and vendor files | State |
|---|---:|---|---|
| contract/cli File | 13012 | cs_source_read and cs_source_normalize via source-vendor.py, cs_file_cleared_equal in equality.lsrk and document.lsrk | Partial grammar, cleared comparison available |
| contract/lower Expanded, Instance and Thunk | 9563 | cs_expand_checked_regions and cs_expand_checked_tables in expand_views.lsrk via action-vendor.py, CsExpandedView, CsInstanceView and CsThunkView in expanded.lsrk | States, derives, actions and ordinary requests lifted, population partial |
| cli check_admit, check and release | 1999 | cs_ast_span and cs_ast_spelling in document.lsrk, ordered keys in locations.lsrk | Published |
| contract/types checked expansion and hygiene | 1497 | cs_expand_file_actions and cs_expand_local_tables in expand_views.lsrk, cs_expand_action_roots in action_roots.lsrk via action-vendor.py | Partial |
| contract/lower route guard | 1327 | cs_guard_root_resources in guard.lsrk via guard-vendor.py | Published |
| contract/analyze expanded expressions | 900 | cs_expanded_call, cs_scoped_operand, cs_operand_binding and cs_expanded_owner in expanded.lsrk and document.lsrk, expansion as for lower | Readers published, expansion partial |
| contract/analyze retained actions | 667 | cs_expand_file_actions, cs_retained_actions and cs_expand_actions in expand_views.lsrk via action-vendor.py | Published |
| contract/analyze Module | 232 | cs_expanded_module in expanded.lsrk and document.lsrk | Published |

## Animation roles in scope

Import `shared/motion_slots.lsrk` for `MotionRole`, `MotionSlots`,
`motion_roles`, `motion_slots_empty`, `motion_slots_unpack`,
`motion_slots_fill`, `motion_slots_take` and `motion_animation_parse_is_easing`.
For edits to typed slots, also import `shared/motion_slot_edits.lsrk`.
Both are unchanged copies of the [motion owner's modules](../../motion/EXPORTS.md#animation-roles-for-contractsyntax).
Scope starts at key zero. Keep the low 14 bits of each successful
transition. The high byte gives the role ordinal plus one. Discard
transitions with high byte zero, including a refused third time.

## guard.lsrk

Run `python3 -B shared/guard-vendor.py DEST` from this crate. Vendor
guard.lsrk, guard_kernel.lsrk and document.lsrk from DEST. The generated
kernel links the production inline/routes.lsrk walk and the normalizer
object reader. No compiler, Rust or Python callback runs at query time.

Call cs_guard_root_resources once per interned predicate. Pass the
published lease, the predicate's generation and revision, the original
Expr row from RouteGuardDecl field 0, the file's rows, cells, ranges,
edges and text, a separate editable u64 scratch loan and an editable
u32 names loan. Row IDs and pools must come from the same checked file.
Use the original predicate even when committed bodies have changed.

CsGuardResources has four u32 fields in order, generation, revision,
status and count. Status 0 returns the unchanged identity. Read the
first count entries as original ResourceDecl name range IDs using
cs_ast_text. Names are sorted by UTF-8 bytes and unique. The walk
follows first-component derives, stops at resource names and breaks
cycles. It excludes locally bound reads. An empty list is successful.
Status 2 requires a larger scratch or names loan. Status 3 rejects
stale handles, a missing File or Expr, or short input pools. Discard
both outputs on failure. The query borrows all source pools read-only.

## session.lsrk

* CsParseSession holds nine u32 fields in order. The source_id
  identifies the file. tokens is the original token count including
  EOF. pos is a token index. phase identifies the request or result.
  lexical counts lexer errors. file is a document handle or
  0xffffffff. margins and edits count the requested rows. failed is
  zero or one.
* cs_session_open(mode, source_id, tokens, start, lexical) creates
  the session. Modes 0 through 4 select initialization, normalized
  file, raw file, canonical option collection and attribute value.
* cs_session_request(s) reads the pending grammar tag, or zero when
  there is no request. Supply only phases created by this module.
* cs_session_resume(edit s, request, pos, file, margins, edits, failed)
  accepts a child reply once. A false return leaves the session
  unchanged. The last argument is a bool. The other arguments are
  u32. An attribute reply gives the first unread token.
* cs_session_write(s, edit dst) and cs_session_read(src) translate
  the nine-word scratch loan. Lend at least nine words.

Phase 6 merges lexical refusals and withholds the root, retaining
applicable edits. Phase 7 applies nonempty canonical edits. Phase 8
returns the file or partial result. Phase 9 preserves the source.
Phase 10 returns the last attribute token and phase 11 reports an
attribute failure. Completed sessions never issue a second request.
Drop the session after consuming the answer. Cancel by discarding
its unpublished handles.

Run shared/check.sh with the same compiler and scratch variables
as the root check. It tests a real sibling import, native parity
and a freestanding WebAssembly export.

## locations.lsrk

CsSpanEntry holds six u32 fields in order. The first four are line,
col, end_col and source_id. The final two are document-local key and
value handles. Reserve 0xffffffff for absence. A coordinate match
ignores any expression ID in the caller's key payload.

* Start with an empty Arena[CsSpanEntry] in the calling K function.
* cs_span_lower(edit rows, item) finds the first position whose
  coordinates are at least those of item.
* cs_span_find(edit rows, item) returns the selected value handle or
  0xffffffff. The two lookup calls leave storage unchanged.
* cs_span_set(edit rows, item) inserts in order or updates the value
  while retaining the first key. It returns false on allocation failure.

## edits.lsrk

CsRepairRange holds lo, hi, start and end as u32 byte offsets in
that order. The first pair selects an interval of the original file.
The second pair selects a replacement from the separate text loan.
Both intervals are half-open. The caller checks UTF-8 boundaries.

* cs_repair_after(edit rows, item) gives the upper bound in an
  Arena[CsRepairRange] ordered by lo and hi. It preserves the order
  of repeated insertions at a single byte.
* cs_repair_insert(edit rows, item) checks the two neighbors and
  inserts, returning false on overlap or allocation failure. Adjacent
  edits are valid. Start with an empty arena.

Keep both arenas in K for the duration of a call. Pass them by edit
to sibling functions. At the host boundary copy only the selected
handles, byte offsets and output bytes. No arena crosses that boundary.

## Live syntax document for contract/lower

Vendor **shared/document.lsrk** unchanged. It is a standalone sibling.
Its schema matches tree/schema.lsrk byte for byte after the constant
prefix is changed. The test in shared/document-check.sh checks this.
For an existing syntax tree no transfer codec is needed.

* Allocate empty K arenas of CsAstEntry and CsAstEdge in the caller.
  Call cs_ast_open with a nonzero generation, both arenas by edit,
  then the initialized row, cell, range, range-kind, edge and UTF-8
  text prefixes in cs_tree_load order. CsAstLease.generation is zero
  on failure. Row IDs and range IDs start at zero. Absence or a
  refused read returns 0xffffffff. Keep the two arenas and all six
  input buffers alive for this generation. Never reuse IDs across
  generations or mix buffers from different documents.
* cs_ast_extend indexes new rows built by the parser or expander in
  the same buffers. Supply the entire new initialized prefixes,
  preserving every previously published byte. Drop the scratch
  suffix with the lease after a failed append. cs_ast_empty and
  cs_ast_release create and invalidate a lease. Retire all copies
  and release the caller's backing storage together.
* cs_expr_read returns CsExprView by node ID. The body is the
  committed replacement. Tag follows CsExpr in shared.lsrk.
  op identifies a unary or binary operator, ID carrier or outcome
  variant. bits holds f64 bits or a boolean. name and second index
  text ranges. cs_ast_text copies the exact literal or name bytes.
  cs_ast_field reads a raw cell of the resolved body. The separate
  cs_ast_span returns CsAstSpan at the original node, including
  source_id and occurrence. cs_ast_spelling copies bytes from the
  source with that identity, including exact numeric spelling.
* cs_expr_children fills a loan with immediate expression IDs in
  authored order. This includes template interpolations, outcome
  gates and arm bodies. Discard scratch output on a refused read.
* cs_ast_stage takes the current generation and revision, the
  original ID and replacement ID. Both rows must have the same kind.
  Stage the original ID itself to undo an earlier replacement.
  cs_ast_commit checks all redirects and child edges for cycles
  before publishing any change. Failure leaves the previous revision
  readable. Restage or call cs_ast_cancel. cs_ast_resolve follows
  committed replacements. Always retain the original ID when reading
  a source site after expansion.

The entry's first and count delimit its children in the edge arena.
Each edge carries the zero-based field, element index and child ID.
The immutable pools can therefore serve lower's existing member and
walk readers while edits are staged. Consumers of committed edits
must resolve through the same lease.

## Ordered attributes for contract/lower

Vendor **shared/document.lsrk** with the same lease as the expression
reader. cs_attr_at returns the requested zero-based attribute ID on
a parent, preserving duplicates and authored list order. It returns
0xffffffff after the last row. cs_attr_read returns CsAttrView with
the original node and span, resolved body, name text ID, value
expression ID and written flag. Zero means implicit and one means
written. Resolve name bytes with cs_ast_text. To edit one attribute,
append a new type-55 row and stage its ID against the old attribute
ID, then commit. To change only the value of an expression shared
by several attributes, stage against its expression ID instead.
cs_ast_child looks up a child at a particular field and list index.

## File projections for contract/lower

Vendor **shared/document.lsrk**. Call cs_file_publish on the lease
with a type-20 root and the diagnostic IDs, or construct that root
with cs_file_finish. cs_file_read returns CsFileView with root,
function and component counts, optional members ID and error count.
cs_file_declaration selects a record by field and zero-based ordinal.
Use index zero for a single record. Fields follow CsFile in shared.lsrk.

| Number | Fields in order |
| --- | --- |
| 0–4 | names, routes, uses, fonts, sounds |
| 5–9 | shapes, enums, styles, decorations, decoration_scopes |
| 10–14 | atoms, atom_scopes, keyframes, timelines, color_profiles |
| 15–19 | theme, design, package_designs, library, library_packages |
| 20–24 | fns, sources, modules, tests, properties |
| 25–28 | launch, components, members, deferred |

For non-record data such as library strings read the range with
cs_ast_field. cs_function_body selects the expression of a type-24
function. cs_component_view selects a view node of a type-39
component. cs_ast_child and cs_ast_span keep the original mandatory
site across committed replacements. cs_ast_field always returns the
raw cell of the resolved body.

Start cs_visit_begin at any row with a dedicated Arena[CsVisitStep].
Drive the returned CsFileVisit with cs_visit_next. It yields the
original ID in preorder once per use, including record wrappers and
spans. Inspect entries.at(id).kind and resolve the body for its tag.
At 0xffffffff, failed must be zero for normal exhaustion. A commit
invalidates a pending walk. Restart with the new revision. The named
operations cs_file_expressions, cs_file_attributes and cs_file_statements
collect matching IDs into a caller loan. On 0xffffffff discard the
output. Stage edits by ID and commit on the same lease.

## Parsed File assembly for contract/cli

Vendor **shared/document.lsrk**. This producer takes live grammar
results. See source.lsrk below for parsing and normalization from
text and the remaining production limits.

* Open the initialized syntax prefixes with cs_ast_open. Use a K
  Arena[CsDeclaration] and cs_file_add to append each field number
  and ID in parser order. Supply the NameSpans row once at field 0.
  Singletons 1, 15, 16 and 27 are optional. For the other 24 fields
  append each item separately, including text IDs for 18 and 19 and
  map entry rows for 9 and 11. The table above gives the field order.
* Call cs_file_collect with the lease, entry and link arenas, the
  same six backing buffers, the declaration arena and a slice of
  type-145 diagnostic IDs. Lend room for four more row words, 29
  cells, 48 range words, 24 range kinds and an edge per list item.
  The lease publishes the used lengths. It rejects duplicate
  singletons, malformed references and insufficient space. On
  failure retain only the old prefixes and discard scratch storage
  when retiring the lease.
* If the parser already owns the 29 cells including list handles,
  call cs_file_finish with exactly four extra row words and 29
  extra cells. For an existing root use cs_file_publish. Supply
  0xffffffff as the root with nonempty diagnostics when recovery
  cannot keep a file. The parser chooses which errors to retain.
  cs_file_error returns their IDs in stable line and column order.
  cs_file_diagnostic projects code and message text IDs and the
  span row. Keep the same source and text pools for the whole lease.
* cs_statement_children returns immediate statements in authored
  order, including both branches, call bodies and match arms.
  It writes original IDs and returns a count or 0xffffffff. Use
  cs_file_statements for the whole preorder, cs_attr_at to read
  attributes and the File projections above to reach components
  and views. Keep this lease for cs_ast_extend, stage and commit.
  Expansion can append or redirect rows without renumbering an
  earlier occurrence.

## occurrences.lsrk

Vendor **shared/occurrences.lsrk** for the parser's per-source ranges.
CsOccurrenceTable holds count and mark in u32 words. Initialize it
with cs_occurrences(count, mark) where the mark is at most count.
CsExpressionExtent stores two spans by value in first and last order,
each with line, column, end column, source and occurrence. Supply ten
words per entry. cs_occurrence_write appends on prior zero or updates
an existing one-based ID. It returns zero on failure. cs_occurrence_read
takes a live nonzero ID. cs_occurrence_close returns the count after
keeping or discarding rows appended after the mark. An interpolation
must only append or update its own new rows until it closes.

## Writing parser and lexer diagnostics

Vendor **shared/diagnostics.lsrk** alongside **shared/document.lsrk**.
Call cs_error_record before publishing a File. Supply the live lease,
its entry and link arenas, the same six buffers, a CsAstSpan, a
nonempty UTF-8 code and the UTF-8 message. The two strings must be
valid UTF-8 from the grammar or lexer. The operation retains their
bytes in the document. Reserve eight row words, eight cells, four
range words, two range kinds and room for both strings.

A successful call returns a type-145 row ID for cs_file_collect,
cs_file_finish or cs_file_publish. Read it with cs_file_diagnostic
after publication. On 0xffffffff the old prefixes stay published.
A short buffer can grow and retry. As with cs_ast_extend, retire
scratch storage after a failed arena append. The cursor chooses
the retained error set, including the special treatment for
retired spellings. The File interface orders that set stably.

Run bash shared/diagnostics-check.sh to replay the storage checks
and the 69 ordinary statement refusals from the Rust capture.

## File or Partial on the parser session

Vendor **shared/partial.lsrk**, **shared/document.lsrk** and
**shared/session.lsrk**. The first module closes a raw or normalized
session after its grammar has run. The parser chooses the retained
error set, including lexical suppression and the refusal limit.
Use shared/diagnostics.lsrk if the errors do not already have IDs.

* Before File publication, use cs_hidden_add to store CsHiddenView.
  The name, kind and optional component are text range IDs. The
  first and last component lines form an inclusive interval. Use
  0xffffffff for both when the scope is not restricted to lines.
  cs_hidden_read returns these fields by hidden row ID. A bounded
  component needs eight row words and six cells. Other declarations
  use four row words and four cells.
* Publish the retained File, or an error-only result when recovery
  cannot keep a root. Call cs_parse_finish with the current session,
  lease, entry and link arenas, ordered hidden IDs, final token
  position and the counts of margins and edits. It consumes a
  successful reply once. A zero generation refuses the operation
  and leaves the session open. An accepted reply with errors is a
  Partial. Lexical refusals withhold the File. Keep the edit stream.
* CsParseReply is a K value containing generation, file, first_error,
  errors, first_hidden and hidden, all u32. Error and hidden ranges
  index the link arena of this lease. Use cs_partial_error and
  cs_partial_hidden to retrieve their original IDs. The File can
  still be read and edited on the same lease. Retire the reply with
  that lease. The tree store does not allocate parser result type 146.

Run bash shared/partial-check.sh for completion, recovery, short
buffer and duplicate response probes.

## equality.lsrk

Vendor shared/equality.lsrk and shared/document.lsrk together. These
operations borrow the same initialized pools as cs_ast_open. Use the
matching live entries and pools, including committed replacements.

* cs_file_cleared_equal(a, edit left, ac, ar, ae, at, b, edit right,
  bc, br, be, bt) compares published File roots from two independent
  leases. For each lease supply its entry arena, cells, ranges, edges
  and text. This implements contract/cli/src/retained.rs cleared
  equality. It skips File.design and File.package_designs, retaining
  derived syntax, source coordinates, names and expression ranges.
  Pass BTreeMap entries in key order. ExpressionRanges source order is
  immaterial. Diagnostic rows outside File do not enter the comparison.
* cs_expr_equal(lease, edit entries, cells, ranges, edges, text, left,
  right) compares two Expr handles in that generation, including nested
  operands and spans. Use this after matching the owner of a thunk.
  Both operations compare strings by bytes, f64 by value, and spans by
  four coordinates. They ignore storage IDs and private occurrence IDs.
  Unpublished roots, expired leases, short loans and wrong kinds fail
  closed. The traversal uses explicit K frames and makes no edits.
* cs_ast_shape(row, field) in document.lsrk returns a field's schema
  byte and flags in bits 8 and 9 for optional and list. Invalid fields
  return 0xffffffff.

## Compiled location loans for cli

Vendor shared/document.lsrk. cs_ast_span(lease, edit entries, cells,
node) returns CsAstSpan with line, col, end_col, source_id and private
occurrence. Columns are 1-based byte positions. Use cs_ast_spelling with
the matching source ID and source bytes. shared/locations.lsrk provides
ordered span keys and replacement. SourceMap itself, including paths,
app root, tools and translations, belongs to contract/cli/src/map.rs.

## source.lsrk

Run `python3 -B shared/source-vendor.py DEST` from this crate. Vendor
the three siblings source.lsrk, document.lsrk and the generated
grammar.lsrk in DEST. This joins production K functions, including
the lexer, expression, declaration, steps and normalize groups with
shared/source_calls.lsrk, shared/source_duplicates.lsrk,
shared/source_functions.lsrk, shared/source_slate.lsrk,
shared/source_members.lsrk, shared/source_inputs.lsrk, shared/source_sections.lsrk, shared/source_nodes.lsrk, shared/source_states.lsrk,
shared/source_matches.lsrk, shared/source_headings.lsrk, shared/source_routes.lsrk,
shared/source_resources.lsrk, shared/source_endpoints.lsrk, shared/source_api.lsrk, shared/source_tasks.lsrk,
shared/source_writes.lsrk, shared/source_collections.lsrk,
shared/attribute.lsrk, shared/source_keyframes.lsrk, shared/source_styles.lsrk,
shared/source_properties.lsrk, shared/source_colours.lsrk, shared/source_vnext.lsrk and
shared/source_kernel.lsrk. No Rust
adapter, fixture or host parsing callback enters the module.

* cs_source_read accepts UTF-8 bytes, source_id and a fresh nonzero
  generation. Lend an empty CsAstLease, empty entry and link arenas,
  scratch raw, tokens, errors, stack, side, lines, prior, text and msg,
  then the six document pools in cs_ast_open order. It reads through
  EOF, copies declaration and expression locations into NameSpans,
  and publishes the raw File or diagnostics through document.lsrk.
* cs_source_normalize accepts a clean, unedited raw lease and its
  rows, cells, ranges, edges and text. Supply a different generation,
  empty destination lease and arenas, u64 scratch and six fresh
  document pools. It runs normalize_merged once, rechecks the
  replacement and withholds the root on a normalization error.
  This entry also accepts complete merged documents from other builders.
* CsSourceReply has u32 status, pos and production. Status 0 commits
  a File, 1 commits diagnostics only, 2 asks for more storage and 3
  rejects invalid input. Discard temporary storage on failure or trap.
  On lexical errors the reader keeps the recovered token stream
  and suppresses grammar refusals on those same lines. It sorts
  the combined diagnostics by source location and applies the
  twenty-error limit unless a retired spelling survives. Supply
  a stack word, a side word and three raw words for each candidate
  diagnostic before suppression.
  Status 4 is an unfinished declaration at token pos, with production
  from cursor/declarations.lsrk. It leaves the lease empty. The
  current reader handles separators, disabled declarations, use
  (including groups), routes, constant and dynamic styles, themes, color profiles,
  keyframes, timeline, sound, font,
  test, properties, launch lines,
  Slate record types, payload enums, quoted vocabularies, typed functions, source declarations
  with typed parameters, shape or remote profile and word lines, and components
  with inline parameters, props, inject, provide,
  state, derive, resource, mutation, action, task and view members.
  A for loop with an indented empty clause becomes a When containing
  the fallback and the Each. Calls in interpolations retain their
  members block for deferred resolution.
  Component field 17 holds Params. Its fourth field lists type
  142 parameters with their kind, default text, default site and
  ordered attributes. Type 144 values distinguish strings from
  numeric bits. Component field 18 holds Anatomy. Its first field
  lists type 14 parts with each group name and its original span.
  Anatomy field 1 holds the type 15 marks in view order. Each mark
  keeps the part name, attribute and node spans, and slot ownership.
  Field 7 stores type 29 styles. Before normalization fields 1 and
  2 hold the optional base and ordered parameters. Field 3 contains
  ordinary attributes. Field 4 holds the reduced-motion rows from
  when env.reducedMotion and supported media blocks. Read the
  normalized lease for inherited and folded attributes. Attribute
  names in state and part blocks include their selector prefixes.
  The duplicate check compares those final names. Parameterized
  styles retain the expression operands in the same attribute rows.
  Fields 8 and 10 hold decorations and atoms as type 29 rows.
  Atom states prefix the nested attribute name, retaining the
  literal and its source coordinates. Both lists use declaration order.
  Field 14 stores ordered type 107 color profiles. Each row keeps
  the full dashed name, a list of descriptor attributes and a span.
  Field 15 is the optional type 108 theme. Its type 55 entries keep
  the key span and the string expression with its own span.
  NameSpans field 6 may hold type 84. Field 6 of that row lists
  type 94 expression assertions in order, with an optional right
  operand. Field 7 stores type 96 scenarios with the component name,
  named arguments, ordered steps and site. A type 95 step has tag 0
  for an action and argument list or tag 1 for an expectation with
  an optional right operand. Both carry the step span.
  Its optional field 9 stores the app declaration (type 98)
  with its root, ordered type 99 capabilities and span. The HTTP
  and named grants carry a string and a span. Routes, timers and
  storage carry just a span. Disabled grants leave no entries.
  Field 13 lists type 87 data declarations. Inline data
  has an empty path and its expression's span as the path site.
  Path declarations keep the path literal and its span. The loaded
  file is absent in both cases. Route field 7 holds the screen even
  if written after named fields. Route field 11 stores those fields.
  File field 24 is a list of type 71 properties. Each property holds
  its head span, type 72 kind, name and ordered type 73 lines. Each
  line owns a span and a type 74 form. Membership tests and command
  arguments use type 76 values. Type 77 keeps a number as its original
  f64 bits, including the sign of zero. The first old() in an always
  expression is located by walking operands. Properties in an app
  file generate a diagnostic at each property head after method checks.
  Direct and nested action writes populate a command statement and the
  ordered write pairs in field 1 of CollectionSyntax, accessed through
  NameSpans field 5. The type 186 pair links the statement span to a
  type 70 payload. cs_source_statement supplies the collection child
  inside if, elif, else, option matches and pattern matches. It uses
  cs_action_step with the same rollback checkpoints as the cursor.
  CollectionSyntax field 0 contains type 68 declarations, including
  authority, optional second key, partition and ordered field mappings.
  Field 2 stores original list-expression spans for implicit key reads.
  An empty collection table is represented by CS_NONE in NameSpans.
  Component field 6 holds type 40 pairs of the persisted state name
  and the site of the persist keyword. Component field 11 holds tasks. Type 52 stores a numeric schedule
  kind, optional gate and key, a type 183 timer and type 184 options.
  The duration is in milliseconds. Frame and change have a zero
  placeholder with their own source site. Disabled timer lines with
  expression children still return status 4.
  Component field 12 holds type 156 sequences. Fields 0 through 6
  carry name, optional gate, optional key, tracks, ordered options,
  optional ended action and the sequence span. Each ended action is
  a type 172 pair of its name and source span.
  Component field 13 holds type 165 tools. The consequence is the
  ordinal reads (0), writes (1) or destroys (2). The action is a
  type 172 pair. A present returns, fails or available expression
  also contributes a type 41 derive in clause order to field 7.
  Field 14 holds type 75 requires clauses and field 15 holds type
  71 properties with the same representation as File field 24.
  A query contributes one type 41 derive to field 7. Its expression
  uses ordinary filter, sortBy and slice calls, with the original
  clause tokens supplying the generated expression spans.
  Disabled style lines are parsed and removed before the duplicate
  check. File field 20 holds type 24 functions. Indented bodies store
  the result in field 3, with let expressions in tag 22 and conditional
  branches in tag 14. An elif supplies the next false operand.
  File field 12 holds type 30 keyframes declarations. Each type 32
  frame stores a list of type 179 percentage rows, a list of written
  attributes and its selector span. Read a percentage as the full
  f64 bits in field zero. Selector and attribute order is preserved.
  Resource rows include source links, arguments, identity boundaries,
  placeholder calls, keyed requests, pagination and gates. Multiline
  ternary page expressions occupy field 5 of type 43, with the
  condition site and full expression extent.
  Routes include nested parent indices, typed paths, query defaults,
  redirects, simple attribute lists and guards. Disabled rows within
  a route table are pending.
  Supported views include nested elements, component uses, positional
  values interleaved with named attributes, platform properties, bare
  autofocus, continued attributes and state and part blocks. Each block
  contributes prefixed keys to the same ordered list of type 55 rows.
  The reader folds elif chains right to left into type 54 tag 3.
  A view let is tag 9 and its body owns the remaining siblings at that
  indentation. Heading tags h1 through h6 become text elements with
  role and aria-level after their authored attributes.
  The reader supports for loops
  with explicit keys or a key inferred from a collection declared before
  or after the component. View matches use type 54 tag 5 for options
  and tag 6 for patterns. A type 185 pair holds the option binder and
  body. Each type 82 arm retains its pattern, body and arm span.
  The source reader borrows 30 declaration scratch words per nested
  match while parsing its children.
  Action types distinguish no signature, an empty argument list and
  ordered nested arguments. Previews in VNextSyntax field 8 carry the
  name, options, provider bindings, view body and declaration span.
  An API group contributes ordinary SourceDecl rows to File field 21
  in declaration order. VNextSyntax fields 11 and 12 provide the sorted
  alias and source shape maps. Field 5 stores component chrome by name.
  Field 3 lists type 189 pairs keyed by component and fragment
  name in lexical order. The type 92 declaration carries its name,
  ordered parameters, body and declaration span.
  The lexical style frame has Node tag 10 until normalization.
  Node tag 11 stores the section name, attributes, optional guard,
  ordered body and the combined @name site. Section bodies support
  inline iteration. An empty section with no attributes or guard
  becomes the named slot placeholder in tag 12. VNextSyntax field 4
  stores the named-slot map, sorted by component with slot names in
  declaration order. It includes inline @name declarations and slot
  members. Field 10 lists hole spans in source order for expressions
  and views. A hole node uses tag 8.
  Directional in and event members contribute type 48 parameters
  to Component field 1. Events use type 38 action signatures.
  VNextSyntax field 1 holds the sorted vocabulary map. Each type
  188 pair links the name to a type 88 row. Its fields store the
  ordered strings, optional default string and declaration span.
  A later vocabulary with the same name replaces the prior value.
  VNextSyntax field 2 lists type 90 refinements in source order.
  A target of type 89 identifies a shape field, prop, state, function
  parameter, function result, action parameter or data declaration.
  Action field 2 lists type 75 requires clauses preceding its body.
  The type 91 range holds two f64 cells. NonEmpty has no payload.
  Prop defaults live in VNextSyntax field 0. Keys are component and prop name pairs,
  sorted first by component and then by prop.
  NameSpans field 3 carries the original text
  of margin, margin-top and margin-bottom expressions. The reader resolves free calls and
  method syntax against functions, types and actions after
  discarding disabled members. Component field 19 holds the type
  134 members record. Each type 132 path in its first list contains
  a type 133 splice with the eight counts before that line. File
  field 27 is an optional members block. Field 28 lists deferred
  calls, free calls first and methods second, in encounter order
  within each group. Each type 135 row retains the name, if_action,
  in_block and the original diagnostic for the loader. No file is
  opened by this reader.
* On a supported syntax refusal, cs_source_read resumes at the next
  top-level declaration or recoverable component member. Use
  lease.errors and cs_file_diagnostic in increasing index order.
  Completed scans merge deferred call and property errors by source
  position and preserve ties. The normal limit is 20 errors. A
  component can finish its current group of member diagnostics
  before the limit applies. Retired spellings can bypass truncation.
  The public error lease contains no partial File. Some productions,
  recovery effects and malformed child inputs remain open.
  A status 4 reply is never a successful partial parse.

## expanded.lsrk and calls.lsrk

Vendor shared/expanded.lsrk with shared/document.lsrk. Add
shared/equality.lsrk for structural Expr equality. For pre-expansion
ambiguity detection vendor shared/calls.lsrk with document.lsrk.

* cs_expanded_begin creates a CsExpandedView on a parsed lease with
  the first component as original and instance zero. Lend empty
  Arena[CsInstanceView] and Arena[CsOwnedView]. The draft includes
  root state and action owners. Modes 0 full, 1 verification, 2
  selective and 3 typed control capture. Full and typed retain caller
  sites. Verification omits them. Selective takes capture_callers.
  The view carries generation, revision, file, original, root, mode,
  callers, instances, thunks, owners, errors, unexpanded and sealed,
  all u32. A zero generation signals failure, including no component.
* cs_instance_add and cs_expanded_instance create and find instance
  rows by index. Each has component ID, name range, parent index and
  optional call span ID. Root has neither parent nor call span.
  cs_owner(kind, tag, arm) uses 0 Root, 1 Instance or 2 Arm.
  cs_owner_equal compares owner identities. cs_owner_add and
  cs_expanded_owner append and find rows in declaration order by
  Component field 5 state, 8 resource, 9 mutation or 10 action.
* cs_thunk_put appends at view.thunks or replaces an earlier draft
  index. cs_expanded_thunk reads a CsThunkView with name range, Expr
  ID, CsOwnerView, declaring instance and span ID. Lower owns its
  index. Compare the owner with cs_owner_equal and the expression with
  cs_expr_equal. IDs stay local to the same document generation.
* cs_expanded_refuse and cs_expanded_error store and read SyntaxError
  IDs in encounter order in an empty Arena[u32]. cs_expanded_retain
  and cs_expanded_call record selective Node.Use sites as node, name,
  span and instance in Arena[CsRetainedCall]. The count is per site.
* cs_expanded_publish seals an expanded Component row after checking
  its ordered state and action owners. cs_expanded_live rejects
  another generation, file or revision. Discard all auxiliary arenas
  with the view. cs_expanded_visit and cs_expanded_next take the same
  original flag through a walk. True traverses the authored root and
  edges. False traverses the expanded root and committed bodies.
  cs_visit_authored_next also works on any cs_visit_begin cursor.
* cs_expanded_module reads the checked File's modules by ordinal as
  CsModuleView(node, kind, handler). Kinds 0, 1 and 2 mean Source,
  Send and Event. Handler is an optional text range. cs_scoped_operand
  returns Expr ID, pattern ID, binding list and singleton in walk
  order. cs_pattern_names reads a variant's bindings directly.
  cs_operand_binding selects one text range. Missing IDs are 0xffffffff.
* cs_ambiguous scans authored actions including nested arms into an
  empty Arena[CsAmbiguous]. It returns the count, or 0xffffffff for
  failure. Each row has statement node, span, name, what, owner name
  and declaration span. What 0, 1 or 2 means action, action prop or
  injected action, in that precedence order.

## expand_views.lsrk

Run `python3 -B shared/action-vendor.py DEST`. Take expand_views.lsrk,
expanded.lsrk, calls.lsrk, document.lsrk, action_roots.lsrk and the
generated action_kernel.lsrk from DEST. Use the generated expand_views.lsrk
from that directory. The vendor script assembles the view walk, bindings,
lifting, actions and requests with their private frames in one K module.
The expander imports the action passes at all entry points. Also take
derive.lsrk for explicit preparation. cs_expand_views takes a fresh cs_expanded_begin
draft, its unedited lease, entry, link, instance and owner arenas,
an empty call arena, and the same six document pools with spare
capacity. It appends a checked component, seals the draft and
preserves the original document IDs.

* Pass compiled component IDs and authored Node.Use IDs as two u32
  slices. In selective mode, a use targeting a compiled component
  stays in the output. When restrict_sites is true it must also occur
  in the second slice. Other modes ignore both slices.
* cs_expand_checked uses the same arguments with editable text
  followed by an empty Arena[u32] for errors. It continues after
  unknown components, recursion and depth refusals. Each refused
  site contributes one SyntaxError ID in encounter order. Repeated
  uses of the same error ID at one site share that refusal. Check view.errors
  and read cs_expanded_error before using the surviving siblings.
* cs_expand_checked_regions takes the same arguments as
  cs_expand_checked followed by an empty edit Arena[u32]. On success
  When and Each tags begin at one, in preorder. Read regions.at(tag-1)
  for the instance that declared a region. Retain the arena for this
  generation and revision only. A refusal invalidates the draft.
  Both checked entries resolve local calls across the file before
  expanding children. They lift states, derives and actions, preserve
  caller scopes through slots and injects, and keep the original
  handles readable. They do not expose a thunk arena. Use the tables
  entry below when the caller needs captures.
* cs_expand_checked_tables takes the cs_expand_checked_regions arguments
  and an additional empty edit Arena[CsThunkView]. It publishes a
  thunk for each nontrivial value prop on an inlined use. Read
  cs_expanded_thunk by index. Names are @argument:prop#N. N begins at
  one and excludes retained sites. Each row keeps the resolved Expr,
  parameter span, declaring instance and innermost arm or instance
  owner. Simple identifiers, numbers, strings, bools and untyped none
  need no thunk. Typed values use the ascribed expression. Retained
  calls keep their own instance and their children expand in the
  caller's scope. Use this entry when building lower's thunk index.
* cs_expand_checked_tables lifts ordinary child states to Component
  field 5. Original states precede lifted ones. Each name has the
  suffix #N with the same serial as argument thunks. Read the
  corresponding cs_expanded_owner by field 5 and index. Initializers
  see every state of the instance, even a later declaration. A retained
  use contributes no lifted state. Persist markers and tasks keep
  only the root declarations. The expanded component starts with
  empty members tables. The original component retains its paths.
* Before expanding uses, checked expansion appends one ungated
  exactViewport or exactPage resource per child declaration to
  root field 8, including declarations in unused components.
  The name is resource@component. Each instance reads that same
  resource. Arguments, placeholders, each, pages or a gate exclude
  a resource from sharing.
* Fields 8 and 9 include per-instance resources and mutations
  outside regions. Their names use the same #N suffix as states.
  Each entry has a cs_expanded_owner with its instance. The root
  owns its declarations and the shared devices. A gated device
  belongs to its instance. Arguments and gates see the same scope
  as state initializers. Refresh lists point to the lifted resource
  names and retain the authored spans. Action targets for send,
  refresh, more and retry use the same table. A local let can hide
  a resource target. A parameter hides value reads only.
  Region placement, each, pages, mutation continuations, route
  requests and early-state settlement remain incomplete. The
  adapter cannot yet provide the early state index or its errors.
* Field 10 lists actions in declaration and use order. Checked
  tables lift child assignments, lets and conditional bodies.
  A lifted action has the same #N suffix as its states. Its
  hidden parameters @capture:N:I precede the authored parameters,
  in prop then inject order. A handler call receives the supplied
  values before its explicit arguments. Use cs_expanded_owner with
  field 10 to recover the instance after selecting either root.
  Action parameters and branch-local lets mask reads. Writes still
  name the lifted state. With cs_expand_prepared_tables the action
  resolves derives using its hidden parameters and lifted states.
  This extra scope creates no additional thunks. Host commands
  retain their names. Child local calls need the plan below.
  Option and enum matches enter their arm bindings once per list.
  A local let stays in its arm. An outcome match requiring a resource
  map or an unbound child command can still return 4.
* Value injects use the nearest enclosing provider. Bind each value
  in the declaring component's environment before entering child
  views. In typed mode the injected value keeps its ascription.
  Nontrivial injects follow props in the argument thunk table.
  Missing bindings produce syntax-missing-provide in declaration
  order. A handler can read a supplied action prop or inject
  by name or invoke it with explicit arguments. Forwarded arguments
  follow any pre-bound arguments. Action inputs do not produce
  value thunks or hidden value parameters. When a child action
  calls a supplied action, each pre-bound argument becomes a
  hidden parameter named @capture:N:aP:J. N is the instance serial,
  P the prop or inject index and J the argument index. Finalize
  these calls with cs_expand_action_roots before consuming the
  checked or hygienic body.
* A default or named slot restores the use site's substitution range, instance
  provider and enclosing fill at every children node. The display arm remains
  the placeholder's. A named placeholder concatenates the bodies of
  all matching sections in caller order. A default fill excludes
  those sections. Unused fills create no instances. The checked
  entries record syntax-no-slot and syntax-children-without-slot
  alongside the other ordered refusals.
* A result of 0 publishes the view. A result of 2 requests more
  capacity and 3 rejects invalid state. Retry from fresh storage.
  A result of 4 leaves the view unpublished. It covers unsupported
  control nodes and other declaration lifting. cs_expand_views
  also returns 4 on the refusals that cs_expand_checked collects.
* Explicit arguments override defaults. Defaults keep the declaration
  expression and its span. Checked expansion reports syntax-missing-prop
  once per use in declaration order, supplies an absent value for
  missing inputs and keeps the remaining view. Substitution follows positional
  expressions, attributes, conditional tests and forwarded arguments.
  Both conditional arms expand in order. Checked expansion renames
  loop items, optional indices, view locals and option patterns
  with #viewN, where N is the instance serial (0 at the root).
  The list and local initializer see the outer bindings. The loop
  key sees the item, and only the some arm sees its pattern name.
  Multi-arm matches use the same suffix for variant bindings
  except _. Owner.arm follows the zero-based arm index. An outcome
  subject still needs a resource map and returns 4.
  The read-only cs_expand_views cannot allocate renamed spellings.
  Files with a route table still need route expansion. Replacing a name
  preserves its reference span. Replacing it with an expression
  preserves the caller expression. Mode 3 wraps supplied values
  with their declared types. Full and verification modes also wrap
  none, empty lists and enum values. The untyped leaf scan descends
  into nested values and stops at type ascriptions and arrows.
* Arrow parameters, option and variant patterns and generated let
  bindings shadow substitutions in their bodies. A free name in a
  supplied expression can require a fresh spelling ending in @N.
  When a computed input is read repeatedly, checked expansion can
  insert a let inside a branch or callback. A generated name that
  clashes with a supplied value uses @bN. The initializer retains
  its caller scope. Clock-dependent values and composed substitutions
  still need more coverage.

### Preparing derives

From this crate run `python3 -B shared/action-vendor.py DEST`. Take
derive.lsrk, action_roots.lsrk and action_kernel.lsrk with expand_views.lsrk, calls.lsrk,
expanded.lsrk and document.lsrk from DEST. Before cs_expanded_begin,
run cs_prepare_derives with the normalized lease, entry and link
arenas, an empty edit Arena[CsDerived], the six writable pools and
independent u32 scratch. Its scratch holds the dependency matrix and
the substitution stack. Reserve at least n*n + 6*n words before
stack space for a component with n derives. The operation appends
reachable bindings in declaration order. It retains the original
File and authored components. Status 2 requests fresh storage and 3
rejects invalid input. Discard a failed attempt.

Keep the resulting plan with the lease. Each CsDerived has u32
generation, revision, component, bindings and error fields. Bindings
is an edge range of Binding rows. Error is a SyntaxError row or
4294967295. Pass this same plan as the last argument to
cs_expand_prepared_tables after the cs_expand_checked_tables
arguments. Each inlined use adds its derive thunks after its argument
thunks. A failed component contributes a diagnostic at each expanded
use and substitutes absent values. Retained or unreachable uses
produce no derive errors. The checked regions and tables entries
use 1024 temporary u32 words to prepare calls and derives. For
larger graphs use explicit plans and cs_expand_local_tables.

### File and retained action calls

Use cs_expand_file_actions from expand_views.lsrk before cs_expanded_begin.
It resolves local calls in declaration order, including the root and
unused components. Each component with actions gets one plan row.
The older cs_prepare_local_actions in derive.lsrk prepares only the
children for callers resolving the root separately.
Use the same argument order as cs_prepare_derives with an empty
Arena[CsLocalActions] for the plan. Each row has five u32 fields
in order, generation, revision, component, actions and errors. The
last two are edge ranges into the same normalized lease. Keep both
plans with the original file. Neither operation changes authored
component IDs.

For the retained-component pass in analyze/rereads.rs, call
cs_retained_actions(lease, edit entries, edit plan, component, cells,
ranges, kinds, edges) with the authored Component ID. It returns an
edge range of type 49 actions, or 4294967295 for a stale or missing
plan. Use the original component for derives and state. No inlining
of the retained view is needed. The plan includes nested branches,
local calls and their parameter lets. Each action retains its spans.

Call cs_expand_local_tables from expand_views.lsrk with the
cs_expand_prepared_tables arguments followed by the local action
plan. Each child call uses the lifted target's name. Captured
arguments precede authored arguments and their let bindings precede
the callee body. Local call errors are reported once per component
in declaration order, even when a component has no uses. A stale
plan returns 3. Insufficient temporary space returns 2.

### Checked and hygienic roots

Run `python3 -B shared/action-vendor.py DEST` from this crate. Take
action_roots.lsrk, action_kernel.lsrk, expanded.lsrk and document.lsrk
from DEST alongside the view expander and calls.lsrk. The kernel
includes the K substitution pass and needs no Rust callback.

After the checked table operation seals the view, call
cs_expand_action_roots once with the same view, lease, entry, link,
owner and error arenas, the six writable document pools, independent
writable u32 scratch and a hygienic flag. CsActionRoots returns
generation, revision, status, checked and hygienic in that order.
On status 0 both Component IDs belong to the same lease. Original
declarations remain readable. The flag selects the active root in
view.root and its field 10 owner rows. Read view.errors again after
this call. Same-component errors including cycles come before
use-site errors. Errors from resolving marked action props and
injects follow the use-site errors. Nested calls and branches use the substitution
pass's parameter, binder and capture rules.

Status 2 needs fresh storage with more room for temporary graphs,
the two surviving trees or scratch. Status 3 rejects invalid handles
or inconsistent action owner tables. Discard the draft on
failure. Failed replies have generation zero and absent root IDs.

### Single-root action expansion

Call cs_expand_actions in expand_views.lsrk on the sealed view with
its lease, entry, link and owner arenas, six writable pools and a
hygienic flag. Nested calls and branches use the same pass as
cs_expand_action_roots. The flag selects the checked or hygienic
component. The active root and its owners change together. Use
cs_call_host in calls.lsrk for the reserved host commands.

Status 0 commits, 2 requires more storage and 3 rejects invalid
input. Status 4 means new action diagnostics require the error
arena of cs_expand_action_roots. Existing view diagnostics remain
available. The single-root entry uses 1024 temporary u32 words.
For larger graphs call cs_expand_retained_actions in action_roots.lsrk
with independent editable u32 scratch immediately before the flag.

### Expansion rows and collection writes

For a syntax join including inline use cs_tree_put with 115 to 119
and the additional tuple kinds 203 to 207 in [PLAN.md](PLAN.md).
The public reader shared/document.lsrk accepts them in the same
generation as their root Component. Traverse single fields with
cs_ast_child at index zero and list fields at each ordered index.
Read primitive cells with cs_ast_field. A published Expanded row
is a separate result handle. cs_tree_publish still takes a File.

Copy shared/writes.lsrk with document.lsrk and locations.lsrk.
Use cs_writes_begin on a live lease and keep one empty
Arena[CsSpanEntry] for that revision. cs_writes_read imports a
(Span, CollectionWrite) pair. cs_writes_set takes the two row IDs
directly. cs_writes_get returns the write row or 4294967295. Read
the arena in coordinate order. Drop it before changing revisions.

## Parser calls for independent K modules

Run python3 -B shared/parser-vendor.py "$work" from the syntax
directory. Copy parser.lsrk, children.lsrk and pending.lsrk together.
The generated parser is the transitive closure of the published
operations over the ordered production join. It has no host exports.
Import CsLexResult, cs_lex, CsParser, cs_p_boot, CsResult and CsSpan
from parser.lsrk. Keep the token words and matching lexer text live
until pending calls are resolved. Loan exactly 11 words per token
including EOF. The cursor owns the unpublished suffixes.

* Use CsChildBlock and cs_child_block from children.lsrk in place of
  a generic block callback. A nonzero initial pending value is the
  open error. cs_child_next returns 0 to close, 1 for a live item,
  2 for an isolated item or 4294967295 for a bad frame. Keep the saved
  CsParser and use fresh side storage for an isolated child. Supply
  the next unread position and one CsResult to cs_child_resume. A
  refused child closes the frame to further requests. A disabled
  child's parser counters roll back while token progress and completed
  events survive. cs_child_close enforces the required item count
  and emits the enclosing event once. Release child scratch on return.
* Use cs_p_statement and cs_p_statement_close for a statement head and
  its terminator. cs_p_action consumes supported nested actions over the
  expression builder. See [the cursor guide](cursor/README.md) for action
  state, terminator and collection child requests. For status 201 the
  source reader provides the write-aware statement operation in
  shared/source_writes.lsrk. Standalone callers can use cs_source_read
  on the enclosing source to get the complete action and write table.
  cs_p_attr_value has
  the cs_ex_parse state and loans without its mode argument. Start at
  the first value token, with the EOF-inclusive count in word 1. It
  returns a type 58 row and updates the existing occurrence when
  folding the negation of a number. Only consume results on status 0.
* Import CsPendingCall and cs_pending_receive from pending.lsrk.
  Pass the live five-word pending records from cs_p_expr_effects,
  the entry index and the half-open interval of proposed edits.
  cs_pending_put appends at len or replaces an existing record.
  cs_pending_find searches by token ID and method bit. The caller
  keeps the argument list, token, lexer text and edits in one
  generation. cs_pending_resolve needs five scratch words, one
  output ID and one plan per record, plus the selected edit IDs.
  Success publishes a stable free-call then method permutation
  and an edit count. Discard all outputs on failure. The original
  arena order is unchanged.
* Use cs_p_source_text on a single source loan, with five state
  words initially zero and two u32 words per source line. Word 0
  caches the line count. Mode 0 places the numeric spelling's byte
  bounds in words 1 and 2. Mode 1 copies the margin spelling and
  gives its four coordinates in words 1 to 4. Start over on source
  replacement. Check the returned status before reading the result.
* Use cs_span_at, cs_span_point and cs_span_token for runtime spans.
  cs_span_eq, cs_span_cmp and cs_span_hash use the four coordinates
  in declaration order. The hash operation writes that word stream
  for the caller's hasher. cs_span_fmt and cs_span_debug_fmt render
  the location and compact Debug form. Rust still owns const contexts,
  alternate formatting flags and the choice of caller hasher.

Run bash shared/parser-check.sh for independent imports, three-arm
tests and the native and Wasm builds. Only the test entry is exported.

### Resuming declaration and view requests

The generated parser.lsrk also exports cs_p_decl_loan, cs_decl_parse,
cs_decl_step, cs_decl_query, cs_view_step, cs_view_packed_step,
cs_view_capacity and cs_steps_parse. Use separate 32-word checkpoints
per live declaration or view. All child IDs belong to one parse attempt.
Private construction rows stay with their own producer.

For example, start resource operation 42 with an empty reply slice.
When it returns 402 and header word 4 is 3, send its value as the cursor
for view operation 10. Supply cumulative alias byte ends in triples
and the associated names. Initialize view word 10 to 4294967295. Word
6 is the event count or 4294967295 to disable events. On success save
the resolved target bytes in the document. Append four reply words
in order, the operation, requested cursor, view word 2 and target ID.
Resume the declaration with that prefix. Operation 2 asks for the
argument list. Store the list and reply in the same format. Drop the
frame on error. Keep any published diagnostic. A stale starting cursor
is status 403. For short packed view loans, restore the saved checkpoint
before retrying with the indicated capacity. See the [declaration
contract](decl/README.md#calling-the-parser) and [view frame
layout](view/README.md#runtime-contract) for other requests.
