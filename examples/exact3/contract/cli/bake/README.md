# Contract CLI bake group

Interface at the Exact3 pin in [the group plan](../PLAN.md). This is
the target interface. [Coverage](coverage.csv) distinguishes implemented
operations from proposed ones. Join the shared schema once, followed by
this group's helpers in source order, then tests. Host calls use scalars
and synchronous loans. An absent row is 0xffffffff.

| Rust item | K counterpart | State owner |
|---|---|---|
| activities::shape | cli_activities_shape | Bake borrows plan tables and writes the first diagnostic |
| midi::shape | cli_midi_shape | Bake borrows plan tables and writes the first diagnostic |
| bake::ViewId | u32 | Tree builder issues IDs starting at one |
| bake::BakeRunError | CliBakeRunError (all nine tags) | Boot publishes one error, driver releases it |
| BootOptions and Default | CliBootOptions, cli_boot_options_default | Caller owns the viewport, URL, time and font inputs |
| BakedSession, boot | CliBakedSession, cli_boot | Bake owns slot and resource settlement, requests, evaluation and projection |
| set_viewport, set_time, set_root_font_size | cli_bake_turn via cli_baked_set | Session refreshes facts and replaces projection |
| plan, tree, roots, site_of, journal | cli_bake_projection for roots and sites, other accessors remain targets | Session lends published rows |
| compute_layout, frame, preorder_ids | cli_bake_compute_layout (target), cli_bake_projection, cli_bake_preorder_ids | Session owns frames, traversal owns work stack |
| resource_sources, pending, resource, resource_args | cli_bake_resource_sources, cli_bake_pending, cli_bake_resource, cli_bake_resource_args | Session owns ordered source, answer and argument rows |
| resource_is_placeholder, resource_reads_store, resource_draws_entropy, bake_warnings | cli_bake_resource_is_placeholder, cli_bake_resource_reads_store, cli_bake_resource_draws_entropy, cli_bake_warnings | Session owns flags and unique warnings |
| BakeFrame, slots, slots_mut | CliBakeFrame, cli_bake_live and cli_binding_set | Projection owns each row, bound, when and component scope |
| BakeEval, eval_in | CliBakeEval, cli_bake_turn and cli_bake_dispatch with external VM | Evaluation borrows active frames, owns derive cache and route state |
| facts::page_answer, host_fact_answer | cli_page_answer, cli_host_fact_answer | Bake builds ordered values or reports failure |
| facts and session resources_reading_clock | cli_resources_reading_clock | Analysis owns fixed point and action scratch |
| TreeBuilder, new, build_roots | CliTreeBuilder, cli_tree_builder_new, cli_bake_projection, cli_bake_batch | Builder owns ops, roots, sites, journal and indexes until publication |
| layout::Frame | CliLayoutFrame | Layout writes raw x, y, width and height bits |
| layout::compute_layout, compute_layout_with_text, fit_content_height | cli_compute_layout, cli_compute_layout_with_text, cli_fit_content_height | Layout owns the job, measurement and fragment walk, releasing scratch after copying frames |
| bake_lint::lint_at, hidden, has_zero_dimension, in_placeholder | cli_lint_at, cli_lint_summarize, cli_bake_has_zero_dimension | Lint borrows the session and owns traversal and first diagnostic |

Use `./check.sh` with the environment in PORTING.md. The caller owns
initialized backing and releases it after copying the published result.
Pure diagnostic writers return a length or -1 short storage, -2 malformed
input, -3 overflow. Discard edits on failure. A trap leaves charge unknown.
The named baseline for `./check.sh bench` is MIDI shape validation on the
same compiled message declaration, with alternating timed batches and
allocation counts. Keep individual samples. No production parity claim.

## Delivered boundaries

The shared store and the two public session entry points remain targets.
There is no callable K `cli_boot` or `cli_compute_layout` yet. The shipped
library exports 33 synchronous writers. Each takes input and output byte
slices and returns i64. The text writer additionally borrows editable
u8 marks and f32 advances, one of each per text byte. All loans cover
one call. The standalone memo writer keeps the destination contents between
calls. Operation 0 initializes or clears
the entire table. Operations 1 and 2 read or assign a handle, while 3
bypasses memoization for an owned derive. On an error, discard that
table and start with operation 0.
The adapter passes a disjoint destination, discards it on a negative
result, and retries variable-length diagnostics with more space.
Indexes and lengths use little-endian u32 words. Row IDs start at zero,
except view IDs which start at one. Only the first returned bytes commit.
K owns the traversal arenas, table contents and publication decisions.
Rust keeps the byte buffers alive, lends typed objects, constructs the
layout-facing StyleTree and runs the VM, layout jobs and host callbacks.

| Writers | Input and output |
|---|---|
| cli_activities_shape, cli_midi_shape | [Plan projection](oracle/adapter/plan.rs) to empty success or diagnostic ID, NUL and message |
| cli_page_answer, cli_host_fact_answer | Plan with a selected shape or [fact context](oracle/adapter/facts.rs) to absent, Value bytes or a tagged argument or availability error |
| cli_resources_reading_clock, cli_bake_deps_ready, cli_bake_reads_store, cli_bake_store_closure | [Bytecode ranges and flags](oracle/adapter/deps.rs) to one byte per resource |
| cli_bake_schedule | The same tables with member flags to pairs of round and resource ID. Round zero initializes empty lists. Each new round clears the derive cache. A failed operation ends execution of the transcript. |
| cli_bake_check_finite_args | Canonical list of Values to empty success or the first argument error |
| cli_tree_builder_new | [Parent, arm and order rows](oracle/adapter/tree_loan.rs) to per-node each IDs, ordered child tuples and slot-owner pairs |
| cli_tree_members_entry | K index with a five-word request header to ordered child pairs, owned slot IDs or the first Each region. |
| cli_bake_preorder_ids, cli_lint_request | [Indexed views or completed root count](oracle/adapter/walk_loan.rs) to ordered view IDs or one layout request, refusal site or end |
| cli_lint_at | [Frame, style and property rows](oracle/adapter/lint_loan.rs) or a layout error to empty success or site, diagnostic ID, NUL and message |
| cli_layout_computed | [Document and nearest-first ancestors](oracle/adapter/computed_loan.rs) to layout direction and the inherited font size bits |
| cli_layout_measure | [Known sizes and measurements](oracle/adapter/measure_loan.rs) to raw size, min/max contributions, baseline and optional ratio |
| cli_layout_text | [Own style, inherited font size, offer and UTF-8 bytes](oracle/adapter/text_loan.rs) to leaf metrics. K resolves the line height, handles textarea whitespace, measures three offers and combines the results. |
| cli_layout_fragments | Raw offsets, sizes, child counts and node generations to absolute frames in binding order. K selects the last depth-first visit for repeated nodes. |
| cli_tree_slot | [Outer-to-inner frames](oracle/adapter/slot_loan.rs) to the matching component use and its optional fill arm. A nearer unfilled use shadows older uses. |
| cli_layout_leaf | Node and field sizing tags, empty-child flag and two auto flags to leaf sizing and optional canvas dimensions |
| cli_tree_frames | [Region, arm range and subject tag](oracle/adapter/frame_loan.rs) to an arm, frame tag and count, or no children |
| cli_layout_dimension | [Dimension tag and two scalars](oracle/adapter/dimension_loan.rs) to a length tag with up to two payloads, including authored percentages and calc terms |
| cli_bake_scope | [Innermost-first frames](oracle/adapter/scope_loan.rs) to a binding position, row index, checked depth or absence |
| cli_bake_turn | A setting, resource or derive request and a session table to an answer or replacement table, including the next fact request. |
| cli_bake_live | A query, live prefix, slots, derive rows and frame events to the resolved handle, evaluator request or trap with its pc. Also supports stack edits and cuts. |
| cli_bake_projection | A staging or published table to a view ID, site, roots, frame, merged frames or an atomic publication result. |
| cli_bake_batch | [Style operations](oracle/adapter/batch_loan.rs) to an error or the root list, view types, children and payload destinations computed by the kernel. |
| cli_bake_flags | Initial reader bits and ordered resource observations to reader bits or interleaved rows. A lookup returns three flags by resource ID. |
| cli_bake_leases | Evaluator memo table, private IDs and VM payload bytes to reset state, the selected value or a replacement table. |
| cli_bake_catalog_entry | Interleaved flag bytes and names to one retained table. Queries return the first matching resource and flags, pending indices in declaration order or the clock placeholder column. |
| cli_bake_memo_entry | A derive count and reset, read, publish or local operations to retained K slot handles. This tests the table independently of the payload pool. |
| cli_bake_read | [Resource state](oracle/adapter/resource_loan.rs) and request kind to a borrowed value flag or a new canonical Value |

The adapter retains K's session, stack and projection tables as bytes.
The public testing API also accepts a caller-owned Rust map.
[Its conversion](oracle/adapter/layout_api.rs) copies the frames returned
by K into that map and preserves other entries.
The session header holds 48 bytes followed by a 16-byte resource row
per resource and a 12-byte derive row per derive. The stack contains
28-byte events. The projection starts with site, root and frame counts
followed by dense site IDs, ordered roots and five words per frame.
The shared modules own the edits. See [the join notes](NOTES.md) for
the outstanding providers. The standalone memo, slot and scope writers
are still tested independently of the live session path.

For the fresh style batch let n be the operation count and m the
number of input words. Supply writable u32 operations (8n), child
IDs (m), u64 nodes (2n) and index (2n), u32 edges (m) and roots (n),
and u64 actions (n). These are upper bounds for the fresh tree.
Each operation has eight u32 fields after a leading count. A final
child ID pool supplies the ranges. The provider owns graph edits.
The adapter supplies typed property values and patches by dense
payload ID. The shared operation arena validates child ranges and
passes just its written prefix to the kernel.

The retained tree index starts with five u32 words. The first three
are a query tag, parent and arm. The final two count nodes and child
items. The builder writes one Each region ID per node, four words per
child (parent, arm, tag, ID), then owner and slot pairs. Operations 0,
1 and 2 query children, slots and Each respectively. The catalog starts
with a u32 count. Each row has a flag byte, u32 byte length and UTF-8
name. Bits 0 through 3 indicate placeholder, store reader, entropy and
pending. The standalone memo buffer contains a result handle,
a payload count and one u32 handle per derive. An absent handle is
0xffffffff. The live evaluator pairs that table with n private u32
IDs followed by a byte pool. Each ID identifies a length-prefixed
Value. K resets, saves and looks up the payload. The adapter converts
the trusted VM representation to and from exact_plan::Value.

The forest loan starts with the row count and a root edge span.
Each of the next rows contains an edge span and a unique nonzero
wire ID. K builds an open-addressed index from arbitrary row order.
The edge pool holds wire IDs. A missing view is skipped.
Storage depends on the number of views and edges, including when
view IDs are sparse. Rust packs the rows. K looks up edges and emits
the preorder including original IDs.

For lint the loan carries preorder rows. A K arena holds the parent row,
inherited flags, replacement flag and direct child maximum per node.
The maximum starts at positive zero. NaN edges never displace a finite
edge. A tie between signed zeros is unobservable since lint uses only
a strictly positive extent. The first warning is returned in preorder.

For inherited direction and font size the adapter lends the document
mask and pair, then ten words per node in parent order from the leaf.
Four masks cover local, written, platform start and bare text fields.
Three pairs carry direction and font bits. Supply two u64 and four u32
scratch elements per node. The style kernel runs both passes on the
same parent links. A word index identifies each font, retaining the
original bits in the loan. The adapted scratch copy adds read-only
[accessors](oracle/adapter/style_access.rs) for private kernel sources.
The fixed and generated references use the original StyleTree.
Regenerate the K-only provider with
`python3 -B ../../../kernel/style/shared/vendor.py vendor/style_api.lsrk tree computed`.

Stage the output of `python3 join.py`, run `python3 oracle/stage.py DEST`
and copy `vendor/base/text.lsrk`
and `view_index.lsrk` beside the result. The lead’s stage_bake.py assembles memo, catalog and members into
bake_wire.lsrk. Three entry wrappers import those implementations.
The join emits only selected
declarations from the vendored modules and the files in [order](order). Deduplicate those
declarations when assembling other groups that also use plan analysis,
layout units, numeric conversions or the kernel style text helpers. No shared record is redefined.

## Checks

From the repository environment set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE as in PORTING.md.
The environment must supply RUST_TREE explicitly for Rust checks.
Use the pinned Rust toolchain, Node 24, Python 3 and the offline Cargo
registry. A full checkout includes the lead's scratch-copy helper and
compiler wrapper. No Rust checkout is needed for the K-only join.

* `./check.sh` builds and verifies the library, harvests fresh answers,
  checks the committed bytes and calls each adapter with and without
  its K calculation. Controls also flip the first returned byte and
  substitute Rust's recorded bytes for a distinguishable K result.
  The harness checks the raw return, writer number and published bytes. A seeded
  native comparison exercises every writer at least a million times.
  The check then runs three-arm and Wasm replay, tests named faults
  and runs both complete suites in a disposable tree.
  It writes [evidence.json](evidence.json) with each suite's raw exit.
  The comparison requires matching failure names and counts, executed
  dependent tests and all scoped cases. A red control blocks rung 3
  even if the comparison passes. The lint timing records medians of
  five calls at four sizes. Rust includes layout, K starts from the
  frame loan and both must return success.
* `./check.sh group` stops after the seeded faults. `./check.sh capture`
  regenerates vectors from the pin and tests native parity. Both modes
  replace the evidence file, so finish with a full check.
* `./check.sh audit` verifies [the retained records](oracle/mutation-files.tsv)
  and [the input hashes](oracle/mutation-inputs.json). The regular
  check also verifies them. For changed files only, run for example
  `./check.sh audit lint facts`. Each campaign uses seed 2, up to 40
  faults and two jobs. A focused Lean-checked Wasm replay runs first,
  then the complete Wasm audit for surviving changes. Outputs go to
  `$CARGO_TARGET_DIR/cli-bake/audit`. Use `python3 oracle/recheck.py LOG.tsv`
  for survivors. After updating records, `python3 oracle/records.py record`
  records the new input snapshot. Historical campaigns retain their
  original compiler and source hash. The current manifest verifies
  the checkout and retained logs without relabeling historical runs.
* `python3 oracle/catalog_refusal.py` changes the catalog handle in
  scratch after publication and checks that stale handles are refused.
* `python3 oracle/site_refusal.py` forces the local view ID counter
  to exhaustion in scratch and compares the real guard with its mutant.
* `./check.sh limits` runs the native size test. The default check and
  group mode also record it in oracle/limits.json.
  A 64-bit host maps a sparse 4 GiB loan and scans zero-filled text.
  The original and deliberately changed writers are both exercised.
  This test and the Wasm audit only need the K checkout and toolchain,
  Node, Python, a C compiler and the compiler pin in K_PIN or LASER_PIN.
* `./check.sh bench` prints raw paired samples.

Numeric results compare NaNs by class for generated dimensions,
measurement ratios and single-field numeric fact records, including
the optional device pixel ratio.
All other bytes compare exactly, including signed zeros and tags.
[The audit response](AUDIT-RESPONSE.md) maps findings to regressions.
[Blockers](BLOCKERS.md) identify missing integration surfaces. The
line counts in coverage.csv represent scoped Rust files. A partial
file contributes its full size to its evidence rung, even if only
some operations have moved.

Scaffolding counts exclude vectors and logs. The harness and audits
under oracle/ have 4,848 lines including the K guard tests,
with another 2,142 lines under oracle/adapter/ for marshalling and
installation. check.sh and join.py add 68 lines of build glue.
None of these lines counts as K implementation.
