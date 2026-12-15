# Contract syntax exports

Import the following stable interfaces from the named file in
[shared](shared/). Each parser entry owns a separate session. Do
not share a live token loan or document IDs between files.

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
