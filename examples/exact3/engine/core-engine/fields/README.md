# Core engine fields

Interface plan for the four paths in [coverage.csv](coverage.csv).
The table names the intended join points, including crate-private items.
Coverage and evidence determine which calls are available. Run
`./check.sh` with the tools and trees in PORTING.md, or add `bench`
for paired samples. The projection loans input from one committed reader
epoch. The owner supplies bounded storage, commits successful results and
discards unpublished writes on trap. Lengths are u32 and byte totals u64.

| Rust | K | State and lifetime |
|---|---|---|
| CoreEngine::journal_lines, retained_strings, carried | ce_journal_lines, ce_retained_strings, ce_carried | Session owns journal, property pool and slot generations. K resolves the numbered node before fallback and fills ordered output. |
| CoreEngine::place, windowed_children | ce_place, ce_windowed_children | K filters committed sites, parent numbers and first keys. The caller keeps the output and its text pool together. |
| button_policy, separator_role | ce_button_policy, ce_separator_role | K selects from borrowed tags, styles and product facts. |
| VideoRow { flags, src }, video_props, video_flags | ce_video_props, ce_fields_video_flags | K selects source and computes playback bits. Source bytes live in the property pool. |
| native_view_payload, parse_keyboard_event | ce_native_view_payload, ce_parse_keyboard_event | K writes payload bytes and keyboard record fields, caller owns delivery. |
| material_row, box_shadow_row | ce_material_row, ce_fields_shadow_list, ce_box_shadow_row | K resolves glass spacing, style and visible layers into candidate rows. |
| range_bounds_from_props, sanitize_range_value, form_control_row | ce_range_bounds_from_props, ce_sanitize_range_value, ce_form_control_row | K owns parsing, snapping and authored state update. |
| shortcut_prop, uses_reorder, Sites::publish_refresh | ce_shortcut_prop, ce_uses_reorder, ce_publish_refresh | Plan owns usage and handler facts. K decides presence and flags. |
| transform_row, scroll_edge_row, press_feedback_row, keyframe_anim_row | ce_transform_row, ce_scroll_edge_row, ce_press_feedback_row, ce_fields_motion_document, ce_keyframe_anim_row | K projects paint and policy into candidate side rows and wire buffers. |
| remove_table_key, merge_sides, diff_node_sides, remove_rows | ce_remove_table_key, ce_merge_sides, ce_diff_node_sides, ce_remove_rows, ce_fields_side_visit, ce_fields_record_equal | K computes edits over borrowed rows. Rust stores the scene's typed maps and applies those edits in the test overlay. |
| uses_pointer, keyboard_hints, pointer_target | ce_uses_pointer, ce_keyboard_hints, ce_pointer_target | K scans usage, event and binding rows, candidate owns retained text. |
| markdown_text, markdown, target_prop, control_type_of | ce_markdown_text, ce_markdown, ce_target_prop, ce_control_type_of | K selects retained words and concatenates Markdown pieces. |
| dialog_command_of, run_dialog_command_button | ce_dialog_command_of, ce_fields_dialog_target, ce_run_dialog_command_button | K checks command and target. Session owns modal state. |
| image_edges, image_is_lazy, progress_valued_state | ce_image_edges, ce_image_is_lazy, ce_progress_valued_state | K resolves image direction, load policy and fraction. |
| Sites::repeated_site, header_flags, editor_flags | ce_repeated_site, ce_fields_binding, ce_fields_bind_step, ce_fields_site_facts, ce_fields_section_step, ce_header_flags, ce_editor_flags | Projection holds declaration cache across reads. Live role and value stay with the row. |
| Keyed { backs, nodes, by_key }, holds, walked_with_key, put | ce_keyed_holds, ce_keyed_walked_with_key, ce_keyed_put, ce_fields_keyed_patch, ce_fields_index_get, ce_fields_index_edit | K stores and searches ordered key and ID columns. Rust supplies buffers and typed projections at K-selected slots. |
| is_split_placeholder, navigates, extent, fault, sort_removals | ce_is_split_placeholder, ce_navigates, ce_extent, ce_fault, ce_sort_removals, ce_fields_merge_page | K computes predicates, totals and diagnostic bytes, then orders borrowed removals by schema rank and key. |
| DevelopmentSites::read, sources, node_site | ce_site_read, ce_site_sources, ce_site_node, ce_fields_sha_page, ce_fields_xst_* | K validates XST, indexes entries and interns paths in lookup order. Each table owns immutable bytes and mutable index until drop. |

The benchmark workload is a batch of video flag combinations. Compare
identical Boolean inputs and output checksums, alternating optimized K and
Rust first. Record elapsed nanoseconds and scratch bytes. No shipping
performance claim.

## Running the checks

Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, EXACT3_PIN, the pinned RUSTUP_TOOLCHAIN and
K_PIN or LASER_PIN from the active toolchain. The check writes temporary
files under CARGO_TARGET_DIR/fields. It never edits the reference tree.
The lead exports CE_BASE_SNAPSHOTS when checking a scratch copy. The
default is the published snapshot directory in the checkout. Every
base file must match the newest snapshot. The other 35 files must
match oracle/providers.tsv and the corresponding checkout files.
The lead's reduced staging tree can omit upstream directories. Each
omitted provider is marked as checked by digest alone.

The replay requires version 2 of the Laser test report. It checks
that the requested entry completed under all three arms, that every
test ran and that the exit status agrees with the reported results.
A rejected or invalidated entry fails the check even on a seeded run.

* `./check.sh build` verifies and builds native64 and wasm32 from K alone.
* `./check.sh generate` builds the Rust reference, checks fixed answers
  including the native stock rows, compares large documents through the
  production adapter and runs the million rounds in oracle/generate.rs. Each
  round exercises text, bytecode, XST, numeric, control and Markdown
  readers. A mismatch prints the triggering input. The same driver
  measures reverse-ordered site reads and removals at six sizes and
  compares random removals through 100,000 rows.
* `./check.sh differential` also compiles the Rust oracle, checks the
  committed vectors and generated inputs, runs the three K arms and
  Wasm, and seeds faults.
* `./check.sh` adds a scratch stock build and a separate binding crate
  linked to K. It runs the engine worker, engine library, full crate and
  all integration targets outside contract. It writes evidence.json and
  returns failure if any required command fails, including the stock
  contract. The negative controls must reject a bypass. Counts separate
  the extra overlay probes from original unit tests.
* `./check.sh quick sites` runs one K replay against committed answers.
  The other selectors are video, publication, carried, controls, effects,
  projection, markdown and sides. Use these with kmutate.
* `./check.sh lead` uses the lead's production assembler with paint,
  state, fields and engine and writes lead.json. The lead's dependency
  selector imports two integral functions from state.
* `./check.sh bench` prints the paired video timings. Columns in bench.tsv
  are workload, calls, pair, Rust ns, K ns and checksum.
* `./check.sh native` additionally enables exact_native and
  exact_host_appkit and runs the engine library tests through K. It uses
  the same scratch overlay as the default check. Run them in sequence.
  It also replays the additional stock test through the adapter and
  compares every emitted row with the committed Rust answers.
* `./check.sh recheck carried controls effects publication markdown`
  replays each matching occurrence of a surviving replacement from
  oracle/mutations. It writes separate *.retest.tsv files. Use
  `kmutate sites.lsrk --root . --run './check.sh quick sites'` to sample
  an implementation from scratch. For publication_helpers.lsrk use
  the selector publication.

## How the adapter works

The scratch overlay replaces the assigned bodies at their existing
Rust signatures. It preserves the test modules and test dependencies.
The compiled Rust oracle uses the unmodified pin.
The default check first adds oracle/stock_rows.rs inside the stock
material test module in scratch. It uses the original boot fixture,
session, plan, scene and private Rust bodies to record 53 more answers.
These rows include shadow and animation wires, press activity, retained
strings, command actions and site facts. They also run in the K-only
replay. The probes in oracle/probes.rs check navigation edits and compare
four weakly exercised entries with their original bodies. Test instrumentation records a
binding only after its native return passes the status check. The same
Cargo executable runs with early returns enabled in all bindings. A
second control supplies correct Rust answers for the extra comparisons.
It passes output equality and must fail the call requirement. The
worker and library gates also require the named binding returns seen
in the previous audit for their product. Removing any one required name
from a passing trace must fail the gate. Four additional runs perturb
one result after K returns, changing the Markdown bytes, fault text,
flags or removal order. Each must fail the corresponding comparison.
Repeating with FIELDS_DISCARD calls K, discards its answer and returns
the stock output. This control passes equality and tracing but fails
the requirement that each perturbation change the result. This tests
output use at these four comparisons. The installation check separately
inspects delegation in private bodies.
A source check never counts as an executed test.

The default and native builds have different scene schemas. Cargo identifies each
active generated schema. The adapter reads the field declarations to
emit typed loans with an exhaustive Sides destructuring check. No
Rust schema, build step or source is needed for the K-only build.

* DevelopmentSites owns immutable XST bytes and two K-managed indexes.
  K checks every byte range, validates the plan hash, looks up sites
  by binary search and interns source names. Above 16 MiB of plan or
  data the adapter lends SHA-256 blocks in 1 MiB pages, the 13-byte
  entry header, the path and a 24-byte suffix separately. K keeps
  wide offsets and probes a table one slot at a time. Rust supplies
  storage, walks the file list and copies out strings and empty fields.
* The CoreEngine, plan and session remain external owners. The reader
  supplies only one epoch. K requests a fallback slot only for a
  missing host number. It selects journal and string handles, formats
  columns and parses holder and gap keys. K returns modal actions to
  the session owner. It never retains a loan in a later epoch.
* Projection supplies the Sites::kind classifier. K drives declaration
  cache requests, last-writer property resolution, first-cursor
  selection, section traversal and flag computation. K inserts and
  removes keys and node IDs in sorted slices for all three navigation
  indexes. Outside callers retain their reference-returning API over
  typed payloads placed at the positions K returns. Rust owns the
  backing vectors. See oracle/adapter/index.rs.
* For removal order K recognizes sorted and strictly reversed runs,
  then uses stable byte passes on mixed input. On scratch refusal it
  falls back to in-place stable partitions. Rows cross the ABI in
  pages of at most 1,048,576 pairs. K merges ordered loans with a
  left bias on ties. The adapter supplies windows and copies results.
* K can operate on indexed side tables or a stream of borrowed schema
  rows. For the latter, it compares typed fields, including nested
  records, and the text payload. K decides which tables count, which
  rows are upserts and which keys are removed. The adapter executes
  those commands on the caller's maps and copies out scene records.
  K requests a whole-table move for an empty destination. Otherwise
  the adapter passes the candidate and incoming row to ce_merge_sides.
  Erase passes the lower bound to ce_remove_rows or ce_remove_table_key.
* Native paint input is a loan of tagged columns. K selects owned lists
  even when empty. It packs stop options, serializes shadow and motion
  documents, and writes wire or diagnostic bytes. Transition timing
  handles index six caller-owned values plus a default.
* For numerical differential results, two NaNs compare equal by class.
  All other results must match bit for bit, including signed zeros.
  Scene field equality follows Rust PartialEq instead. Even identically
  encoded NaNs differ there. Both Unicode tables are rebuilt with the
  pinned Rust compiler during the full check and compared byte for byte.

## Signed zero

One K program serves all targets. The caller supplies four bits
describing Rust operations on opposite signed zeros. The probe in
oracle/adapter/zero.rs uses only two zero constants of each width.
K compares the actual inputs and chooses the output. The default
for a clear bit is to take the second operand on that tie.

| Call | First operand wins when set | Operand order |
|---|---|---|
| Range maximum, kinds | 64 | +0, −0 |
| Range maximum, kinds | 128 | −0, +0 |
| Grid minimum, gap_tags | 16 | −0, +0 |
| Grid minimum, gap_tags | 32 | +0, −0 |

For the four mixed-zero rows in oracle/vectors.tsv the result field
contains two bit patterns separated by a vertical bar. The clear-bit
answer comes first. The Rust comparison selects exactly one pattern
using the local probe and rejects a different sign. K replay exercises
both variants on every host, including Wasm. The generator compares
K with the actual range bounds from Rust, both sanitized values
and form rows, and all four zero pairs for grid gaps. The measured
bits are recorded in evidence.json.

## Markdown storage

ce_markdown_text takes UTF-8 and output as byte slices and scratch as a
slice of u32 words. A single ASCII alphanumeric word needs no parsing
storage. Other input uses the upstream pieces reader. On -1 retry with
more words, using the minimum in word zero when supplied. On -3 grow
only the output. Invalid UTF-8 returns -2. The adapter starts with 4,096
words and at least the input length in output bytes. The caller may
discard both buffers on failure.

Above 8 MiB the adapter asks K about literal and bold word spans
and independent paragraph cuts. Complete paragraphs can release
scratch before the next loan. A possible fence, table or reference
stops the cut search. The generator also uses 64-byte windows so
the Rust comparison reaches these branches on short examples.
The limits check covers five large inputs, five short window cases
and the 39,304 triples formed from 34 paragraph fragments.

The ABI can represent at most u32::MAX elements per slice. Structured
input starts at 4,096 + 51 times the byte length + 16 times the LF
count in words and needs additional space for pieces. The large tests
exercise the old byte overflow, including a structured document. They
do not establish equivalence for an indivisible block larger than
the reader's u32 workspace or on allocation failure. See oracle/markdown_limits.rs for the exact input recipes.

## Storage and source counts

The nine implementation files contain 1,805 lines of K. The
Markdown table is part of the vendored reader. Vendor code, tests and
bindings are excluded from the implementation count.

* The oracle has 4,146 lines (1,963 Rust, 1,286 Python, 882 K, 15 JS).
* The adapter has 1,640 lines (836 Rust, 804 Python).
* The shell check driver has 25 lines.

See research.md for working storage and REPORT.md for measured results.
