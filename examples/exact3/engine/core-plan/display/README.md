# Display inspection

This group implements [three source files](coverage.csv) in exact-core-plan.
The [lead schema](../types.lsrk) defines the shared records. For K function
names in the table, prepend `cp_`. The numbers are the operations in
[entry.lsrk](entry.lsrk). The adapter passes fixed-width slices to
`cp_display_query`. The carried-style predicate has its own export.

| Rust | K | State and result |
|---|---|---|
| DisplayScope, Inputs, display_in_scope | display_inputs, display_in_scope (10, 11) | One plan and order per admission. K initializes readiness, caller counts, unframed callers and cycle marks on 10. Reuse the same work and unchanged tables on 11. |
| guard_in_scope, grid_guard_in_scope, guard_payload | display_frames, grid_guard_in_scope, display_guard_payload (12–14) | K visits pending frame paths and deduplicates alternatives. |
| Tier2Promotion, tier2_text_promotions, needs_tier2_text | CpTier2Promotion, tier2_text_promotions, needs_tier2_text (1, 2) | Scan binding expressions, apply skip membership and publish triples in node and declaration order. |
| format_tier2_promotion_diagnostic | format_tier2_promotion_diagnostic, display_dictionary (3, 4) | Write UTF-8 into a byte loan. Immutable IDs index the reason and property strings. |
| tier2_carried_style | tier2_carried_style | Pure style predicate. |
| selection_binding, outline_none, plain_text_style, selection_boundary | display_selection (20–23) | The corresponding private helpers return a flag or an optional flag. |
| uses_text_selection, selectable_text, selectable_group, suppress_focus_ring, uses_selection_group | display_selection (24–27), uses_selection_group (28), display_children (60) | Borrow node, handler and binding rows. Check child and insertion edges and fold boundaries. |
| style_operand, unread_style, unread_rows, measures_typography, typography_style, stacking_style | display_properties (30–34) | Select a catalogue answer, fold a mask, or check a declaration or plan. |
| needs_paint_order, needs_offset_bases, paint_order_key, POSITIONED_VIEWPORT_GEOMETRY | display_counts (35–36), paint_order_key (37), display_key (38), CP_POSITIONED_VIEWPORT_GEOMETRY | Check count keys and select a diagnostic. |
| ordinal, binding_name | display_ordinal (39), display_binding_name (59) | Choose the catalogue and format names or unknown ordinals. |
| centered_caption | display_centered_caption, display_caption_request (40, 57) | Request literal facts and resolve the final alignment. |
| grid_style_links, grid_templates, grid_template_id, grid_column_count | grid_style_links, grid_templates, grid_template_id, grid_column_count (41–44) | Check forest membership, publish up to two source offsets, find the first match and reduce 64-bit column replies. |
| solver_gaps, unsupported_blocks | display_solver_gaps (45), unsupported_blocks (46) | Select a grid declaration for the solver. K builds the panel table, propagates unsafe edges and emits refused IDs in order. |
| percent_block_offset | percent_block_offset, display_request_percent (50, 58) | Check linked parse replies. |
| OffsetBases, OffsetLink, OFFSET_BASES | display_offset_covers, display_offset_prop, display_exact, display_offset_record (51–55, 61) | K requests witnesses and owns a tri-state parent cache per admission. Recording consumes it. The Rust constant supplies the covers and record function addresses. |
| positioned_gaps | positioned_gaps (56) | K checks viewport roots and ancestors, orders gap keys and publishes the exemption count. |

## Storage and boundaries

The interface accepts a decoded plan. The lead's CpDisplayScope and
CpOffsetLink describe the session and links. This group works on their
borrowed tables and workspace directly. The caller supplies backing storage
and retires it after inspection. K assigns indices, initializes and updates
scratch, checks capacity and determines the published prefix. Preserve
the initialized prefix on a frame retry (`0xfffffffe`), grow the loan and
repeat the same operation. For length results `0xffffffff` refuses publication.
For optional indices it means absent. A trap discards unpublished work.
Optional predicates use 2 for absent. Offset checks request a parent with 2
or a binding witness with 3 plus the binding's local index.

[The Rust adapter](oracle/adapter) projects rows, provides backing vectors,
calls the generated bindings and converts published results to Rust types.
It interns K dictionary strings for static lifetimes. The test workspace
still supplies other groups' instruction walking, flow checks, component
scopes, catalogue, theme, literal and parser results, layout and paint
callbacks. The adapter stops polling choice and column callbacks when
their streams terminate. K selects from the replies. The full crate and
its dependencies remain outside this group's ownership.

### Audit boundaries

Promotion storage follows the projected node visits. Each visit takes
four input words and writes up to three output words. The loan uses
the entire projected word count as its capacity, so nodes may share
binding ranges. Caption operations 40 and 57 use a four-word header
containing the button ID, parent ID, node type and parent presence.
Presence distinguishes an absent parent from every u32 ID.
DisplayScope caches a frame projection and its readiness words for one
component mode. Changing the mode invalidates both before the next call.

## Checks

Use the [port environment](../../../PORTING.md) with the pinned compiler,
Lean checker, Cargo toolchain, writable cache and target directories, and
`RUST_TREE` pointing to the reference checkout. Outside the lane,
`EXACT3_BASE` is the fallback Rust tree. With no target directory set
the launcher creates a private temporary directory and uses it for the
compiler cache as well unless the environment provides one. Put `kmutate`, Node, clang
and Python 3 on PATH. From this directory run `./check.sh`. It compares
fresh Rust answers with both committed TSVs, runs Laser tests, wasm32,
mutation checks and unchanged Cargo tests, and writes [evidence.json](evidence.json).
At integration, exit 1 identifies the [shared stock census failure](BLOCKERS.md).
Exit 2 reports a difference or additional failure. Only exit 0 passes rung 3.
Only scratch copies receive the observer or replacements.

- `./check.sh quick` runs the adapter differential, both generators, both
  target replays and the named audit faults. It uses the recorded scope
  trace and skips the Cargo test suites and per-file kmutate samples.
- `./check.sh build` builds the K library without Rust source. Set
  `K_PIN` (or `LASER_PIN`) and `EXACT3_PIN` when pin files and Git trees are unavailable.
- `./check.sh mutate` runs the per-file sample against committed packets.
- `./check.sh bench` prints paired optimized scans of the 16-bit ID space.
  See [research.md](research.md) for timing and memory limits.

Scaffolding excluded from coverage totals 980 Rust adapter lines, 1,668 other
Rust harness lines and 1,280 lines of check scripts, probes and K replay code.
Generated ABI files stay in scratch.

The standalone replay reserves 128 KiB of wasm stack. The library takes
caller loans on both targets. The whitespace comparison calls K for each
valid Unicode scalar and compares with the active Rust toolchain.
The [generated differential](oracle/generated.rs) compares the Rust and
K promotion rows, predicate and diagnostic on a million plans, with seed
`0x1709`. It also compares UTF-8 errors on a million byte slices. The
[adapter check](oracle/adapter_probe.py) compiles the three adapters
beside the reference modules and counts calls at the generated ABI.
It requires a Rust comparison and an observed call for each of the
40 [adapter entries](oracle/entries.rs). In separate processes it
bypasses the entry and changes a successful K reply. Both controls
must fail the comparison. Two lower-level call replacements bring the
total to 82 controls. The [edge probe](oracle/audit.rs) harvests both
orders of repeated display declarations and caller paths with distinct
remaining step counts. [The text generator](oracle/grammar.rs)
uses seed `0x1258` for a million cases per path. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the tested operations.
The runner checks the compiler digest again at the end of the run.
No floating-point function returns a NaN in this interface.

The mutation command runs the default sample with seed 1 against a fresh
copy for every fault. There are 40 cases per file, except tier2.lsrk with
23 possible faults. A raw nonzero mutation result is retained in the
evidence. The harness compares every surviving file, line, substitution,
source and multiplicity against [the equivalence explanations](mutation-survivors.tsv).
It rejects any discrepancy, timeout, short run or unexpected exit.
The [sample](mutation-sample.tsv) records the raw results.


The [base check](oracle/snapshot.py) compares each vendored base file
against the published snapshots and requires the newest. The recorded
snapshot 006 hashes also allow a stand-alone export of this folder
and the sibling types.lsrk to build without the rest of the repository.
The production library must retain at least 719 Lean approvals. The
[31 named faults](oracle/audit_faults.py) each require a failed packet
after the unchanged native replay succeeds.
