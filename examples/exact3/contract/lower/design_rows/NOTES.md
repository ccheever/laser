# Joining the design rows group

## For the lead

No frozen declaration changes. Join sources.txt once in manifest order.
The installer exported by oracle/adapter/install.py accepts the scratch
contract/lower/src path and defaults to the generated cl_ffi crate.
It copies the test blocks verbatim and adds the private dr_view module.
Call it before a replacement of either original theme file. The
standalone library aliases dr_ffi instead.

The remaining ownership dependency for theme/rows.rs is the live
ClDesignScan and bound ClLowerCx from design. That group currently
publishes the interface for cl_theme_retained_scan, cl_theme_profiles,
cl_theme_fold, cl_theme_bind, cl_theme_leaves and cl_theme_scan_words.
The scan must own the syntax and type identities, declared file list,
class expansions, contexts, synthetic values and saved parameter names
until the final update. Preserve one generation across all row requests.
The available cl_values_check_style_value returns producer requests.
cl_styles_tokens_named consumes leaf and measure responses from that
same theme. Standalone fixtures borrow these services from the pin.
The joined runner picks up the parent's landed adapters.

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
* cl_rows_font_step issues canonicalize then metadata for a single
  file. The next phase echoes generation and serial. A retargeted path
  finishes before metadata. Status 0 means current, 1 stale, 2 short,
  3 pending, 4 canceled, 5 invalid. There are no owned file handles.
* Query places prepend the representative ordinal to ClPlace. A span
  ID preserves expression identity even when the four coordinate words
  match. Verdicts are outside, pass, deferred (CL_NONE, CL_NONE minus
  one, CL_NONE minus two) or an error span ID. cl_rows_request requests
  stop, after, before or first in that order. Before is lazy. Recheck
  the entire authored span and element key. Results are place ordinal
  and relocated error span pairs. Preserve error ID and message from
  that representative's provider. No partial result on an absent fold.

## Aggregate observations for the lead

In this join the inventory audit stops with
`AssertionError: contract/lower/src/termination.rs`. GROUPS.tsv lists
term as done and its own ledger has partial entries. The standalone
project() membership and path checks on design_rows pass. This ledger
uses 575, 551 and 1,211 physical lines. The aggregate counts the empty
line after the final newline and returns 576, 552 and 1,212.

The first parent installer run stopped in install_styles.py line 57 on
`assert 'omitted_styles' not in text`. Expressions' eval.rs emits both
style maps with Default::default(), while the installer matches the
BTreeMap::new() spelling. The joined harness normalizes only the two
empty map expressions in the scratch copy before invoking the parent.
Please accept both spellings in the shared installer.

The joined runner completes the lower and exact-engine-origin stock
suites, then stops at run.py's locale trace check with
`dependent did not reach locale modules ['intersect']`. The latter
suite completed 199 distinct bindings. Its observed locales are frames,
live_time, media and strings. No cl_intersect binding was observed. The
scratch attrs.rs still calls the installed margin adapter. The trace
requirement remains enabled. See joined.json for the actual lists.
