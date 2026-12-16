# Layout corpus ownership and handoff

The lead maintains the frozen [shared.lsrk](shared.lsrk), the group manifest,
the crate index, the root checks, frames, generator and the active inline port.
Each assigned group writer owns
only its named directory. [GROUPS.tsv](GROUPS.tsv) assigns each source and
test once. [scope.tsv](scope.tsv) records physical lines and kinds, including
tests embedded in source files in the source total. The root coverage table
reports frames only. Each group other than frames supplies its own coverage.csv, check.sh,
evidence.json, research and oracle. No duplicate claims. Request shared edits
in your own NOTES.md. Do not fork a schema.

## Order of integration

The manifest is topologically sorted. Ready means work can start using these
records and real Rust inputs even before integrated producers land. Needs
names the producers for linking. The generator calls into ranges on scalar
family ordinals. Plotting variety and scoring generated cases are consumers
of ledger data in tests only. The ledger group owns the reduction and replay
cycle. Engine and capture tests which need that cycle link after ledger.
The inline group owns the paragraph digest used by its comparison path.
Its adapter passes both page assets, observation bytes, font and HTML.
Use lc_inline_digest_inputs to select the pair via shared/digests.lsrk.
Stage shared.lsrk, digests.lsrk and selector.lsrk as siblings. For a
single-source build, join them only once alongside inline/compare.lsrk.
The equivalence group consumes other groups' case lists only in its tests.
Use a local K producer only for a missing operation, name it in research.md
and remove it at integration. A host-supplied final answer cannot stand in
for K work.

| Writer | Rust lines | K entry points, data owned and lifetime |
|---|---:|---|
| frames | 793 | lc_ranges_containing, lc_ranges_selected and lc_ranges_seeds expose immutable corpus metadata. lc_geometry_compare_all and lc_geometry_unpublished_in borrow two frame tapes. The caller takes the returned prefix. lc_scroll_hosts_activate publishes bars and freezes together. A fresh measurement store per layout round owns indexed posts, lookups and counters until the last observer drops. lc_box_page_page and lc_box_page_read produce HTML bytes and six-word rows. |
| styles | 1,648 | lc_property_declaration, lc_property_apply and lc_property_simpler own CSS, style writes and alternatives. lc_document_set maintains property order. lc_document_computed, lc_document_html and lc_document_browser_html_as read a tree. Document storage owns node, child, property, value and UTF-8 arenas, and releases them together. |
| generator | 2,418 | lc_generate_generate(seed) starts one SplitMix stream, chooses the family and stratum and transfers a finished tree to the requester. lc_generate_stratum and lc_generate_population expose labels and counts. Failed generations drop the draft. |
| engine | 2,077 | lc_engine_read_for and lc_engine_read_seeded_for own the viewport, registry, shaping replies, solver jobs, slice credit, projection and retries. lc_lines_paragraphs, lc_lines_owners and lc_lines_attribute keep segment, control and line spans until projection. Release solver handles on every exit. Transfer one reading or a harness error. |
| captures | 1,120 | lc_browser_start_for and lc_browser_capture_candidates own child-session requests and response validation. lc_captures_parse_both, lc_captures_render_frames, lc_captures_record and lc_captures_sample own framing, digests, paired reads and rotation. Publish only valid pairs. Close pipes, wait for the child and discard temporary files on cancellation. |
| computed | 1,258 | lc_computed_names, lc_computed_engine, lc_computed_browser and lc_computed_agree own ordered property projections and normalization. Compare browser observations and release per-document diagnostics after aggregation. |
| ledger | 1,986 | lc_ledger_verify and lc_ledger_refresh own scores, maps and output. lc_reduce_one, lc_reduce_all and lc_representatives_verify own rewrites, witnesses, cluster text and fresh replay. lc_shape_key emits cluster bytes. lc_run dispatches arguments and consumes status. Release rejected candidates before trying the next, keep the last accepted tree, publish by atomic rename. |
| controls | 2,508 | lc_controls_mod_div through lc_controls_mod_browser_html build and render the separate interleaved control tree. lc_controls_families_all publishes an ordered control list. lc_controls_read_layout owns one job. lc_controls_client_capture owns a page batch and response checks. Keep the client alive across batches and close it on failure. |
| inline | 2,468 | lc_controls_inline_compare_with_digest owns the case/capture join, digest, comparison and ordered failures. lc_controls_seeds_turned_rows records changed edges. Produce spans, runs, line and repair cases. Own the batch through its last comparison. |
| blocks | 2,596 | lc_controls_clamp_clamps, lc_controls_floats_block_bands and the remaining README builders emit block, writing, clamp and style-control cases in order. |
| columns | 2,889 | lc_controls_column_nested_nested, lc_controls_columns_sizing and sibling builders generate fragmentation and placement cases. lc_controls_column_short_compare_as owns the shortened comparison. |
| grid | 1,784 | lc_controls_grid_static_rtl_controls and sibling builders generate track, ratio, placement and fractional cases. Use frames' page and six-word reader for fractional tracks. |
| flex | 2,303 | lc_controls_flex_column_ratio_controls and sibling builders own flex and scrolling cases, draw replay and removal checks. Release each draw after comparing its rows. Keep removal tests in Rust. |
| position | 1,998 | lc_controls_static_alignment_alignments, lc_controls_static_position_static_positions and place-space cases own alignment sweeps and their authored IDs. |
| replaced | 856 | lc_controls_positioned_ratio_controls and sibling builders own ratio, intrinsic, cyclic and SVG cases. |
| equivalence | 1,240 | lc_controls_equivalent_check and lc_controls_equivalent_mirror own per-rule copies. Compare both sides, record inapplicability separately and drop both trees. lc_controls_every_solver_* supplies cross-solver cases. |

The six specialized control producers from blocks through replaced all use the
same transfer. Build ordered LcCase rows with names and tree roots in private
storage, seal the batch, lend it to inline and release it after the last
consumer. Test functions remain Rust. The K producer and comparison must run
on their inputs. A test-only Rust module requires real case production or
observation in K before claiming any behavior.

## Frozen values and calls

Use the one declaration file as a sibling, staged byte-for-byte in scratch.
Import each public record by name. The freeze followed the public integer
field subset in LLP 0040.001.000. The pinned compiler also supports
passing a record to another module, declaration-only files and multi-file
target builds. Existing scalar and slice ABIs stay stable. A new group can
pass an imported record inside K. No shared sum declaration is needed.
Rust enums use u32 tags in declaration order, beginning at zero, with
payload columns in the named record. Use layout/api tags for its enums.

Keep checked constructors with private state. The lead joins the private
layout/api constants with the selected overflow helpers, builds the owner
separately, and joins its tests with the implementation for private access
in Pilot and the Wasm replay. The public module probe in oracle/records.py
stages shared.lsrk unchanged and imports each named record directly from
its declaring sibling. In addition to the 28 frozen records and 159 fields,
the probe passes LcCluster, LcFeatures, LcHtmlReader, LcDraw, LcRewrite
and LcCounts through a second module and back. All 34 records and 195
fields round-trip on native and Wasm. Use these imports for group interfaces.
[EXPORTS.md](EXPORTS.md) names the defining file for each additional record.
The schema probe imports each source once alongside the unchanged dependencies
from engine and the base table. No record name or layout changes. Parent
paths are rejected, so copy the declarations into the scratch build
directory as a sibling. Plain record imports do not require joining.
For native owners, import the 28 frozen records directly. The
[owner experiment](shared/owner-imports.json) checked all 159 fields
on two independent instances. The six other record publishers include
functions, which owner imports reject on 3214567e. Keep those operations
in an ordinary K caller, or join the needed definitions into the owner
in scratch. A native owner remains a separate build target.
For a joined build use vendor definitions, shared.lsrk, selected
groups in manifest order, replay last. Remove sibling imports only from the
joined build copy. Never concatenate duplicate vendor definitions. Use lc_
and Lc prefixes. Private helpers include the module name. Use the Rust
module path after lc_, replacing separators with underscores, then the item
name in snake case. README lists exceptions.

* The caller lends bounded backing slices. K alone reserves, indexes, charges,
  decides whether to publish and releases the logical allocation. Use u32
  indices, u64 seeds, byte totals and credit, signed raw i32 units, raw bits
  for floats. No saved slice or host pointer. Omitted row ID is 0xffffffff.
  Check offset before subtracting remaining length. Validate UTF-8 on entry.
  Writers return an i64 count, -1 for capacity, -2 for invalid input unless a
  group documents a richer status. A negative return publishes nothing.
  Reserve before editing a live prefix. Scratch beyond it can be discarded.
  A stopped job reports spent and remaining credit in LcProgress. A trap
  discards its entire draft and loses the last call's exact charge.
* Tree calls borrow root:u32, nodes, children, properties, values as u32
  slices and text as bytes. Row strides follow shared.lsrk field order,
  one word per 32-bit field with signed payloads reinterpreted. Producers
  receive editable columns and a five-word array of published lengths in
  that order. LcValue spans index nested value rows. Literal amounts use a,
  paired amounts a and b. NonEmpty keeps its head first. LcPart 0 is a text
  span, 1 names one LcBox. Case builders return case count into separate
  four-byte word rows with UTF-8 names. Use iterative tree walks.
  The inline writer exposes `lc_inline_tree` for one indexed LcCase at
  a time. See the [family indices and dimensions](inline/README.md).
  On emission, tag carries the enum ordinal and a carries any signed
  payload as raw bits. Scalar declarations use tag zero. Child IDs and
  property ranges address rows, not flattened word positions.
* A frame tape is Slice[i32], starting with the node count, then LcFrame
  headers, then rectangle words. The compare call takes want, got and
  edit result (eight i32 words in LcComparison order, low work word first).
  Return 0 on success, 1 for unequal node counts, 2 for invalid storage.
  Edge 0 means no difference, 1 box, 2 pieces, 3 fragments, 4 lines,
  5 scrollport, 6..9 rect, 10..13 piece, 14..17 line, 18..21 port,
  22..23 scroll. Rectangles use x,y,width,height. The whole-list unpublished
  call returns the number of IDs written to edit nodes:Slice[u32].
* Sets 0 and 1 mean development and held-out. Legacy corpus 0 spans six
  families. Added corpus IDs 1..13 each cover one. Lookup failure uses
  0xffffffff. The ranges seed query uses (corpus,set) to return a u64 start,
  with lc_ranges_len giving its extent. Bar bits 0 and 1 mean vertical and
  horizontal. Policies pack x in the low byte and y in the next. Publications
  are six i32 words. The engine calls the bar decision once per round.
* LcSeeds.flags bits from low to high mean current, panicking_solver,
  never_activates, swap_piece_indices, no_clamp, no_fit, no_alignment,
  percent_calc, repeat_round, glyphs, source_lines, host_work. Supply optional
  collections in separate output slices. LcReading.first and length index
  the frame tape or UTF-8 diagnostics. LcOutcome uses a difference row ID.
  LcWitness.change is 0 for signed delta and otherwise one plus the retained
  difference ID for presence. Never publish held-out geometry or reduction.
* The session issues LcRequest jobs with increasing sequence numbers.
  Op 0..7 means spawn, write, read, close, wait, file read, staged write,
  rename. Matching completions alone advance state. Discard stale replies.
  The host owns only process handles, I/O, time and raw storage. A failed
  child or file operation reaches the K owner as a failure, which must
  release incomplete work. Keep browser-only tests explicitly identified.

Use the original Exact3 reference and Cargo lockfile. The binary has no Cargo
dependent. layout/parity directly includes box_page.rs and checks the resized
grid digest. Use that real consumer for integration and record which code it
actually reaches. Never infer that parity exercised a different module.

## Parameterized control families

The first implementation of a family can publish a checked parameter
row, with a separate column per numeric coordinate or typed choice.
The caller holds scratch space. K owns position decoding, numeric
sequences and termination. The row is valid only on success. If K
publishes a whole tree it uses the generator tape. An adapter that
still evaluates the node template stays partial. The native harness
compares the ordered result to a private copy of the original function.

## Paged document rows

A 44-byte LcNode or 24-byte LcProperty can exhaust an arena's byte
budget well before exhausting u32 row IDs. For observe.rs the caller
owns pages for nodes, property lists and child slots. The base for each
page is the number of earlier rows of that kind. Pass row counts, never
byte offsets. Keep the pages alive through the final read.

Use lc_prop_set for a single sorted list, then lc_page_properties to
append it and stamp the draft node. Each list and each node's children
must fit one page of their respective kind. Use lc_page_node to reserve
child slots and append the node. The return value is the global row ID.
A failed push can leave an unpublished prefix. Discard the draft page
and retry with enough space. For lc_page_link lend the parent's node
and edge pages and the exclusive count of published nodes. The child can
be on another page. The missing ID is 0xffffffff. No byte multiplication
is needed across pages. The caller owns the page directory. The tests
use tiny pages with large base indices to exercise this addressing.

## Combined checks

Use `./check.sh build` for the fleet's combined build. In manifest order
it assembles all landed portable sources, including inline, then adds
the shared modules that are still unused. The same source goes through
Lean on native and wasm32. The measurements owner builds separately on
native. This path needs neither a Rust checkout nor recorded test results.
It runs no tests. Check the source hash and counts in the scratch
`build.json` against `combined.json` from a full run on the same commit.

For the Rust adapter the launcher selects `oracle/aggregate.py adapter`.
It adds canonical shared modules to the adapter inputs before the group
manifests. This avoids private copies. The original frames import probes
and individual group replays retain their own dependency lists. The
combined browser comes from captures. The computed group separately
checks its instrumented transport with the same session contract.

The full `./check.sh` runs the lead suite, every landed group check in
manifest order and both joined builds. A failing suite does not skip the
others. Run `./check.sh joined` to add provider, record and shared-module
probes to the portable build without the group suites. List relative,
ordered portable sources in each group's join.txt, including needed
vendors. Use one path per line and # for comments. The build reports
unlisted portable files before compiling. Frames uses SOURCES in
oracle/check.py for its list. Keep standalone owners out of the portable
list, and keep test inputs under tests or oracle. Without a manifest the
build discovers production files in sorted path order.
The root automatically drops byte-identical copies. Owner modules and
tests use the group's separate check. LEAD-NOTES.md carries decisions
and integration failures. A finished implementation in GROUPS.tsv keeps
the rung shown by coverage and evidence. The paired check requires identical named failures, counts, diagnostics
and suite exit codes. Run `./check.sh strict` to additionally require the
stock suites to pass. A stock failure still prevents a rung 3 claim.
