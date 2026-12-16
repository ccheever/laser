# Stable layout/corpus K exports

Copy [shared.lsrk](shared.lsrk) and the indicated modules unchanged into one sibling directory. Import each record directly from its definition. The table and job imports use [table.lsrk](generator/vendor/base/table.lsrk) and [engine.lsrk](engine/engine.lsrk). An arena, its rows and all borrowed tapes live through one K invocation. The arena capacity is measured in bytes. Spans are zero-based and half-open. Discard a draft after a failed append unless the function documents rollback.

The [sibling tests](shared/tests) exercise each module with its imports. A public K operation lending an arena is internal to the linked graph. Export a caller-slice entry point for the host. See [PLAN.md](PLAN.md) for tag and lifetime rules.

## Frozen exchange records

| Record | Fields in declaration order |
|---|---|
| `LcSpan` | `first: u32`, `count: u32` |
| `LcProgress` | `status: u32`, `used: u32`, `spent: u64`, `remaining: u64` |
| `LcCorpus` | `family: u32`, `development: u64`, `held_out: u64` |
| `LcGenerator` | `stream: u64`, `seed: u64`, `family: u32`, `scenario: u32` |
| `LcNode` | `reduction_id: u32`, `element: u32`, `has_size: u32`, `width: u32`, `height: u32`, `property_first: u32`, `property_count: u32`, `text_first: u32`, `text_count: u32`, `child_first: u32`, `child_count: u32` |
| `LcProperty` | `kind: u32`, `tag: u32`, `a: i32`, `b: i32`, `first: u32`, `count: u32` |
| `LcValue` | `tag: u32`, `a: i32`, `b: i32`, `first: u32`, `count: u32` |
| `LcFrame` | `flags: u32`, `x: i32`, `y: i32`, `width: i32`, `height: i32`, `scroll_width: i32`, `scroll_height: i32`, `port_x: i32`, `port_y: i32`, `port_width: i32`, `port_height: i32`, `text_first: u32`, `text_count: u32`, `piece_first: u32`, `piece_count: u32`, `fragment_first: u32`, `fragment_count: u32` |
| `LcDifference` | `node: u32`, `edge: u32`, `mask: u32`, `expected: i32`, `actual: i32` |
| `LcComparison` | `node: u32`, `edge: u32`, `mask: u32`, `expected: i32`, `actual: i32`, `unpublished: u32`, `comparisons: u64` |
| `LcPublication` | `node: u32`, `overflow_width: i32`, `overflow_height: i32`, `port_width: i32`, `port_height: i32`, `measured: u32` |
| `LcParagraph` | `segment_first: u32`, `segment_count: u32`, `control_first: u32`, `control_count: u32`, `direction: u32`, `text_first: u32`, `text_count: u32` |
| `LcSegment` | `node: u32`, `first: u32`, `count: u32`, `em_bits: u32` |
| `LcSourceControl` | `first: u32`, `count: u32`, `scalar: u32` |
| `LcSeeds` | `flags: u32`, `glyph_id: u32`, `metrics: u32`, `slices: u32`, `shift_x: i32`, `shift_y: i32`, `extra_fragment: u32`, `line_node: u32`, `line_index: u32`, `line_shift: i32`, `overflow_bias: i32`, `math_argument: u32`, `omitted: u32` |
| `LcReading` | `tag: u32`, `node: u32`, `count: u32`, `first: u32`, `length: u32` |
| `LcCapture` | `seed: u64`, `expected: u32`, `first: u32`, `count: u32` |
| `LcOutcome` | `tag: u32`, `unpublished: u32`, `difference: u32`, `message_first: u32`, `message_count: u32` |
| `LcReduced` | `root: u32`, `expected: u32`, `actual: u32`, `difference: u32` |
| `LcWitness` | `reduction_id: u32`, `display: u32`, `parent_display: u32`, `edge: u32`, `change: u32`, `delta: i64` |
| `LcRequest` | `job: u64`, `sequence: u64`, `op: u32`, `first: u32`, `count: u32`, `expected: u32` |
| `LcCompletion` | `job: u64`, `sequence: u64`, `status: u32`, `first: u32`, `count: u32` |
| `LcControl` | `family_first: u32`, `family_count: u32`, `name_first: u32`, `name_count: u32`, `root: u32`, `job_root: u32` |
| `LcBox` | `span: u32`, `property_first: u32`, `property_count: u32`, `extra_first: u32`, `extra_count: u32`, `part_first: u32`, `part_count: u32` |
| `LcExtra` | `tag: u32`, `a: i32`, `b: i32`, `name_first: u32`, `name_count: u32` |
| `LcPart` | `tag: u32`, `first: u32`, `count: u32` |
| `LcCase` | `name_first: u32`, `name_count: u32`, `root: u32` |
| `LcTurn` | `case_id: u32`, `comparison: u32`, `rule: u32` |

## Property including Template payloads

[shared/properties.lsrk](shared/properties.lsrk)

Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication.

* `from "shared.lsrk" import LcProperty`
* `pub fn lc_prop_value(kind, tag: u32, a, b: i32) -> LcProperty`
* `pub fn lc_prop_span(edit row: LcProperty, first, count, limit: u32) -> bool` with `requires first<=limit`
* `pub fn lc_prop_find(edit rows: Arena[LcProperty], kind: u32) -> u32`
* `pub fn lc_prop_set(edit rows: Arena[LcProperty], value: LcProperty) -> bool`
* `pub fn lc_prop_emit(edit rows: Arena[LcProperty], payload: Slice[i32], start: u32, edit dst: Slice[i32]) -> i64` with `requires start<=dst.len`

## document::Node children and text

[shared/nodes.lsrk](shared/nodes.lsrk)

Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation.

* `from "shared.lsrk" import LcNode`
* `pub fn lc_node_new(id, element: u32) -> LcNode`
* `pub fn lc_node_text(edit node: LcNode, first, n, available: u32) -> bool` with `requires first<=available`
* `pub fn lc_node_append(edit rows: Arena[LcNode], edit edges: Arena[u32], value: LcNode, children: u32) -> u32`
* `pub fn lc_node_find(edit rows: Arena[LcNode], id: u32) -> u32`
* `pub fn lc_node_link(edit rows: Arena[LcNode], edit edges: Arena[u32], parent, slot, child: u32) -> bool`

## Vec<(String, Node)>

[shared/cases.lsrk](shared/cases.lsrk)

Append names and root IDs in order, find the first matching name and rebind its root. Discard a failed draft.

* `from "shared.lsrk" import LcCase`
* `pub fn lc_case_append(edit rows: Arena[LcCase], edit names: Arena[u8], name: Slice[u8], root, nodes: u32) -> bool`
* `pub fn lc_case_find(edit rows: Arena[LcCase], edit names: Arena[u8], key: Slice[u8]) -> u32`
* `pub fn lc_case_root(edit rows: Arena[LcCase], index, root, nodes: u32) -> bool`

## Frame and interval lists

[shared/frames.lsrk](shared/frames.lsrk)

Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists.

* `from "shared.lsrk" import LcFrame`
* `pub fn lc_frame_new(present: bool) -> LcFrame`
* `pub fn lc_frame_rect(edit frame: LcFrame, rect: Slice[i32], port: bool) -> bool` with `requires rect.len==4`
* `pub fn lc_frame_lists(edit rows: Arena[LcFrame], id, channel, first, n, limit: u32) -> bool`

## Reading, Emitted and Seeds

[shared/readings.lsrk](shared/readings.lsrk)

Collect Reading variants, retain refusal bytes separately from traps and apply seed shifts before publishing a frame.

* `from "shared.lsrk" import LcReading, LcSeeds, LcFrame`
* `pub fn lc_reading_add(edit rows: Arena[LcReading], tag, first, count, limit: u32) -> bool`
* `pub fn lc_reading_first(edit rows: Arena[LcReading], tag: u32) -> u32`
* `pub fn lc_seed_default() -> LcSeeds`
* `pub fn lc_seed_origin(edit f: LcFrame, seed: LcSeeds) -> bool`

## Capture and Expected batches

[shared/captures.lsrk](shared/captures.lsrk)

Append ordered seed records, locate a capture by its full 64-bit seed and replace its frame or digest span without changing its key. Mode 1 spans exactly 32 bytes of lowercase hexadecimal text. The producer validates the characters.

* `from "shared.lsrk" import LcCapture`
* `pub fn lc_capture_put(edit rows: Arena[LcCapture], seed: u64, mode, first, count, limit: u32) -> bool`
* `pub fn lc_capture_find(edit rows: Arena[LcCapture], seed: u64) -> u32`
* `pub fn lc_capture_relocate(edit rows: Arena[LcCapture], seed: u64, first, limit: u32) -> bool`

## Browser and Client request session

[shared/session.lsrk](shared/session.lsrk)

Drive the request, reply and close sequence for Browser and Client. Reject stale completions and always reap a started child.

* `from "shared.lsrk" import LcRequest, LcCompletion`
* `pub fn lc_browser_session(job: u64) -> LcRequest`
* `pub fn lc_browser_send(edit req: LcRequest, first, count, limit: u32) -> bool`
* `pub fn lc_browser_stop(edit req: LcRequest) -> bool`
* `pub fn lc_browser_ack(edit req: LcRequest, reply: LcCompletion) -> bool`

## Control with C, Part and Extra

[shared/controls.lsrk](shared/controls.lsrk)

Collect Control roots and C boxes with ordered text and child parts. Publish only checked family, name and job-root references.

* `from "shared.lsrk" import LcBox, LcPart, LcControl, LcExtra`
* `pub fn lc_control_box(span: bool, part, extra, prop: u32) -> LcBox`
* `pub fn lc_box_part(edit parts: Arena[LcPart], edit item: LcBox, tag, first, n, limit: u32) -> bool`
* `pub fn lc_box_extra(edit extras: Arena[LcExtra], edit item: LcBox, value: LcExtra) -> bool`
* `pub fn lc_control_push(edit rows: Arena[LcControl], value: LcControl, bytes, boxes: u32) -> bool`
* `pub fn lc_control_find(edit rows: Arena[LcControl], root: u32) -> u32`

## Node predicates and edit visitors

[shared/visitors.lsrk](shared/visitors.lsrk)

Replace node predicates with named operations and select reduction edits by the stored operation tag. Traverse only the caller-selected generating boxes.

* `from "shared.lsrk" import LcNode`
* `pub fn lc_node_first_empty(edit rows: Arena[LcNode]) -> u32`
* `pub fn lc_node_first_text(edit rows: Arena[LcNode]) -> u32`
* `pub fn lc_node_clear(edit rows: Arena[LcNode], index, kind: u32) -> bool`

## Case builder function tables

[shared/builders.lsrk](shared/builders.lsrk)

Replace stored FAMILIES callbacks with ordered builder requests. Dispatch 0–3 to lc_equivalence_tree, 4–5 to line or inset, 6–7 to forms or break_word and 8 to mirror_seed. The second word selects the outer axis and the third selects the local row.

* `pub fn lc_solver_builder(family, index: u32, edit plan: Slice[u32]) -> bool` with `requires plan.len==3`

## Frame seed and comparison hooks

[shared/hooks.lsrk](shared/hooks.lsrk)

Apply stored frame hooks before comparing. Tags 0–3 select unchanged, one-unit clamp error, pixel floor and one-column width. Count newly missing boxes against the baseline separately.

* `from "shared.lsrk" import LcFrame`
* `pub fn lc_seed_frame(edit rows: Arena[LcFrame], tag: u32, edges: bool) -> bool`
* `pub fn lc_seed_lost(expected, actual, baseline: LcFrame) -> bool`

## Command and file operations

[shared/files.lsrk](shared/files.lsrk)

Expand capture and cluster actions over each selected corpus and stop on a failed reply. For atomic_write, the host executes K requests 10–12 for write, rename and cleanup. Operation 13 retains the first error or zero on success.

* `from "shared.lsrk" import LcRequest, LcCompletion`
* `pub fn lc_each_command(edit req: LcRequest, action, first, n: u32) -> bool`
* `pub fn lc_atomic_write(job: u64, first, n, bytes: u32) -> LcRequest` with `requires first<=bytes and n<=bytes-first`
* `pub fn lc_file_complete(edit r: LcRequest, reply: LcCompletion) -> bool`

## Job step and shaping delivery

[shared/jobs.lsrk](shared/jobs.lsrk)

Drive engine/engine.lsrk lc_engine_solve with each job poll. Keep the outstanding ticket span in K, then deliver shaping replies in order. Codes 0, 1 and 2 mean success, shape error and delivery refusal.

* `from "shared.lsrk" import LcSpan`
* `from "engine.lsrk" import lc_engine_solve`
* `pub fn lc_job_start(edit state: Slice[u64], edit batch: LcSpan, slices: u64) -> u32` with `requires state.len==3`
* `pub fn lc_job_poll(edit state: Slice[u64], edit batch: LcSpan, event: u32, tickets: Slice[u64]) -> u32` with `requires state.len==3`
* `pub fn lc_job_reply(edit state: Slice[u64], edit batch: LcSpan, tickets: Slice[u64], ticket: u64, result: u32) -> u32` with `requires state.len==3`

## Cluster bindings and scores

[shared/clusters.lsrk](shared/clusters.lsrk)

Bind the cluster shape to an arena row with the vendored byte map. Accumulate counts and retain the first minimum under the Rust nodes, properties, text bytes, HTML bytes ordering. The candidate is an index into the reduction arena.

| Record | Fields in declaration order |
|---|---|
| `LcCluster` | `seed: u64`, `count: u64`, `candidate: u32`, `nodes: u32`, `properties: u32`, `text: u32`, `html: u32` |

* `from "shared.lsrk" import LcSpan`
* `from "keys.lsrk" import lc_key_get, lc_key_see`
* `pub fn lc_cluster_new(seed: u64, candidate: u32, score: Slice[u32]) -> LcCluster` with `requires score.len==4`
* `pub fn lc_cluster_less(a, b: LcCluster) -> bool`
* `pub fn lc_cluster_bind(edit rows: Arena[LcCluster], edit slots: Slice[u64], data: Slice[u8], shape: LcSpan, value: LcCluster) -> bool`

## Paragraph source owners

[shared/paragraphs.lsrk](shared/paragraphs.lsrk)

Collect text segments and source controls in append order. Source ranges are relative to the paragraph, atomic inlines reserve one unowned byte and a block boundary starts a new paragraph. Resolve a source offset to its authored node.

* `from "shared.lsrk" import LcParagraph, LcSegment, LcSourceControl`
* `pub fn lc_paragraph_new(first, segment, control, direction: u32) -> LcParagraph` with `requires direction<=1`
* `pub fn lc_paragraph_append(edit p: LcParagraph, edit segments: Arena[LcSegment], node, n, bits, bytes: u32) -> bool`
* `pub fn lc_paragraph_control(edit p: LcParagraph, edit controls: Arena[LcSourceControl], value: LcSourceControl) -> bool`
* `pub fn lc_paragraph_owner(p: LcParagraph, edit segments: Arena[LcSegment], offset: u32) -> u32`

## Property lookup by declaration

[shared/declarations.lsrk](shared/declarations.lsrk)

Index name:value spans in the immutable declaration tape. Collect generated and simpler values into a dedicated property arena. A repeated spelling replaces its payload without changing its row ID.

* `from "shared.lsrk" import LcProperty, LcSpan`
* `from "keys.lsrk" import lc_key_get, lc_key_see`
* `pub fn lc_declaration_find(edit slots: Slice[u64], data: Slice[u8], name_value: LcSpan) -> u32`
* `pub fn lc_declaration_set(edit rows: Arena[LcProperty], edit slots: Slice[u64], data: Slice[u8], name_value: LcSpan, value: LcProperty) -> bool`

## Browser message and Draw tuples

[shared/messages.lsrk](shared/messages.lsrk)

Collect decoded browser boxes, optional ports and nulls as LcFrame rows. Store each paragraph, edge or flex draw using its tuple length, typed header and span into code bytes or six-word items. The JSON decoder supplies the fields.

| Record | Fields in declaration order |
|---|---|
| `LcDraw` | `arity: u32`, `direction: u32`, `wrap: u32`, `rtl: u32`, `main: i32`, `cross: u32`, `gap: u32`, `line_gap: u32`, `justify: u32`, `align: u32`, `first: u32`, `count: u32` |

* `from "shared.lsrk" import LcFrame, LcSpan`
* `from "frames.lsrk" import lc_frame_new, lc_frame_rect`
* `pub fn lc_message_box(edit rows: Arena[LcFrame], present: bool, box: Slice[i32], port: Slice[i32]) -> bool`
* `pub fn lc_message_draw(edit rows: Arena[LcDraw], header: Slice[i32], payload: LcSpan, limit: u32) -> bool`

## Computed Read table

[shared/readers.lsrk](shared/readers.lsrk)

Replace the 72 stored Read pointers with K dispatch over the box and text projection banks. Supply each bank in ROWS order. Keep duplicate align and wrap observations independent. Fetch the four browser border styles by the companion index before lc_computed_browser.

* `pub fn lc_read_style(index: u32) -> u32`
* `pub fn lc_read_columns(boxes, text: Slice[u32], edit dst: Slice[u32]) -> bool` with `requires boxes.len==57 and text.len==15`

## Engine Features by node key

[shared/features.lsrk](shared/features.lsrk)

Use the layout provider’s opaque 64-bit key with the base table for per-node clamps and button fitting. Pass the block provider’s fitting and alignment results. K retains the alignment flag and math argument for the job.

| Record | Fields in declaration order |
|---|---|
| `LcFeatures` | `aligned: u32`, `math_argument: u32` |

* `from "table.lsrk" import base_map64`
* `pub fn lc_features_new(math_argument: u32) -> LcFeatures`
* `pub fn lc_feature_read(edit state: LcFeatures, edit slots: Slice[u64], key: u64, clamp: u32, button, fits, aligned: bool) -> bool`
* `pub fn lc_feature_flags(edit slots: Slice[u64], key: u64) -> u32`

## Outcome, Replay and Summary counters

[shared/summaries.lsrk](shared/summaries.lsrk)

Use one LcCounts row per family, scenario or stratum. LcOutcome tags follow Rust declaration order. K derives the six report columns, tracks differing documents with unpublished boxes, and checks the admission floor separately per family.

| Record | Fields in declaration order |
|---|---|
| `LcCounts` | `matched: u64`, `differs: u64`, `refused: u64`, `trapped: u64`, `unpublished: u64`, `recoverable: u64`, `differing_unpublished: u64`, `total: u64` |

* `from "shared.lsrk" import LcOutcome`
* `pub fn lc_counts_new() -> LcCounts`
* `pub fn lc_counts_add(edit rows: Arena[LcCounts], index: u32, outcome: LcOutcome, recovered: bool) -> bool`
* `pub fn lc_counts_admit(row: LcCounts, total, minimum: u64) -> bool`

## Digest selector

[shared/digests.lsrk](shared/digests.lsrk)

Select the page and observation or page and font inputs for lc_controls_inline_control_digest. For scored_by select original or masked pieces before frames_digest, then check that both verdicts agree. The mask uses a reserved zero rectangle.

* `from "shared.lsrk" import LcFrame`
* `pub fn lc_control_digest_kind(family: Slice[u8]) -> u32`
* `pub fn lc_digest_project(edit row: LcFrame, mask: bool, words: Slice[i32], zero: u32) -> bool`
* `pub fn lc_digest_consistent(expected, actual: Slice[u8], unpublished: u32, matched: bool) -> bool`

## Distinct document and shape keys

[shared/keys.lsrk](shared/keys.lsrk)

Replace the three BTreeSet projections with separate K slot arrays over one immutable byte tape. Use lc_key_get for full-key lookup and lc_key_see for first occurrence. Pass one count per projection and retain the tape until reset.

* `from "shared.lsrk" import LcSpan`
* `from "table.lsrk" import base_map_bytes`
* `pub fn lc_key_get(edit slots: Slice[u64], data: Slice[u8], key: LcSpan) -> u64`
* `pub fn lc_key_see(edit slots: Slice[u64], data: Slice[u8], key: LcSpan, id: u32) -> u32`
* `pub fn lc_variety_add(edit slots: Slice[u64], data: Slice[u8], key: LcSpan, projection: u32, edit counts: Slice[u32]) -> bool` with `requires counts.len==3`

## Named case index

[shared/case_index.lsrk](shared/case_index.lsrk)

Index LcCase rows against a stable name tape. As in HashMap::collect, later duplicates replace a lookup while the case list retains its order. Use the row ID to join captures, readings and case roots.

* `from "shared.lsrk" import LcCase, LcSpan`
* `from "table.lsrk" import base_map_bytes`
* `from "keys.lsrk" import lc_key_get`
* `pub fn lc_named_index(edit rows: Arena[LcCase], names: Slice[u8], edit slots: Slice[u64]) -> bool`
* `pub fn lc_named_case(edit slots: Slice[u64], names: Slice[u8], name: LcSpan) -> u32`

## Rewrite Rule, span map and owners

[shared/rewrites.lsrk](shared/rewrites.lsrk)

Record original-to-rewrite preorder indices and the new owner of each text run. Rule 1 wraps nonblank text when the element has no pixels. Other rules keep the original owner. Use the box column with lc_eq_first and the span column for text comparisons.

| Record | Fields in declaration order |
|---|---|
| `LcRewrite` | `box: u32`, `span: u32` |

* `from "shared.lsrk" import LcNode`
* `pub fn lc_rewrite_index(edit rows: Arena[LcRewrite], rule: u32, node: LcNode, nonblank: bool) -> bool`
* `pub fn lc_rewrite_owner(edit rows: Arena[LcRewrite], original: u32, text: bool) -> u32`

## Paged document rows

[shared/pages.lsrk](shared/pages.lsrk)

Append nodes and sorted properties into page-local arenas while preserving global row IDs. Link a child on a later page using the parent page and the exclusive published bound. Discard failed drafts.

* `from "shared.lsrk" import LcNode, LcProperty`
* `pub fn lc_page_node(edit rows: Arena[LcNode], edit edges: Arena[u32], node_base, edge_base: u32, value: LcNode, children: u32) -> u32`
* `pub fn lc_page_link(edit rows: Arena[LcNode], edit edges: Arena[u32], node_base, edge_base, parent, slot, child, published: u32) -> bool`
* `pub fn lc_page_properties(edit rows: Arena[LcProperty], edit node: LcNode, base: u32, edit values: Arena[LcProperty]) -> bool`

## Reduced candidate and Witness

[shared/witnesses.lsrk](shared/witnesses.lsrk)

Store a reduced root and both frame lists only for a real first difference. Compute changes in i64. For box, fragment and missing-value changes, retain the difference ID and compare the two presences by value across candidates.

* `from "shared.lsrk" import LcReduced, LcWitness, LcDifference`
* `pub fn lc_reduced_add(edit rows: Arena[LcReduced], value: LcReduced, nodes, lists: u32, edit differences: Arena[LcDifference]) -> bool`
* `pub fn lc_witness(edit differences: Arena[LcDifference], id, display, parent, diff: u32) -> LcWitness` with `requires diff<differences.len`
* `pub fn lc_witness_kept(edit differences: Arena[LcDifference], a, b: LcWitness) -> bool`

## Representative HTML reader

[shared/html.lsrk](shared/html.lsrk)

Use a reader per representative. Feed classified open, text and close spans in byte order and resolve styles through declarations.lsrk. K validates preorder IDs, image dimensions, nesting, parent links and the final HTML round trip. On failure discard the draft.

| Record | Fields in declaration order |
|---|---|
| `LcHtmlReader` | `offset: u32`, `limit: u32`, `depth: u32`, `next: u32`, `text_allowed: u32` |

* `from "shared.lsrk" import LcNode`
* `from "nodes.lsrk" import lc_node_new`
* `pub fn lc_html_reader(bytes: u32) -> LcHtmlReader`
* `pub fn lc_html_open(edit r: LcHtmlReader, edit nodes: Arena[LcNode], edit stack: Slice[u32], edit parents: Slice[u32], id, tag, width, height, end: u32) -> bool`
* `pub fn lc_html_text(edit r: LcHtmlReader, edit nodes: Arena[LcNode], stack: Slice[u32], end, first, n, limit: u32) -> bool`
* `pub fn lc_html_close(edit r: LcHtmlReader, edit nodes: Arena[LcNode], stack: Slice[u32], tag, end: u32) -> bool`
* `pub fn lc_html_finish(r: LcHtmlReader, source, rendered: Slice[u8]) -> bool`
