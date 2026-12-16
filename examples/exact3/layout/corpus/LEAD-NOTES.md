# Layout corpus integration

## Current assignments on December 16

Frames and generator have complete file coverage at rung 2. Inline remains
with the lead because six groups consume it directly. The coordinator can
assign all thirteen other groups in [GROUPS.tsv](GROUPS.tsv). Start from
the existing implementation and its coverage table. Follow the handoff
under your group name below. Keep paths and dependencies fixed. Your
`NOTES.md` section headed `## For the lead` is the request queue.

The coordinator merged the lead repair in aaa6fbe2d5. On a clean clone
of 2eb275736a, `./check.sh build` passed in 38.14 seconds. Both Lean
targets included 193 sources, all 16 groups and 27 shared modules.
The [first failed merge](research.md#first-broken-integration-merge)
was 6b25f51216. Ledger merge 4be39f6400 added the LcCounts diagnostic.
Keep canonical imports out of group manifests. The root collector
includes them in both the fleet build and the combined Rust adapter.

The 00:39 Pacific merge brought captures, computed and ledger updates.
The 01:07 merge of 6af607bf61 left the corpus unchanged. A fresh
integration clone built in 38.93 seconds with identical K, Wasm and
manifest. All three groups retain their assigned paths and partial
rows. Keep the reference fixtures unchanged.

## Captures

Accepted the digest correction. The pinned captures.rs takes the first
16 bytes of SHA-256 and emits 32 lowercase hex digits. Use lc_capture_put
with mode 1 and count 32 for held-out rows. Validate hex characters with
lc_captures_is_digest before publication. Mode 0 still takes frame spans.
No record or field changed. Use lc_message_box for Browser. The Draw
tuple and lc_message_draw belong to the controls that issue draw requests,
including drawn_flex.rs. There is no Draw field on this wire.

Accepted the adapter dependency request. The combined adapter entry in
oracle/aggregate.py adds the canonical shared modules to SOURCES before
calling the adapter driver. Keep them out of your join.txt. This fixes
LSR0102 for lc_capture_relocate, lc_message_box, lc_browser_session and
the file helpers. The combined Rust workspace uses your Browser transport
in release and test builds.

Replace the temporary held-out writer in captures/transfer.lsrk with
the corrected shared operation. Keep the overflow and bounds checks.
The isolated replay now passes 526 cases on each K arm.

At 2eb275736a captures/oracle/pins.py stops the full check before replay
with `mutation inputs changed, inspect affected units: documents.lsrk, flow.lsrk, rows.lsrk, transfer.lsrk, joined`.
Only the four pruned units change with the corrected digest length.
Ledger's wider shape label also changes the unpruned join. The scripts,
vectors and other ten units match. Compare the actual pruned units,
keep old samples historical and report new samples only for eligible
changed K or vectors under WORKAROUNDS.md. Keep the 32-byte guard and
u64 label. Do not refresh hashes to claim the old run on these inputs.

## Computed

The combined adapter imports the same shared modules as your isolated
build. Your private transport continues to test the session controller
in isolation. The combined workspace selects the captures K transport
instead of shadowing it with a second copy of browser.rs.

Accepted the parent-aware style and inverse percentage requests in
[NEEDS.md](NEEDS.md). The layout/api loan must include the actual
parent writing mode, display and text, 57 box and 15 text payloads,
fixed height, inherited number, font size, component bits for the ratio
and all three authored percentage words. Keep the distinct width loans
in repro/reader_loan.lsrk. The reader directory supplies indices only.
Use layout/unit for used line height. Both vendored files match the owner.

The compact walk, single parent loans and declaration pages of up to
256 properties resolve your arena request. Keep that implementation.
No shared record change is needed. Use lc_declaration_set with the
spelling and simpler values supplied by styles. Keep the ignored
collector unchanged. Use the five completions described under Ledger.
The captures provider owns the child I/O.

## Ledger

Accepted the digest and shared dependency requests described under
Captures. Use mode 1 for a checked 32-byte span. The root adapter links
all canonical owners, including summaries.lsrk for LcCounts. For your
standalone connected build include messages.lsrk for lc_message_box,
which captures/transfer.lsrk now imports.

The session uses op 0 for spawn, 1 for write, 2 for read, 3 for close
and 4 for wait. Preserve job and sequence in each LcCompletion. Keep the
first failure and reap a started child. A borrowed session stays with the
caller after reduction. The captures provider needs to report each
completion, including wait. Do not infer success from a combined call.
The callable solver and retained frame owner belong to the engine and
layout/api. Apply seed shifts once at frame publication. See NEEDS.md.

Your imports of captures/paths.lsrk and shared/messages.lsrk resolve
both earlier failures. I verified 538 isolated replay cases per K arm
and built the connected library on native and Wasm. The root adapter
includes all requested shared modules, including messages.

At 2eb275736a ledger/oracle/provenance.py now reports
`stale mutation sample: ledger_batch (inputs)`. All four snapshots
also differ in shared_and_producers. The vendor scan includes two
unrelated computed/vendor/layout/unit files, lib.lsrk and types.lsrk.
The shared hash changes solely with the corrected 32-byte digest
guard. Bind the vendor list to the modules actually consumed. Separate
historical samples from current evidence, including the previous shape
sample at lines 79 and 84. Preserve the platform check and use the
current digest guard. Only sweep changed K or vectors as permitted
by WORKAROUNDS.md. Keep stale hashes out of current results.

## All groups

Import public records from a byte-for-byte scratch sibling of shared.lsrk.
The lead's native and Wasm probes round-trip all 34 records and check
195 fields, including the 28 frozen records and their 159 fields.

For native owners, import the 28 frozen records directly. The
[owner experiment](shared/owner-imports.json) checked all 159 fields
on two independent instances. The six other record publishers include
functions, which owner imports reject on 3214567e. Keep those operations
in an ordinary K caller, or join the needed definitions into the owner
in scratch. A native owner remains a separate build target.
Use `./check.sh build` at the crate root to compile the complete native
and wasm32 libraries with Lean. This command runs no tests or Rust builds.
For the portable joined build put a join.txt in your directory
listing the production K files, including needed vendors, in order relative
to your directory. If the build reports “omits portable K”, add the
listed production files in dependency order. Keep test helpers under
tests or oracle. Exclude standalone owners. The group check must still
build and exercise each owner. Without a manifest the lead discovers
production .lsrk files outside vendor, oracle, tests, fixtures and repro.
Do not redeclare shared types. Post requests under `## For the lead` in
your own NOTES.md. The lead will record decisions here after each merge.

## Inline

Reserved to the lead in commit 88244d3ae. Controls and inline share the
control tree boundary in PLAN.md. The controls producer is still open.

## 04:12 Pacific, December 15

Merged aa1a78cb3. No new corpus group directories or shared requests.
The debug-only paragraph block-rule witness also fails in the reference.
Eight rows absent from the difference fixture appear as gone in
block-seeds/kept-space-prefix-level.tsv. These files must stay unchanged.
The same failures occur through the K producer, digest and row comparison.
The temporary joined translation unit now normalizes two-space indentation
to tabs. Keep copies of vendored sources byte-identical.

## 04:31 Pacific, December 15

Origin is still aa1a78cb3. No additional groups or notes have landed.
Frame and inline code now link in one 29-source portable library.
`lc_inline_tree` publishes one shared LcCase and its five column lengths.
See inline/README.md for IDs and bounds. The record layouts are unchanged.
The current lane environment still supplies compiler 2f0700f0. Vendored
base 006 and layout/api inputs match this merge.

The clean combined run completed at 04:36. Both targets and the inline
suite passed. The root returned 3 for the matched upstream failures.
No group needs a change to the shared declarations.

## 04:50 Pacific, December 15

The new steering assigns groups without their own lane to this lead. Styles
was first after frames. A group is reserved via the state column alone.
The original groups and their ownership lists stay frozen. The joined
coverage gate rejects a duplicate or an out-of-group claim even if its
rung is weaker. Styles uses the same property kind numbers as inline.

## 05:09 Pacific, December 15

The generator now emits the original ordered tree for every development
and held-out seed. Its arena is private. lc_generate_generate writes a
preorder transfer buffer documented in generator/README.md. The three
variety projections still borrow the ledger keys. No changes to shared
records. No additional group lane appeared at the 05:07 merge.

## 06:29 Pacific, December 15

The lane now has compiler 9d7587d8. The two earlier archive runs for
captures and computed straddled the rollout. I stopped those runs after
confirming the changed compiler. Their intermediate outputs are excluded
from evidence. The full run for ledger and its predecessors started on
Update 4. The aggregate driver now checks the two pins for every component
and the root compiler hash. The requested root check remains red because
of the original paragraph tests.

## December 15, block controls

The 06:32 merge brought the compiler crates into agreement with the
9d7587d8 pin. Controls and blocks have no separate lane. The root
adapter installs the blocks overlay after the control renderer. The
frozen declarations are unchanged. The scratch Rust adapter can read
the K generator tree format for the two block constructors.

## December 15, column controls

No new group directories arrived at 06:43. The K assembly uses the same
generator publication tape for block and column trees. The column cases
check the bounds of each selector, each tree kind and the published
length. A repository check at 06:43 passed caps, all 22 caps tests and
issue validation but exceeded its overall 60-second limit while checking
LLP references. Run it again after the merged gate load falls.

## December 15, earlier lead-only assignments

The 07:39 merge was current with 49a000de2. No group lane or schema
request appeared. The lead took all remaining groups. The frozen shared
types and published path lists are unchanged. All 102 files now appear in
their owning tables. The position run linked 115 portable sources and
all 28 shared records. Every earlier completed run on this compiler has
the same paired paragraph failure. The host workspace keeps the original
fixtures. The extra solver-removal runs are described in flex/research.md.

The 07:52 repository rerun passed in 15.65 seconds. The caps suite
passed 22 tests, issue formatting passed and ref-check verified 1,889
references in 39,700 files with no errors or unchecked references.

## Shared operations on Update 6

Use the [stable declarations and preconditions](EXPORTS.md) and copy the named modules as siblings. The [inventory](SEAMS.tsv) lists all files still waiting per interface. A file can have multiple dependencies. The line totals overlap. Published means an importing K test called the operations on both targets. Adopted means a production caller replaced the corresponding Rust work. Only [coverage tables](REPORT.md) record completed files. See [NEEDS.md](NEEDS.md) for external owners.

Use the internal command tags in files.lsrk only with lc_file_complete. These are controller states. Dispatch the host I/O separately from the browser session. The reader in html.lsrk consumes classified events. Tokenization and entity decoding remain in the ledger adapter.

The initial property handoff covered 40 rows and 15,338 lines. The native flex matrix compares the 52 gutter cases with original controls(), including both zero offers per direction. The adapter converts only the returned bytes and tree words.

### blocks

The viewport_direction producer uses lc_case_append from shared/cases.lsrk. It returns one ordered batch of 24 names and trees to blocks/oracle/viewport.rs. The native matrix also checks the family and rejects skipping the entire batch.

* Import `shared/properties.lsrk` for Property including Template payloads. Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication. Use `lc_prop_value`, `lc_prop_span`, `lc_prop_find`, `lc_prop_set`, `lc_prop_emit` in `aligned_collapse.rs`, `block_justify.rs`, `button_box.rs`, `calculated_width.rs`, `clamp.rs`, `clearance_nested.rs`, `floats.rs`, `rtl_overflow.rs`, `rtl_placement.rs`, `style_support.rs`.
* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `aligned_collapse.rs`, `block_justify.rs`, `button_box.rs`, `clamp.rs`, `clearance_nested.rs`, `floats.rs`, `rtl_overflow.rs`, `rtl_placement.rs`, `style_support.rs`, `writing_mode.rs`.
* Import `shared/cases.lsrk` for Vec<(String, Node)>. Append names and root IDs in order, find the first matching name and rebind its root. Discard a failed draft. Use `lc_case_append`, `lc_case_find`, `lc_case_root` in `aligned_collapse.rs`, `block_justify.rs`, `button_box.rs`, `clamp.rs`, `clearance_nested.rs`, `floats.rs`, `rtl_overflow.rs`, `rtl_placement.rs`, `style_support.rs`, `writing_mode.rs`.
* Import `shared/readings.lsrk` for Reading, Emitted and Seeds. Collect Reading variants, retain refusal bytes separately from traps and apply seed shifts before publishing a frame. Use `lc_reading_add`, `lc_reading_first`, `lc_seed_default`, `lc_seed_origin` in `calculated_width.rs`, `clamp.rs`.
* Import `shared/captures.lsrk` for Capture and Expected batches. Append ordered seed records, locate a capture by its full 64-bit seed and replace its frame or digest span without changing its key. Mode 1 spans exactly 32 bytes of lowercase hexadecimal text. The producer validates the characters. Use `lc_capture_put`, `lc_capture_find`, `lc_capture_relocate` in `clamp.rs`.
* Import `shared/visitors.lsrk` for Node predicates and edit visitors. Replace node predicates with named operations and select reduction edits by the stored operation tag. Traverse only the caller-selected generating boxes. Use `lc_node_first_empty`, `lc_node_first_text`, `lc_node_clear` in `writing_mode.rs`.
* Import `shared/hooks.lsrk` for Frame seed and comparison hooks. Apply stored frame hooks before comparing. Tags 0–3 select unchanged, one-unit clamp error, pixel floor and one-column width. Count newly missing boxes against the baseline separately. Use `lc_seed_frame`, `lc_seed_lost` in `clamp.rs`.
* Import `shared/jobs.lsrk` for Job step and shaping delivery. Drive engine/engine.lsrk lc_engine_solve with each job poll. Keep the outstanding ticket span in K, then deliver shaping replies in order. Codes 0, 1 and 2 mean success, shape error and delivery refusal. Use `lc_job_start`, `lc_job_poll`, `lc_job_reply` in `calculated_width.rs`.

### captures

* Import `shared/frames.lsrk` for Frame and interval lists. Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists. Use `lc_frame_new`, `lc_frame_rect`, `lc_frame_lists` in `browser.rs`, `captures.rs`.
* Import `shared/captures.lsrk` for Capture and Expected batches. Append ordered seed records, locate a capture by its full 64-bit seed and replace its frame or digest span without changing its key. Mode 1 spans exactly 32 bytes of lowercase hexadecimal text. The producer validates the characters. Use `lc_capture_put`, `lc_capture_find`, `lc_capture_relocate` in `captures.rs`, `captures_tests.rs`.
* Import `shared/session.lsrk` for Browser and Client request session. Drive the request, reply and close sequence for Browser and Client. Reject stale completions and always reap a started child. Use `lc_browser_session`, `lc_browser_send`, `lc_browser_stop`, `lc_browser_ack` in `browser.rs`, `captures.rs`, `captures_tests.rs`.
* Import `shared/files.lsrk` for Command and file operations. Expand capture and cluster actions over each selected corpus and stop on a failed reply. For atomic_write, the host executes K requests 10–12 for write, rename and cleanup. Operation 13 retains the first error or zero on success. Use `lc_each_command`, `lc_atomic_write`, `lc_file_complete` in `captures.rs`.
* Import `shared/declarations.lsrk` for Property lookup by declaration. Index name:value spans in the immutable declaration tape. Collect generated and simpler values into a dedicated property arena. A repeated spelling replaces its payload without changing its row ID. Use `lc_declaration_find`, `lc_declaration_set` in `browser.rs`.
* Import `shared/messages.lsrk` for Browser message and Draw tuples. Collect decoded browser boxes, optional ports and nulls as LcFrame rows. Store each paragraph, edge or flex draw using its tuple length, typed header and span into code bytes or six-word items. The JSON decoder supplies the fields. Use `LcDraw`, `lc_message_box`, `lc_message_draw` in `browser.rs`.

### columns

* Import `shared/properties.lsrk` for Property including Template payloads. Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication. Use `lc_prop_value`, `lc_prop_span`, `lc_prop_find`, `lc_prop_set`, `lc_prop_emit` in `column_context.rs`, `column_intrinsic.rs`, `column_nested.rs`, `column_overflow.rs`, `column_row_height.rs`, `fragment_baseline.rs`.
* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `column_context.rs`, `column_intrinsic.rs`, `column_nested.rs`, `column_overflow.rs`, `column_row_height.rs`, `fragment_baseline.rs`.
* Import `shared/cases.lsrk` for Vec<(String, Node)>. Append names and root IDs in order, find the first matching name and rebind its root. Discard a failed draft. Use `lc_case_append`, `lc_case_find`, `lc_case_root` in `column_context.rs`, `column_intrinsic.rs`, `column_nested.rs`, `column_overflow.rs`, `column_row_height.rs`, `column_short.rs`, `columns.rs`, `fragment_baseline.rs`.
* Import `shared/frames.lsrk` for Frame and interval lists. Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists. Use `lc_frame_new`, `lc_frame_rect`, `lc_frame_lists` in `column_intrinsic.rs`, `column_nested.rs`, `column_short.rs`.
* Import `shared/visitors.lsrk` for Node predicates and edit visitors. Replace node predicates with named operations and select reduction edits by the stored operation tag. Traverse only the caller-selected generating boxes. Use `lc_node_first_empty`, `lc_node_first_text`, `lc_node_clear` in `column_nested.rs`, `column_short.rs`.
* Import `shared/hooks.lsrk` for Frame seed and comparison hooks. Apply stored frame hooks before comparing. Tags 0–3 select unchanged, one-unit clamp error, pixel floor and one-column width. Count newly missing boxes against the baseline separately. Use `lc_seed_frame`, `lc_seed_lost` in `column_intrinsic.rs`, `column_nested.rs`, `column_short.rs`.

### computed

* Import `shared/properties.lsrk` for Property including Template payloads. Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication. Use `lc_prop_value`, `lc_prop_span`, `lc_prop_find`, `lc_prop_set`, `lc_prop_emit` in `computed.rs`, `observe.rs`.
* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `observe.rs`.
* Import `shared/session.lsrk` for Browser and Client request session. Drive the request, reply and close sequence for Browser and Client. Reject stale completions and always reap a started child. Use `lc_browser_session`, `lc_browser_send`, `lc_browser_stop`, `lc_browser_ack` in `observe.rs`.
* Import `shared/declarations.lsrk` for Property lookup by declaration. Index name:value spans in the immutable declaration tape. Collect generated and simpler values into a dedicated property arena. A repeated spelling replaces its payload without changing its row ID. Use `lc_declaration_find`, `lc_declaration_set` in `observe.rs`.
* Import `shared/readers.lsrk` for Computed Read table. Replace the 72 stored Read pointers with K dispatch over the box and text projection banks. Supply each bank in ROWS order. Keep duplicate align and wrap observations independent. Fetch the four browser border styles by the companion index before lc_computed_browser. Use `lc_read_style`, `lc_read_columns` in `computed.rs`, `observe.rs`.
* Import `shared/pages.lsrk` for Paged document rows. Append nodes and sorted properties into page-local arenas while preserving global row IDs. Link a child on a later page using the parent page and the exclusive published bound. Discard failed drafts. Use `lc_page_node`, `lc_page_link`, `lc_page_properties` in `observe.rs`.

### controls

* Import `shared/properties.lsrk` for Property including Template payloads. Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication. Use `lc_prop_value`, `lc_prop_span`, `lc_prop_find`, `lc_prop_set`, `lc_prop_emit` in `families.rs`, `flex_keywords.rs`, `mod.rs`.
* Import `shared/frames.lsrk` for Frame and interval lists. Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists. Use `lc_frame_new`, `lc_frame_rect`, `lc_frame_lists` in `client.rs`, `read.rs`, `tests.rs`.
* Import `shared/readings.lsrk` for Reading, Emitted and Seeds. Collect Reading variants, retain refusal bytes separately from traps and apply seed shifts before publishing a frame. Use `lc_reading_add`, `lc_reading_first`, `lc_seed_default`, `lc_seed_origin` in `read.rs`.
* Import `shared/captures.lsrk` for Capture and Expected batches. Append ordered seed records, locate a capture by its full 64-bit seed and replace its frame or digest span without changing its key. Mode 1 spans exactly 32 bytes of lowercase hexadecimal text. The producer validates the characters. Use `lc_capture_put`, `lc_capture_find`, `lc_capture_relocate` in `tests.rs`.
* Import `shared/session.lsrk` for Browser and Client request session. Drive the request, reply and close sequence for Browser and Client. Reject stale completions and always reap a started child. Use `lc_browser_session`, `lc_browser_send`, `lc_browser_stop`, `lc_browser_ack` in `client.rs`, `tests.rs`.
* Import `shared/controls.lsrk` for Control with C, Part and Extra. Collect Control roots and C boxes with ordered text and child parts. Publish only checked family, name and job-root references. Use `lc_control_box`, `lc_box_part`, `lc_box_extra`, `lc_control_push`, `lc_control_find` in `effect_controls.rs`, `families.rs`, `flex_keywords.rs`, `mod.rs`, `read.rs`, `tests.rs`.
* Import `shared/builders.lsrk` for Case builder function tables. Replace stored FAMILIES callbacks with ordered builder requests. Dispatch 0–3 to lc_equivalence_tree, 4–5 to line or inset, 6–7 to forms or break_word and 8 to mirror_seed. The second word selects the outer axis and the third selects the local row. Use `lc_solver_builder` in `families.rs`.
* Import `shared/jobs.lsrk` for Job step and shaping delivery. Drive engine/engine.lsrk lc_engine_solve with each job poll. Keep the outstanding ticket span in K, then deliver shaping replies in order. Codes 0, 1 and 2 mean success, shape error and delivery refusal. Use `lc_job_start`, `lc_job_poll`, `lc_job_reply` in `read.rs`.
* Import `shared/messages.lsrk` for Browser message and Draw tuples. Collect decoded browser boxes, optional ports and nulls as LcFrame rows. Store each paragraph, edge or flex draw using its tuple length, typed header and span into code bytes or six-word items. The JSON decoder supplies the fields. Use `LcDraw`, `lc_message_box`, `lc_message_draw` in `client.rs`.
* Import `shared/summaries.lsrk` for Outcome, Replay and Summary counters. Use one LcCounts row per family, scenario or stratum. LcOutcome tags follow Rust declaration order. K derives the six report columns, tracks differing documents with unpublished boxes, and checks the admission floor separately per family. Use `LcCounts`, `lc_counts_new`, `lc_counts_add`, `lc_counts_admit` in `tests.rs`.
* Import `shared/case_index.lsrk` for Named case index. Index LcCase rows against a stable name tape. As in HashMap::collect, later duplicates replace a lookup while the case list retains its order. Use the row ID to join captures, readings and case roots. Use `lc_named_index`, `lc_named_case` in `tests.rs`.

### engine

* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `engine.rs`.
* Import `shared/frames.lsrk` for Frame and interval lists. Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists. Use `lc_frame_new`, `lc_frame_rect`, `lc_frame_lists` in `engine.rs`.
* Import `shared/readings.lsrk` for Reading, Emitted and Seeds. Collect Reading variants, retain refusal bytes separately from traps and apply seed shifts before publishing a frame. Use `lc_reading_add`, `lc_reading_first`, `lc_seed_default`, `lc_seed_origin` in `engine.rs`.
* Import `shared/jobs.lsrk` for Job step and shaping delivery. Drive engine/engine.lsrk lc_engine_solve with each job poll. Keep the outstanding ticket span in K, then deliver shaping replies in order. Codes 0, 1 and 2 mean success, shape error and delivery refusal. Use `lc_job_start`, `lc_job_poll`, `lc_job_reply` in `engine.rs`.
* Import `shared/paragraphs.lsrk` for Paragraph source owners. Collect text segments and source controls in append order. Source ranges are relative to the paragraph, atomic inlines reserve one unowned byte and a block boundary starts a new paragraph. Resolve a source offset to its authored node. Use `lc_paragraph_new`, `lc_paragraph_append`, `lc_paragraph_control`, `lc_paragraph_owner` in `engine.rs`, `lines.rs`.
* Import `shared/features.lsrk` for Engine Features by node key. Use the layout provider’s opaque 64-bit key with the base table for per-node clamps and button fitting. Pass the block provider’s fitting and alignment results. K retains the alignment flag and math argument for the job. Use `LcFeatures`, `lc_features_new`, `lc_feature_read`, `lc_feature_flags` in `engine.rs`.

### equivalence

* Import `shared/properties.lsrk` for Property including Template payloads. Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication. Use `lc_prop_value`, `lc_prop_span`, `lc_prop_find`, `lc_prop_set`, `lc_prop_emit` in `equivalent.rs`, `every_solver.rs`.
* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `equivalent.rs`, `every_solver.rs`.
* Import `shared/cases.lsrk` for Vec<(String, Node)>. Append names and root IDs in order, find the first matching name and rebind its root. Discard a failed draft. Use `lc_case_append`, `lc_case_find`, `lc_case_root` in `every_solver.rs`.
* Import `shared/frames.lsrk` for Frame and interval lists. Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists. Use `lc_frame_new`, `lc_frame_rect`, `lc_frame_lists` in `equivalent.rs`.
* Import `shared/readings.lsrk` for Reading, Emitted and Seeds. Collect Reading variants, retain refusal bytes separately from traps and apply seed shifts before publishing a frame. Use `lc_reading_add`, `lc_reading_first`, `lc_seed_default`, `lc_seed_origin` in `equivalent.rs`.
* Import `shared/session.lsrk` for Browser and Client request session. Drive the request, reply and close sequence for Browser and Client. Reject stale completions and always reap a started child. Use `lc_browser_session`, `lc_browser_send`, `lc_browser_stop`, `lc_browser_ack` in `equivalent_tests.rs`.
* Import `shared/visitors.lsrk` for Node predicates and edit visitors. Replace node predicates with named operations and select reduction edits by the stored operation tag. Traverse only the caller-selected generating boxes. Use `lc_node_first_empty`, `lc_node_first_text`, `lc_node_clear` in `equivalent.rs`.
* Import `shared/builders.lsrk` for Case builder function tables. Replace stored FAMILIES callbacks with ordered builder requests. Dispatch 0–3 to lc_equivalence_tree, 4–5 to line or inset, 6–7 to forms or break_word and 8 to mirror_seed. The second word selects the outer axis and the third selects the local row. Use `lc_solver_builder` in `equivalent_tests.rs`, `every_solver.rs`.
* Import `shared/rewrites.lsrk` for Rewrite Rule, span map and owners. Record original-to-rewrite preorder indices and the new owner of each text run. Rule 1 wraps nonblank text when the element has no pixels. Other rules keep the original owner. Use the box column with lc_eq_first and the span column for text comparisons. Use `LcRewrite`, `lc_rewrite_index`, `lc_rewrite_owner` in `equivalent.rs`, `equivalent_tests.rs`.

### flex

The scroll_flex producer uses shared/properties.lsrk to build and publish sorted rows. See lc_flex_gutter in flex/scroll_flex.lsrk and flex/oracle/gutter.rs.

* Import `shared/properties.lsrk` for Property including Template payloads. Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication. Use `lc_prop_value`, `lc_prop_span`, `lc_prop_find`, `lc_prop_set`, `lc_prop_emit` in `flex_baseline.rs`, `flex_column_ratio.rs`, `flex_contribution.rs`, `flex_items.rs`, `flex_static_root.rs`, `scroll_alignment.rs`.
* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `drawn.rs`, `flex_column_ratio.rs`, `flex_contribution.rs`, `flex_items.rs`.
* Import `shared/cases.lsrk` for Vec<(String, Node)>. Append names and root IDs in order, find the first matching name and rebind its root. Discard a failed draft. Use `lc_case_append`, `lc_case_find`, `lc_case_root` in `flex_column_ratio.rs`, `flex_contribution.rs`, `flex_items.rs`, `overflow_projection.rs`, `scroll_measure.rs`.
* Import `shared/frames.lsrk` for Frame and interval lists. Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists. Use `lc_frame_new`, `lc_frame_rect`, `lc_frame_lists` in `drawn.rs`, `drawn_flex.rs`.
* Import `shared/readings.lsrk` for Reading, Emitted and Seeds. Collect Reading variants, retain refusal bytes separately from traps and apply seed shifts before publishing a frame. Use `lc_reading_add`, `lc_reading_first`, `lc_seed_default`, `lc_seed_origin` in `drawn.rs`, `drawn_flex.rs`.
* Import `shared/controls.lsrk` for Control with C, Part and Extra. Collect Control roots and C boxes with ordered text and child parts. Publish only checked family, name and job-root references. Use `lc_control_box`, `lc_box_part`, `lc_box_extra`, `lc_control_push`, `lc_control_find` in `drawn_flex.rs`, `flex_baseline.rs`, `flex_static_root.rs`, `scroll_alignment.rs`, `translate_overflow.rs`.
* Import `shared/messages.lsrk` for Browser message and Draw tuples. Collect decoded browser boxes, optional ports and nulls as LcFrame rows. Store each paragraph, edge or flex draw using its tuple length, typed header and span into code bytes or six-word items. The JSON decoder supplies the fields. Use `LcDraw`, `lc_message_box`, `lc_message_draw` in `drawn.rs`, `drawn_flex.rs`.

### generator

The generator calls the key table in shared/keys.lsrk from generator/population.lsrk. lc_generate_population selects a range and publishes the three distinct counts together. The native and Wasm checks compare both sets for every corpus.

### grid

* Import `shared/properties.lsrk` for Property including Template payloads. Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication. Use `lc_prop_value`, `lc_prop_span`, `lc_prop_find`, `lc_prop_set`, `lc_prop_emit` in `grid_fractions.rs`, `grid_positioned_padded.rs`, `grid_ratio_heights.rs`, `grid_static_rtl.rs`, `grid_track_minimum.rs`.
* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `grid_fractions.rs`, `grid_positioned_padded.rs`, `grid_ratio_heights.rs`, `grid_static_rtl.rs`, `grid_track_minimum.rs`.
* Import `shared/cases.lsrk` for Vec<(String, Node)>. Append names and root IDs in order, find the first matching name and rebind its root. Discard a failed draft. Use `lc_case_append`, `lc_case_find`, `lc_case_root` in `grid_block_constraint.rs`, `grid_fractions.rs`, `grid_positioned_padded.rs`, `grid_ratio_heights.rs`, `grid_span_limits.rs`, `grid_static_rtl.rs`, `grid_stretch.rs`, `grid_track_minimum.rs`.
* Import `shared/frames.lsrk` for Frame and interval lists. Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists. Use `lc_frame_new`, `lc_frame_rect`, `lc_frame_lists` in `grid_ratio_heights.rs`.
* Import `shared/hooks.lsrk` for Frame seed and comparison hooks. Apply stored frame hooks before comparing. Tags 0–3 select unchanged, one-unit clamp error, pixel floor and one-column width. Count newly missing boxes against the baseline separately. Use `lc_seed_frame`, `lc_seed_lost` in `grid_ratio_heights.rs`.

### inline

The live digest adapter lends both input pairs to lc_inline_digest_inputs in inline/selector.lsrk. The K caller uses lc_control_digest_kind from shared/digests.lsrk. The digest tests poison the unused pair and check refusal before publication.

* Import `shared/frames.lsrk` for Frame and interval lists. Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists. Use `lc_frame_new`, `lc_frame_rect`, `lc_frame_lists` in `inline.rs`, `paragraph_edges.rs`, `seeds.rs`.
* Import `shared/readings.lsrk` for Reading, Emitted and Seeds. Collect Reading variants, retain refusal bytes separately from traps and apply seed shifts before publishing a frame. Use `lc_reading_add`, `lc_reading_first`, `lc_seed_default`, `lc_seed_origin` in `inline.rs`, `paragraph_edges.rs`, `seeds.rs`.
* Import `shared/captures.lsrk` for Capture and Expected batches. Append ordered seed records, locate a capture by its full 64-bit seed and replace its frame or digest span without changing its key. Mode 1 spans exactly 32 bytes of lowercase hexadecimal text. The producer validates the characters. Use `lc_capture_put`, `lc_capture_find`, `lc_capture_relocate` in `inline.rs`, `paragraph_edges.rs`.
* Import `shared/session.lsrk` for Browser and Client request session. Drive the request, reply and close sequence for Browser and Client. Reject stale completions and always reap a started child. Use `lc_browser_session`, `lc_browser_send`, `lc_browser_stop`, `lc_browser_ack` in `inline.rs`, `paragraph_edges.rs`.
* Import `shared/hooks.lsrk` for Frame seed and comparison hooks. Apply stored frame hooks before comparing. Tags 0–3 select unchanged, one-unit clamp error, pixel floor and one-column width. Count newly missing boxes against the baseline separately. Use `lc_seed_frame`, `lc_seed_lost` in `inline.rs`, `seeds.rs`.
* Import `shared/jobs.lsrk` for Job step and shaping delivery. Drive engine/engine.lsrk lc_engine_solve with each job poll. Keep the outstanding ticket span in K, then deliver shaping replies in order. Codes 0, 1 and 2 mean success, shape error and delivery refusal. Use `lc_job_start`, `lc_job_poll`, `lc_job_reply` in `paragraph_runs.rs`, `text_properties.rs`.
* Import `shared/messages.lsrk` for Browser message and Draw tuples. Collect decoded browser boxes, optional ports and nulls as LcFrame rows. Store each paragraph, edge or flex draw using its tuple length, typed header and span into code bytes or six-word items. The JSON decoder supplies the fields. Use `LcDraw`, `lc_message_box`, `lc_message_draw` in `paragraph_edges.rs`.

### ledger

* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `reduce.rs`, `representatives.rs`.
* Import `shared/readings.lsrk` for Reading, Emitted and Seeds. Collect Reading variants, retain refusal bytes separately from traps and apply seed shifts before publishing a frame. Use `lc_reading_add`, `lc_reading_first`, `lc_seed_default`, `lc_seed_origin` in `ledger.rs`, `reduce.rs`.
* Import `shared/captures.lsrk` for Capture and Expected batches. Append ordered seed records, locate a capture by its full 64-bit seed and replace its frame or digest span without changing its key. Mode 1 spans exactly 32 bytes of lowercase hexadecimal text. The producer validates the characters. Use `lc_capture_put`, `lc_capture_find`, `lc_capture_relocate` in `ledger.rs`, `reduce.rs`.
* Import `shared/session.lsrk` for Browser and Client request session. Drive the request, reply and close sequence for Browser and Client. Reject stale completions and always reap a started child. Use `lc_browser_session`, `lc_browser_send`, `lc_browser_stop`, `lc_browser_ack` in `reduce.rs`, `reduce_tests.rs`.
* Import `shared/visitors.lsrk` for Node predicates and edit visitors. Replace node predicates with named operations and select reduction edits by the stored operation tag. Traverse only the caller-selected generating boxes. Use `lc_node_first_empty`, `lc_node_first_text`, `lc_node_clear` in `ledger.rs`, `reduce.rs`.
* Import `shared/files.lsrk` for Command and file operations. Expand capture and cluster actions over each selected corpus and stop on a failed reply. For atomic_write, the host executes K requests 10–12 for write, rename and cleanup. Operation 13 retains the first error or zero on success. Use `lc_each_command`, `lc_atomic_write`, `lc_file_complete` in `ledger.rs`, `reduce.rs`, `representatives.rs`.
* Import `shared/clusters.lsrk` for Cluster bindings and scores. Bind the cluster shape to an arena row with the vendored byte map. Accumulate counts and retain the first minimum under the Rust nodes, properties, text bytes, HTML bytes ordering. The candidate is an index into the reduction arena. Use `LcCluster`, `lc_cluster_new`, `lc_cluster_less`, `lc_cluster_bind` in `ledger.rs`, `reduce.rs`, `representatives.rs`.
* Import `shared/declarations.lsrk` for Property lookup by declaration. Index name:value spans in the immutable declaration tape. Collect generated and simpler values into a dedicated property arena. A repeated spelling replaces its payload without changing its row ID. Use `lc_declaration_find`, `lc_declaration_set` in `representatives.rs`.
* Import `shared/summaries.lsrk` for Outcome, Replay and Summary counters. Use one LcCounts row per family, scenario or stratum. LcOutcome tags follow Rust declaration order. K derives the six report columns, tracks differing documents with unpublished boxes, and checks the admission floor separately per family. Use `LcCounts`, `lc_counts_new`, `lc_counts_add`, `lc_counts_admit` in `ledger.rs`.
* Import `shared/digests.lsrk` for Digest selector. Select the page and observation or page and font inputs for lc_controls_inline_control_digest. For scored_by select original or masked pieces before frames_digest, then check that both verdicts agree. The mask uses a reserved zero rectangle. Use `lc_control_digest_kind`, `lc_digest_project`, `lc_digest_consistent` in `ledger.rs`.
* Import `shared/keys.lsrk` for Distinct document and shape keys. Replace the three BTreeSet projections with separate K slot arrays over one immutable byte tape. Use lc_key_get for full-key lookup and lc_key_see for first occurrence. Pass one count per projection and retain the tape until reset. Use `lc_key_get`, `lc_key_see`, `lc_variety_add` in `ledger.rs`.
* Import `shared/witnesses.lsrk` for Reduced candidate and Witness. Store a reduced root and both frame lists only for a real first difference. Compute changes in i64. For box, fragment and missing-value changes, retain the difference ID and compare the two presences by value across candidates. Use `lc_reduced_add`, `lc_witness`, `lc_witness_kept` in `reduce.rs`, `reduce_tests.rs`.
* Import `shared/html.lsrk` for Representative HTML reader. Use a reader per representative. Feed classified open, text and close spans in byte order and resolve styles through declarations.lsrk. K validates preorder IDs, image dimensions, nesting, parent links and the final HTML round trip. On failure discard the draft. Use `LcHtmlReader`, `lc_html_reader`, `lc_html_open`, `lc_html_text`, `lc_html_close`, `lc_html_finish` in `representatives.rs`.

### position

* Import `shared/properties.lsrk` for Property including Template payloads. Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication. Use `lc_prop_value`, `lc_prop_span`, `lc_prop_find`, `lc_prop_set`, `lc_prop_emit` in `place_space.rs`, `static_alignment.rs`.
* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `place_space.rs`, `static_alignment.rs`.
* Import `shared/cases.lsrk` for Vec<(String, Node)>. Append names and root IDs in order, find the first matching name and rebind its root. Discard a failed draft. Use `lc_case_append`, `lc_case_find`, `lc_case_root` in `place_space.rs`, `static_alignment.rs`, `static_position.rs`.
* Import `shared/frames.lsrk` for Frame and interval lists. Store optional frame rows and edit ordered text, piece or fragment spans. Channel flags 4, 8 and 16 preserve present empty lists. Use `lc_frame_new`, `lc_frame_rect`, `lc_frame_lists` in `place_space.rs`.
* Import `shared/captures.lsrk` for Capture and Expected batches. Append ordered seed records, locate a capture by its full 64-bit seed and replace its frame or digest span without changing its key. Mode 1 spans exactly 32 bytes of lowercase hexadecimal text. The producer validates the characters. Use `lc_capture_put`, `lc_capture_find`, `lc_capture_relocate` in `place_space.rs`.
* Import `shared/builders.lsrk` for Case builder function tables. Replace stored FAMILIES callbacks with ordered builder requests. Dispatch 0–3 to lc_equivalence_tree, 4–5 to line or inset, 6–7 to forms or break_word and 8 to mirror_seed. The second word selects the outer axis and the third selects the local row. Use `lc_solver_builder` in `place_space.rs`, `static_position.rs`.
* Import `shared/case_index.lsrk` for Named case index. Index LcCase rows against a stable name tape. As in HashMap::collect, later duplicates replace a lookup while the case list retains its order. Use the row ID to join captures, readings and case roots. Use `lc_named_index`, `lc_named_case` in `place_space.rs`.

### replaced

* Import `shared/cases.lsrk` for Vec<(String, Node)>. Append names and root IDs in order, find the first matching name and rebind its root. Discard a failed draft. Use `lc_case_append`, `lc_case_find`, `lc_case_root` in `cyclic_leaf.rs`, `cyclic_minimum.rs`, `cyclic_preferred.rs`, `positioned_ratio.rs`, `replaced.rs`, `svg_default.rs`.
* Import `shared/controls.lsrk` for Control with C, Part and Extra. Collect Control roots and C boxes with ordered text and child parts. Publish only checked family, name and job-root references. Use `lc_control_box`, `lc_box_part`, `lc_box_extra`, `lc_control_push`, `lc_control_find` in `ratio_controls.rs`, `ratio_minimum.rs`.

### styles

* Import `shared/properties.lsrk` for Property including Template payloads. Replace Node::set and kind lookup with sorted insert, replacement and checked payload publication. Use `lc_prop_value`, `lc_prop_span`, `lc_prop_find`, `lc_prop_set`, `lc_prop_emit` in `document.rs`, `property.rs`.
* Import `shared/nodes.lsrk` for document::Node children and text. Reserve child slots, link preorder IDs and edit text spans. Discard the draft on failed allocation. Use `lc_node_new`, `lc_node_text`, `lc_node_append`, `lc_node_find`, `lc_node_link` in `document.rs`.
