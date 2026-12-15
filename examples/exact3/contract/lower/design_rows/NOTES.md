# Joining the design rows group

## For the lead

No frozen declaration changes. Join sources.txt once in manifest order.
The installer exported by oracle/adapter/install.py accepts the scratch
contract/lower/src path and defaults to the generated cl_ffi crate.
It copies the test blocks verbatim and adds the private dr_view module.
Call it before a replacement of either original theme file. The
standalone library aliases dr_ffi instead.

Please add theme/rows.rs (1,211 lines) to the inventory of consumers of
the retained ClDesignScan generation. This group uses the landed
cl_theme_scan_words and cl_theme_leaves directly. The reuse decision,
synthetic survivor compaction and CSS tuples in design do not yet
produce a bound ClLowerCx. We need the following loans under one
ClLowerCapture generation, with IDs valid until the last preview.

* Supply ClDesignSaid.attr and ClFonts.attrs as indices into the same
  Attr and Expr tables used by class expansion, values and styles.
  Preserve source spans, the declared font and file tables, enclosing
  font lists and the identity of each scope and shapes pair in ClTyping.
* On profile, fold and bind, return the bound context, dial entries,
  synthetic names and parameter mapping for that generation. Provide
  the matching scope lookup, let push, member and unify operations,
  font reads, tokens_named and check_style_value on those IDs. Return
  the diagnostic span and shown error under the same context. A before
  request must be able to obtain its own binding lazily.

The existing records in types.lsrk suffice for handles. No second
declaration is needed here. Until that producer exists, the scratch
overlay lends the live Rust payloads and an isolated Quiet sink.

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

At 549c1a092f the shared inventory stops at bundled.rs. GROUPS.tsv
marks assets done and its ledger lists bundled.rs as partial. The
design_rows projection covers all three paths and counts 2,340 newline
segments, or 2,337 physical lines.

The joined parent rejects different copies of vendor/color/common.lsrk
under groups and warnings_content during assembly. See joined.json.
The scratch installer still accommodates the two empty map spellings
in the expressions template when assembly reaches that stage.
