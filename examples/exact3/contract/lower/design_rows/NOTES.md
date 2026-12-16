# Joining the design rows group

## For the lead

No frozen declaration changes. Join sources.txt once in manifest order.
The installer exported by oracle/adapter/install.py accepts the scratch
contract/lower/src path and defaults to the generated cl_ffi crate.
It copies the test blocks verbatim and adds the private dr_view module.
Call it before a replacement of either original theme file. The
standalone library aliases dr_ffi instead.

The four published interfaces are now used for theme/rows.rs.
The production join reads shared/occurrences.lsrk, shared/design.lsrk,
shared/classes.lsrk and shared/theme.lsrk from the parent. It also
uses styles/class_store.lsrk and the params fold selector. No frozen
record needs to change. The following producer operations are missing.

* Give ClLowerCapture a job that owns ClDesignScan, ClDesignState,
  ClThemeStore, the class sources and the visit table from scan through
  the last preview. Keep the prior design separate and lazy. A change
  in generation must invalidate all associated handles together.
  cl_design_cached supplies a names handle. Please expose the actual
  table behind it with each owner, direct names and bases in fold
  order. The current consumer receives only a checked Folding, so it
  admits those names once per query and cannot reuse the producer job.
* For each ClDesignSaid.attr and every class part 1 handle, supply an
  Attr, its Expr, source and literal spans and the ClTyping scope and
  shapes for that visit. The end of a capture must release these after
  the last read. A ClOccurrence distinguishes visits but carries no
  expression body. A ClClassSource supplies IDs but cannot itself
  perform class::rows pairing and shorthand synthesis for a choice.
* In the scan integration, pass one ClDesignDeclared handle to each
  ClFonts record. The backing data must contain the font declarations
  including faces and weights, and each auto file's authored path,
  resolved path, u64 length and optional modification time. The
  design group can consume cl_rows_capture's row and place prefixes,
  cl_rows_snapshot's first font ordinal and cl_rows_font_step's
  request stream. To lend these through ClDesignScan.declared, we
  still need a font producer and an owner for file observations
  beyond the invocation. The host currently supplies the snapshot.
* Bind the profile, synthetic names and parameters into one LowerCx
  for each selected fold. Expose scope lookup, let push, member and
  unify, font_use, tokens_named and check_style_value on these IDs,
  with the original error span and shown diagnostic. cl_theme_value
  supplies text IDs. It cannot bind the kernel or provide the quiet
  refusal sink. Keep that context live until all replies complete.

The standalone overlay projects the Rust objects for these operations.
The check exercises the shared stores within their K invocations.
It does not establish a persistent K generation across host calls.

## Calling convention

All row and span IDs are generation-local u32. Use CL_NONE for absence.
Text is validated UTF-8 from syntax. All edited buffers are disjoint.
Discard tentative outputs after any failed call.

* Inheritance uses triples of byte start, length, kind for dials, and
  four words per attribute for name start, length, style offset and
  style count. A missing name denotes a nonliteral. Work records
  comparisons, hits and misses, then kept and omitted lengths. Mode
  zero returns 3 for no allocation, mode one keeps only the retained
  list, mode two also writes omissions. Status 2 means short output
  and 5 means invalid input.
* Controls consume preorder elements with parent IDs, attribute ranges
  and span IDs. Syntax projection is in oracle/adapter/view.rs. Sibling
  services lend role overrides, positional switch facts and shipped
  target descriptions. K traverses parents and branches, consults the
  schema and returns warning kind, span and exclusive byte end triples.
  CL_NONE asks for more space and CL_NONE minus one refuses the view.
* cl_rows_identify takes two u64 words per cell plus exclusive cell
  ends. Tags 0, 1 and 2 mean exact bits, expression equality and
  formatted numeric identity. Strings include byte lengths. The result
  is the first matching ordinal. cl_rows_capture resolves the name,
  font context, type and expression ordinals before grouping.
* cl_rows_folded takes touched names followed by groups containing one
  owner and its names and bases, then literal spellings. Pass exclusive
  string ends for each group. K admits the table, builds the reverse
  edges and visits all candidates in the same invocation. Supply two
  edge words per reference. The other work sizes match cl_rows_select.
* cl_rows_class takes concatenated declaration names and triples of
  name end, span ID and attribute end. Give it three index words per
  declaration plus three, and four pool bytes per name plus the name
  bytes. CL_NONE as the source requests current lookup. A span selects
  the first original declaration. Zero means missing, one plus the
  attribute count means found, CL_NONE means invalid or short. The File
  view includes parameterized styles because Fonts::of searches all
  declarations. It uses no inherited omissions.
* cl_rows_theme reads inherited, name, optional role, default, kind,
  span and tuple end. It returns one inherited byte and one text ID
  per row. The Quiet sink requests the default with mode CL_NONE.
  Other modes use the selected tuple or fall back to the default.
* cl_rows_select takes touched names, reference and owner pairs, then
  literal spellings in one byte slice. Give each string an exclusive
  byte end. Each row has flags, style end and text ordinal end. Reserve
  the prefix length for IDs and hit bits and at least the longest
  literal length plus one word for scanning. cl_rows_leaf_order takes
  four words per postorder node. The high word reports all-numeric,
  the low word the leaf count. CL_NONE requests a larger work buffer.
* Occurrence keys hold name, context, type, site kind, value span and
  value ID. Site kind 0 uses a whole expression, 1 an arm, 2 a plain
  literal. Each eight-word offer has the ClDesignSaid fields plus the
  authored span. cl_rows_materialize writes per-offer IDs, ClRow fields
  plus place end, and all six ClPlace fields in stable group order.
  Its output buffers need n, 6n and 6n words for n offers.
* cl_rows_program takes preorder kinds with both let operands, both
  conditional arms and the member object. Reserve four words per node.
  An opcode and node ordinal request root load validation (10), shape
  evaluation (kind), let push (6) or pop (11). Zero instructions reject
  unsupported shapes. CL_NONE rejects malformed input or capacity.
  cl_rows_calls combines the program with operand and scope allocation.
  Give it another ten words per node for five-word requests. The first
  two fields name the operation and expression, followed by scope and
  two operand slots. Slot zero is the root, slot i+1 the reply to i.
  The high result word selects the final type, the low word the count.
* cl_rows_snapshot reads the candidate triples before selection and
  returns the ordinal of the first row with a font snapshot. The
  caller checks only that snapshot even if its file list is empty.
  CL_NONE means no snapshot, CL_NONE minus one rejects malformed
  descriptors. The actual Declared object remains in the producer.
* cl_rows_font_step issues canonicalize then metadata for a single
  file. The next phase echoes generation and serial. A retargeted path
  finishes before metadata. Status 0 means current, 1 stale, 2 short,
  3 pending, 4 canceled, 5 invalid. There are no owned file handles.
* cl_rows_service asks for an ancestor font read (8), own font read
  (9) or leaf classification (10) before issuing the judge operation.
  cl_rows_review interns spans, relocates places and errors, and
  returns the next request with its before count in the high word.
* Query places prepend the representative ordinal to ClPlace. A span
  ID preserves expression identity even when the four coordinate words
  match. Verdicts are outside, pass, deferred (CL_NONE, CL_NONE minus
  one, CL_NONE minus two) or an error span ID. cl_rows_request requests
  stop, after, before or first in that order. Before is lazy. Recheck
  the entire authored span and element key. Results are place ordinal
  and relocated error span pairs. Preserve error ID and message from
  that representative's provider. No partial result on an absent fold.

## Aggregate observations for the lead

At e8e8008207 the parent inventory passes for all 186 files. This
group contributes 2,340 newline segments or 2,337 physical lines.
Parent assembly stops with an unreviewed difference between
controls/vendor/color/common.lsrk and vendor/color/common.lsrk.
See joined.json for the failed command and pin.
