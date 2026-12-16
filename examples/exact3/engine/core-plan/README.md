# exact-core-plan in Laser K

This is an experimental interface inventory for Exact3 fa6a2bcc. See
[the report](REPORT.md) for what runs, [PLAN.md](PLAN.md)
for store lifetimes and [GROUPS.tsv](GROUPS.tsv) for writer assignments.
The table specifies destinations, including unported items. The definition
row also covers unchanged re-exports. Aliases name the defining item.
The inventory combines default and native Rustdoc, conditional declarations,
public members and included list helpers. Generated catalogue exports belong
to the catalogue writer. The clipboard identities originate outside the
counted files.

A writer owns its arenas from construction to replacement or close. Read
operations borrow the receiver and return a copied value or an id scoped
to that owner. Session is the sole publisher of mounted changes. Arena
references never escape a turn as borrowed pointers. Dispatch ids name
K code selected by links. External modules retain their own storage.
Host driver results, settings I/O and external completions enter through
tagged requests. Rust remains the reference and owns all untouched rows.

The lead owns session. The [root ledger](coverage.csv) covers the original
index implementation until the index writer supplies all three rows in
`index/coverage.csv`. Each other landed group has its own ledger. With RUST_TREE set,
run `python3 -B oracle/ledger.py --all` for the whole crate. This checks
each claim and reports files without a claim as untouched. The brief reports 57,513 lines by
including a final empty split in each of 115 files. The ledger uses
57,398 physical lines. Links replays columns_tests.rs and
window_cases replays eager_lists.rs. Five more test files have
partial differential evidence and 36 remain untouched.

Twenty group directories have landed through aa4e82d684. The parent
uses the manifest of each production group and the ledgers of the
test groups. The combined check runs every available group check.sh
in the order of GROUPS.tsv. Only display_cases and hello_cases
have no directory in this snapshot. No claims are inferred from the
presence of a directory or interface alone.
The pinned census fails in both stock and adapted plan suites.
See [the report](REPORT.md) for counts, [evidence](evidence.json)
for commands and [blockers](BLOCKERS.md) for reproductions.

## Reproduction

Set LASER and LASER_LEAN_CHECK to the compiler and verifier, and
CARGO_TARGET_DIR and LASER_CACHE_DIR to scratch. Use absolute environment
paths. Run `./build.sh` for the native CpSizeIndex library, C header and
bindings under `$CARGO_TARGET_DIR/core_plan_index/abi`. This build reads
only the local K sources and the Python join. For differential checks
and integration also set RUST_TREE to the pinned Exact3 workspace.
Run `./check.sh` for evidence or `./check.sh bench` for paired samples.
Oracle scaffolding and adapter are excluded from coverage.

The root and session checks use the published refresh.py to verify
the lead’s dependencies against base snapshot 007. An isolated
copy of this directory needs CP_BASE_DIR set to the absolute path
of examples/exact3/base. The parent also compares group copies to
every published snapshot, reports older matches and rejects edited
copies. The complete run freezes the snapshots and group sources
in one temporary tree.

Use `./check.sh replay` for a fresh Rust harvest and comparison on
the lead owners. The index and session runs write replay-evidence.json
in the root and session directories. Both include the full standalone wasm32 traces and the earlier scalar probes.
This focused command excludes mutations, collaborator checks and the
Rust integration runs. The default check still runs them all.

Use `./check.sh joined` for the shared record experiment and the
combined library alone. The default `./check.sh` runs the lead index,
then landed group checks in manifest order on scratch copies, then the
combined library even when an earlier suite fails. See combined-evidence.json
for the individual exits, and joined-evidence.json after a joined-only run.
Each group runs with a separate Cargo target under the combined work
directory. This isolates build script outputs across adapted source
trees. The caller's stock Cargo target stays available for single-group
work. For binary installs outside the coordinated environment set LASER_COMMIT
and EXACT3_PIN to the full revisions.

The index check first verifies fresh Rust answers byte for byte,
replays them with K and builds the persistent library. A million
seeded calls compare the native index with Rust after each edit,
including the full fingerprint, logical work and every refusal. It tests mutated
source copies and runs stock and adapted tests in separate trees. The default returns nonzero on any
failure, including the stock census discrepancy documented in research.
Use `./check.sh differential` for rungs 1 and 2 only. The last run writes
evidence.json. The command prints the scratch directory at startup and streams each
step to a log there. Failures retain that directory.

## Running session interface

See [session/README.md](session/README.md) for the CpSession protocol,
numeric and Boolean root actions and staged turn operations. Run
`session/check.sh` for fresh Rust session vectors, three-arm replay,
the native owner, the wasm32 scalar projection and manual mutations.
Use `session/check.sh bench` for the paired modal workload. The
[session evidence](session/evidence.json) is generated separately so
the combined run leaves group files alone. The root default also
installs selected session calls beside the index adapter. It replays
the full public session harvest against that overlay, including modal
readback across multiple calls. For a dense numeric snapshot the
adapter asks K for ordered action stores and their program counters.
It handles up to 256 root slots and 512 parameter and declared-write
words. Before evaluation K checks typed parameters and capture rules
against the declared plan schema. The same evaluator checks writes, derives
and replies before publication. K selects the last submitted value for
each slot and finds the proposed router. Op 112 evaluates bounded
mixed actions, including record construction, command arguments,
text and list lengths, string searches and finite rounding. It reports
original input loans for unchanged stores. K tracks the active action and
last write PCs. Mounted actions and unsettled derives share a K body
table with separate dense and sparse indexes. The original linked
provider supplies typed step callbacks. Hook callbacks, larger actions and graph settlement
still use Rust. The reharvest counts K evaluations and stores. The adapter
selects journal lines at mount, settlement and list feedback through
cp_session_once. The owner reserves and publishes the selected
UTF-8 lines and exposes the stored bytes to Rust for borrowed journal
views. K stores host geometry and answers frame and measure
during action evaluation. For overload drains it orders the commands
using the answers from the host callback. K owns ordinary command
argument lists through delivery and applies the committed batch's
modal changes atomically. The host materializes a borrowed
view on demand and retains exceptional loans. K stores pending primitive
bits and owns a plan value pool for bounded strings and aggregates.
Rust requests the live kind and bits from K on first borrow. Only an
exceptional loan needs a Rust value at submission.
Submission order survives failed publication. Only an accepted
publication clears the pending table. The owner resolves resource names and
checks settled value visibility, including retained results during
a refresh. The graph supplies cells. K compares structural values through the evaluator.

In the scratch copy of exact-core-regions, the default check replaces
the static site map with the upstream K trie and its adapter. The upstream Rust 2021 binding is a separate library. This also
works with older owner binding generators that reserved gen. Only the overlay uses the rustc workspace wrapper.
The plan still lends names, event and argument spans, and expressions.
The joined check compiles the table in a prefixed archive, then forces
it into the final link alongside the owner archives and the helpers.

## Running index interface

`index/owner.lsrk` exports CpSizeIndex. One host session slot creates,
owns and releases all nodes, key bytes, generations, journal preimages and
segment storage, plus a pool of sparse preview trees. Send operation 0 once before use. The joined implementation
uses cp_index_message for K callers with private storage and
cp_index_host for callers sharing a preview pool. See oracle/trace.py for source order. The names in the public
inventory are the logical operations. Use the entries below to invoke them.
The owner dispatches `send(op, key, ends, edit msg)`. The first nine u64
words of msg transport arguments and results, with raw f64 bits, 0xffffffff
for missing indices and ranges packed as start << 32 | end. The tenth
word counts logical work. Status 0 means success, 1–7 follow IndexError
in declaration order, 8 means malformed input. Keys are UTF-8. Replacement
takes concatenated keys and exclusive byte ends. Other operations borrow
their inputs synchronously. An arm retains the first checkpoint until
disarm or rollback. The caller rolls back an armed turn on refusal.

| Operation | Rust meaning |
|---|---|
| 0–3 | new, arm, disarm, rollback |
| 4–8 | replace_keys, push_back, push_front, pop_back, pop_front |
| 9 | splice_keys with start and end, plus pairs of key byte end and old position or missing |
| 10–12 | len, position, row with height, token, key bounds and is_measured_at |
| read_key | copy key bytes for a row into a caller buffer |
| 13–17 | prefix, totals with padding and gap, range_measured, row_at, max_offset |
| 18–19 | noise_at with denoised, padded_extent_definitely_fits |
| 20–22 | set_measured_height_at, invalidate_all, invalidate_row |
| 23–26 | set_leading, set_trailing, spread_estimates, resize |
| 27 | preview_heights with row indices and little-endian f64 payloads, returns preview total |
| 28–29 | keyed token and measured status, set_measured_height by key |
| 30–32 | capture_anchor, retarget_anchor, restore_anchor |
| window | window_led with two borrowed pin names and presence bits |
| 33–35 | window_led, indexed segment of last window, raw tree projection |
| 36 and order | required bytes and key count, copy a snapshot into caller-owned bytes and ends |
| 42 | replace_keys_indexed with key bytes and explicit position pairs |
| 43–46 | open a preview, set a row height, read its raw total, release it |
| 47–49 | padding and gap fields, shared key presence, denoised height |
| 50 | current sum-tree visits and successful membership rebuilds |
| 52 | report work to a dedicated K observer or read its cumulative count |
| fingerprint | borrow word storage for the ordered positions, rows, generations, both trees and read count |
| format_error | required byte count, write IndexError text only when space suffices |

The window shorthand supplies the viewport as both leads to operation
33. The index stores a canonical position map, rebuilt internally on
replace. The window entry accepts pin names directly. For pre-resolved pins use op 33. An anchor uses
the six CpAnchor fields in declaration order. Pass the caller's survivor
index in word 6 for retarget, or the viewport and resolved position in
words 6 and 7 for restore. Use cp_index_resolve_row before invoking
the resolver. Missing positions use the sentinel. For full
wire examples see [traces.rs](oracle/traces.rs). The [index call table](index/README.md)
lists the exact arguments and answers.

The Rust adapter retains a cache for borrowed key strings,
converts statuses, invokes caller-supplied resolvers and holds a K observer for
test-only counters per thread. Fingerprints format K projections in Rust.
It exposes the subset used by this workspace's tests. The stock crate
continues to supply the remaining plan and session behavior.

Scaffolding counts exclude TSV vectors and generated bindings. The
root oracle has 5,244 lines and the index Rust adapter has 624. The
session oracle has 20,490 lines and its adapter has 5,508 lines of Rust
and 2,155 lines of Python. The unchanged regions fixture adds 134 lines
of Rust and 10 lines of Python. The unchanged route table adapter adds
171 Rust lines. The upstream host view is 72 Rust lines. The
session receipt bridge adds 49 Rust lines and the compiler
wrapper adds 10 Python lines. Shell launchers are separate. These counts
earn no source coverage.

## Public interface by defining file

### `src/admission_support.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `needs_data` | `cp_needs_data` | admission |
| `uses_data` | `cp_uses_data` | admission |
| `translate` | `cp_translate` | admission |
| `needs_failure_records` | `cp_needs_failure_records` | admission |
| `require_supported` | `cp_require_supported` | admission |
| `AdmissionSite (Node, Handler, ModuleSource, Send, Binding, NodeBinding, Resource)` | `CpAdmissionSite` | admission |

### `src/baked.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `baked` | `cp_baked module` | paint |
| `Prepare` | `cp_prepare dispatch id` | paint |
| `scalar_clear` | `cp_baked_scalar_clear` | paint |
| `mounts_any` | `cp_baked_mounts_any` | paint |
| `needs_table` | `cp_baked_needs_table` | paint |
| `prepare` | `cp_baked_prepare` | paint |
| `prepare_guarded` | `cp_baked_prepare_guarded` | paint |
| `prepare_with` | `cp_baked_prepare_with` | paint |

### `src/catalog.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `KERNEL_DIGEST` | `CP_KERNEL_DIGEST` | catalogue |
| `NODES` | `CP_NODES` | catalogue |
| `name` | `cp_name` | catalogue |
| `AdmissionHost (Portable, UIKit, AppKit, AndroidCanvas)` | `CpAdmissionHost` | catalogue |
| `AdmissionHost::CURRENT` | `CP_ADMISSION_HOST_CURRENT` | catalogue |
| `HEADING_LEVEL` | `CP_HEADING_LEVEL` | catalogue |
| `IMAGE_NODES` | `CP_IMAGE_NODES` | catalogue |
| `CATALOGUE` | `CP_CATALOGUE` | catalogue |
| `KEYBOARDS` | `CP_KEYBOARDS` | catalogue |
| `ROLES` | `CP_ROLES` | catalogue |
| `STATES` | `CP_STATES` | catalogue |
| `FLAGS` | `CP_FLAGS` | catalogue |
| `VALUED` | `CP_VALUED` | catalogue |
| `RANGE` | `CP_RANGE` | catalogue |
| `PROPS` | `CP_PROPS` | catalogue |
| `STYLES` | `CP_STYLES` | catalogue |
| `section_counts` | `cp_section_counts` | catalogue |
| `PAGE_TABLES` | `CP_PAGE_TABLES` | catalogue |
| `header` | `cp_header` | catalogue |
| `features` | `cp_features` | catalogue |
| `module_features` | `cp_module_features` | catalogue |

### `src/code.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `clipboard_identity` | `cp_clipboard_identity module` | bytecode |
| `PACKAGE_ID` | `CP_PACKAGE_ID` | bytecode |
| `WRITE_TEXT` | `CP_WRITE_TEXT` | bytecode |
| `Instruction::op` | `CpInstruction.op` | bytecode |
| `Instruction::operand` | `CpInstruction.operand` | bytecode |
| `Instruction::second` | `CpInstruction.second` | bytecode |
| `Instruction::third` | `CpInstruction.third` | bytecode |
| `Instruction::string` | `CpInstruction.string_id` | bytecode |
| `Instruction::function` | `CpInstruction.function_id` | bytecode |
| `native_action_entries` | `cp_native_action_entries` | bytecode |
| `clipboard_module` | `cp_clipboard_module` | bytecode |
| `clipboard_command` | `cp_clipboard_command` | bytecode |
| `clipboard_writer_required` | `cp_clipboard_writer_required` | bytecode |
| `ClipboardSite (Module, Command)` | `CpClipboardSite` | bytecode |
| `admit_clipboard` | `cp_admit_clipboard` | bytecode |
| `Scan::walk` | `cp_scan_walk` | bytecode |
| `Scan::literal` | `cp_scan_literal` | bytecode |
| `derive_evaluation_order` | `cp_derive_evaluation_order` | bytecode |
| `resource_evaluation_order` | `cp_resource_evaluation_order` | bytecode |
| `optional_displays` | `cp_optional_displays` | bytecode |
| `literal_numbers` | `cp_literal_numbers` | bytecode |
| `display_toggles` | `cp_display_toggles` | bytecode |
| `closed_values` | `cp_closed_values` | bytecode |
| `binding_literal_value` | `cp_binding_literal_value` | bytecode |
| `binding_closed_values` | `cp_binding_closed_values` | bytecode |
| `has_press_action` | `cp_has_press_action` | bytecode |
| `active_press_cue` | `cp_active_press_cue` | bytecode |
| `closed_words` | `cp_closed_words` | bytecode |
| `closed_string_words` | `cp_closed_string_words` | bytecode |

### `src/columns.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `ColumnLink` | `CpColumnLink` | links |
| `ColumnLink::store` | `CpColumnLink.store` | links |
| `ColumnLink::kind` | `CpColumnLink.kind` | links |
| `ColumnLink::flags` | `CpColumnLink.flags` | links |
| `ColumnLink::state` | `CpColumnLink.state` | links |
| `ColumnLink::admit` | `CpColumnLink.admit` | links |
| `ColumnLink::publish` | `CpColumnLink.publish` | links |
| `Publish` | `cp_publish dispatch id` | links |
| `COLUMNS` | `CP_COLUMNS` | links |
| `carried_kind` | `cp_carried_kind` | links |
| `needs_columns` | `cp_needs_columns` | links |
| `TAB_COLUMNS` | `CP_TAB_COLUMNS` | links |

### `src/computed.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Declaration (Set, Clear, EmptyShadow, Palette, Shadows, Gradient, EmptyAnim, KeyframeAnims, Paint, PlaceholderColour, Invalid)` | `CpDeclaration` | styles |
| `Bind` | `cp_bind dispatch id` | styles |
| `StyleLink` | `cp_style_link dispatch id` | styles |
| `BlockGuard` | `cp_block_guard dispatch id` | styles |
| `StyleUnit` | `CpStyleUnit` | styles |
| `StyleUnit::borders` | `CpStyleUnit.borders` | styles |
| `StyleUnit::block` | `CpStyleUnit.block` | styles |
| `StyleUnit::display_scope` | `CpStyleUnit.display_scope` | styles |
| `StyleUnit::grid` | `CpStyleUnit.grid` | styles |
| `StyleUnit::offsets` | `CpStyleUnit.offsets` | styles |
| `StyleUnit::math` | `CpStyleUnit.math` | styles |
| `StyleUnit::font_math` | `CpStyleUnit.font_math` | styles |
| `StyleUnit::typography` | `CpStyleUnit.typography` | styles |
| `StyleUnit::insets` | `CpStyleUnit.insets` | styles |
| `StyleUnit::named` | `CpStyleUnit.named` | styles |
| `StyleUnit::metric` | `CpStyleUnit.metric` | styles |
| `StyleUnit::baked` | `CpStyleUnit.baked` | styles |
| `StyleUnit::paint` | `CpStyleUnit.paint` | styles |
| `StyleUnit::parse` | `CpStyleUnit.parse` | styles |
| `StyleUnit::bind` | `CpStyleUnit.bind` | styles |
| `TypographyLink` | `cp_typography_link dispatch id` | styles |
| `GridLink` | `CpGridLink` | styles |
| `GridLink::guard_in_scope` | `CpGridLink.guard_in_scope` | styles |
| `GridLink::configure` | `CpGridLink.configure` | styles |
| `GridLink::columns` | `CpGridLink.columns` | styles |
| `SCALAR_STYLES` | `CP_SCALAR_STYLES` | styles |
| `BoundStyle` | `cp_bound_style dispatch` | styles |
| `BoundStyle::publish` | `cp_bound_style_publish` | styles |
| `bind_style` | `cp_bind_style` | styles |
| `bind_selected_style` | `cp_bind_selected_style` | styles |
| `bind_guarded_style` | `cp_bind_guarded_style` | styles |
| `guard_calls` | `cp_guard_calls` | styles |
| `open_style_supported` | `cp_open_style_supported` | styles |
| `bind_scalar_style` | `cp_bind_scalar_style` | styles |
| `math_px` | `cp_math_px` | styles |
| `parse_scalar_open` | `cp_parse_scalar_open` | styles |
| `bind_painted_style` | `cp_bind_painted_style` | styles |
| `bind_border` | `cp_bind_border` | styles |
| `bind_guarded_border` | `cp_bind_guarded_border` | styles |
| `forms` | `cp_forms` | styles |
| `guarded_forms` | `cp_guarded_forms` | styles |
| `display_forms` | `cp_display_forms` | styles |
| `solvers` | `cp_solvers` | styles |
| `flex_columns` | `cp_flex_columns` | styles |
| `literal_value` | `cp_literal_value` | styles |

### `src/display_scope.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `DisplayScope` | `CpDisplayScope` | display |
| `display_in_scope` | `cp_display_in_scope` | display |

### `src/lib.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `exact_core::style_ir::Direction` | `core / Direction` | admission |
| `exact_core::style_ir::StyleValue` | `core / StyleValue` | admission |
| `exact_core_data::Capability as WorkCapability` | `core_data / Capability` | admission |
| `exact_core_data::Due` | `core_data / Due` | admission |
| `exact_core_data::Events as WorkEvents` | `core_data / Events` | admission |
| `exact_core_data::Failure as WorkFailure` | `core_data / Failure` | admission |
| `exact_core_data::Issued as IssuedCall` | `core_data / Issued` | admission |
| `exact_core_data::IssuedHttp` | `core_data / IssuedHttp` | admission |
| `exact_core_data::Target as WorkTarget` | `core_data / Target` | admission |
| `exact_core_data::TicketState` | `core_data / TicketState` | admission |
| `exact_core_eval::ReadSite` | `core_eval / ReadSite` | admission |
| `exact_core_eval::Trap` | `core_eval / Trap` | admission |
| `exact_core_eval::untyped` | `core_eval / untyped` | admission |
| `appkit_command` | `cp_appkit_command` | admission |
| `exact_core::layout_seam::read_border` | `core / read_border` | admission |
| `exact_core::style_ir::named::NAMED_STYLES` | `core / NAMED_STYLES` | admission |
| `vocab::Column as StyleColumn` | `schema / Column` | admission |
| `ListPlacement` | `CpListPlacement` | admission |
| `ListPlacement::count` | `CpListPlacement.count` | admission |
| `ListPlacement::shift` | `CpListPlacement.shift_bits` | admission |
| `ListPlacement::end_slack` | `CpListPlacement.end_slack_bits` | admission |
| `exact_core_data::host_facts` | `core_data / host_facts` | admission |
| `exact_core_data::kept` | `core_data / kept` | admission |
| `exact_core_data::terminal_surface` | `core_data / terminal_surface` | admission |
| `exact_core_data::viewport as viewport_data` | `core_data / viewport` | admission |
| `theme::family as theme_family` | `cp_family` | admission |
| `theme::fixed_literal as theme_fixed_literal` | `cp_fixed_literal` | admission |
| `Links` | `CpLinks` | admission |
| `Links::product` | `CpLinks.product` | admission |
| `Links::clipboard` | `CpLinks.clipboard` | admission |
| `Links::style_column` | `CpLinks.style_column` | admission |
| `Links::property_mask` | `CpLinks.property_mask` | admission |
| `Links::body` | `CpLinks.body` | admission |
| `Links::opcodes` | `CpLinks.opcodes` | admission |
| `Links::layout` | `CpLinks.layout` | admission |
| `Links::run` | `CpLinks.run` | admission |
| `Links::styles` | `CpLinks.styles` | admission |
| `Links::routes` | `CpLinks.routes` | admission |
| `Links::regions` | `CpLinks.regions` | admission |
| `Links::clips` | `CpLinks.clips` | admission |
| `Links::data` | `CpLinks.data` | admission |
| `Links::fetches` | `CpLinks.fetches` | admission |
| `Links::theme` | `CpLinks.theme` | admission |
| `Links::columns` | `CpLinks.columns` | admission |
| `Links::native` | `CpLinks.native` | admission |
| `needs_property_words` | `cp_needs_property_words` | admission |
| `sets_root_font` | `cp_sets_root_font` | admission |
| `Links::with_clipboard_writer` | `cp_links_with_clipboard_writer` | admission |
| `Links::admitted_tables_mask` | `cp_links_admitted_tables_mask` | admission |
| `Links::selection` | `cp_links_selection` | admission |
| `Links::in_column` | `cp_links_in_column` | admission |
| `Links::admit` | `cp_links_admit` | admission |
| `Links::admit_appkit` | `cp_links_admit_appkit` | admission |
| `Links::admit_on` | `cp_links_admit_on` | admission |
| `Links::admit_with_binding_sites` | `cp_links_admit_with_binding_sites` | admission |
| `Links::admit_with_sites` | `cp_links_admit_with_sites` | admission |
| `Links::admit_selected` | `cp_links_admit_selected` | admission |
| `Links::admit_linked` | `cp_links_admit_linked` | admission |
| `Links::check_code` | `cp_links_check_code` | admission |
| `exact_core::vm::Admission` | `core / Admission` | admission |
| `exact_core::vm::Counts` | `core / Counts` | admission |
| `tier2` | `cp_tier2` | admission |

### `src/links.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `PlanRef` | `retained plan id` | links |
| `IntoPlan` | `cp_into_plan dispatch` | links |
| `IntoPlan::into_plan` | `cp_into_plan_into_plan` | links |
| `SourceLinks` | `CpSourceLinks` | links |
| `SourceLinks::with_viewport` | `cp_source_links_with_viewport` | links |
| `SourceLinks::with_terminal_surface` | `cp_source_links_with_terminal_surface` | links |
| `SourceLinks::with_host_facts` | `cp_source_links_with_host_facts` | links |
| `SourceLinks::with_page` | `cp_source_links_with_page` | links |
| `SourceLinks::reads_page` | `cp_source_links_reads_page` | links |
| `SourceLinks::with_accounts` | `cp_source_links_with_accounts` | links |
| `SourceLinks::with_members` | `cp_source_links_with_members` | links |
| `SourceLinks::with_pages` | `cp_source_links_with_pages` | links |
| `SourceLinks::has_schedule` | `cp_source_links_has_schedule` | links |
| `READS` | `CP_READS` | links |
| `CALL_SENDS` | `CP_CALL_SENDS` | links |
| `HTTP_SENDS` | `CP_HTTP_SENDS` | links |
| `SOURCES` | `CP_SOURCES` | links |
| `SCHEDULED_HTTP_SENDS` | `CP_SCHEDULED_HTTP_SENDS` | links |
| `Product` | `CpProduct` | links |
| `Product::flex` | `CpProduct.flex` | links |
| `Product::grid` | `CpProduct.grid` | links |
| `Product::buttons` | `CpProduct.buttons` | links |
| `Product::bound_edges` | `CpProduct.bound_edges` | links |
| `Repeated` | `cp_repeated dispatch id` | links |
| `ThemeLink` | `CpThemeLink` | links |
| `ThemeLink::colour` | `CpThemeLink.colour` | links |
| `ThemeLink::rows` | `CpThemeLink.rows` | links |
| `ThemeLink::themed` | `CpThemeLink.themed` | links |
| `ThemeLink::contextual` | `CpThemeLink.contextual` | links |
| `THEME` | `CP_THEME` | links |
| `needs_layout` | `cp_needs_layout` | links |
| `LaunchRoute` | `cp_launch_route dispatch id` | links |
| `RouteLinks` | `CpRouteLinks` | links |
| `RouteLinks::launch` | `CpRouteLinks.launch` | links |
| `RouteLinks::router` | `CpRouteLinks.router` | links |
| `RouteLinks::location` | `CpRouteLinks.location` | links |
| `RouterCheck` | `cp_router_check dispatch id` | links |
| `ROUTES` | `CP_ROUTES` | links |
| `LAUNCH_ROOTED` | `CP_LAUNCH_ROOTED` | links |
| `ClipUnit` | `CpClipUnit` | links |
| `ClipUnit::horizontal_ports` | `CpClipUnit.horizontal_ports` | links |
| `ClipUnit::axes` | `CpClipUnit.axes` | links |
| `CLIPS` | `CP_CLIPS` | links |
| `bound_clips` | `cp_bound_clips` | links |
| `BodyLink` | `cp_body_link dispatch id` | links |
| `RunLink` | `cp_run_link dispatch id` | links |
| `RegionShape` | `cp_region_shape dispatch id` | links |
| `KeptLinks` | `CpKeptLinks` | links |
| `KeptLinks::rows` | `CpKeptLinks.rows` | links |
| `KeptLinks::occurrences` | `CpKeptLinks.occurrences` | links |
| `KeptLinks::occurrence` | `CpKeptLinks.occurrence` | links |
| `RegionOccurrences` | `cp_region_occurrences dispatch id` | links |
| `RegionOccurrence` | `cp_region_occurrence dispatch id` | links |
| `RegionRender` | `cp_region_render dispatch id` | links |
| `REGIONS` | `CP_REGIONS` | links |
| `KEYED_REGIONS` | `CP_KEYED_REGIONS` | links |
| `regions_with` | `cp_regions_with` | links |
| `keyed_regions_with` | `cp_keyed_regions_with` | links |
| `CARRIED` | `CP_CARRIED` | links |
| `SCHEDULED` | `CP_SCHEDULED` | links |
| `STATEFUL` | `CP_STATEFUL` | links |
| `STYLED` | `CP_STYLED` | links |
| `BOUND_STYLE` | `CP_BOUND_STYLE` | links |
| `MOUNTED_STYLE` | `CP_MOUNTED_STYLE` | links |
| `BORDERS` | `CP_BORDERS` | links |
| `PROPERTY_WORDS` | `CP_PROPERTY_WORDS` | links |
| `LISTS` | `CP_LISTS` | links |
| `WINDOWS` | `CP_WINDOWS` | links |
| `IMAGES` | `CP_IMAGES` | links |
| `TIMERS` | `CP_TIMERS` | links |
| `PAGINATED` | `CP_PAGINATED` | links |
| `DECODE_COMPONENTS` | `CP_DECODE_COMPONENTS` | links |
| `CLIPBOARD_WRITER` | `CP_CLIPBOARD_WRITER` | links |
| `COMPONENTS` | `CP_COMPONENTS` | links |
| `CONTROLS` | `CP_CONTROLS` | links |
| `HOST_COMMANDS` | `CP_HOST_COMMANDS` | links |
| `ROOT_FONT` | `CP_ROOT_FONT` | links |
| `SCROLL_ACTIONS` | `CP_SCROLL_ACTIONS` | links |
| `LITERAL_COLOURS` | `CP_LITERAL_COLOURS` | links |
| `CENTERED_CAPTION` | `CP_CENTERED_CAPTION` | links |
| `HIDDEN_TEXT` | `CP_HIDDEN_TEXT` | links |
| `UNREAD_ROWS` | `CP_UNREAD_ROWS` | links |
| `GUARD_CALLS` | `CP_GUARD_CALLS` | links |
| `DISPLAY_TOGGLE` | `CP_DISPLAY_TOGGLE` | links |
| `OPTIONAL_DISPLAY` | `CP_OPTIONAL_DISPLAY` | links |
| `NATIVE_BAR` | `CP_NATIVE_BAR` | links |
| `TABS` | `CP_TABS` | links |
| `PAINT_ORDER` | `CP_PAINT_ORDER` | links |
| `VIEWPORT_MINIMA` | `CP_VIEWPORT_MINIMA` | links |

### `src/lists.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `lists` | `cp_lists module` | lists |
| `EXTENT` | `CP_EXTENT` | lists |
| `VIEW` | `CP_VIEW` | lists |
| `uses_window` | `cp_lists_uses_window` | lists |
| `Options::estimate` | `CpOptions.estimate` | lists |
| `Options::initial` | `CpOptions.initial` | lists |
| `Options::margin` | `CpOptions.margin` | lists |
| `Options::follow_end` | `CpOptions.follow_end` | lists |
| `Options::read` | `cp_options_read` | lists |
| `repair_for` | `cp_lists_repair_for` | lists |

### `src/lists/index/geometry.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `IndexError (InvalidHeight, InvalidGeometry, DuplicateKey, UnknownKey, ExtentOverflow, CapacityOverflow, GenerationExhausted)` | `CpIndexError` and `cp_index_format_error` | index |
| `MeasurementToken` | `CpMeasurementToken` | index |
| `Anchor` | `CpAnchor` | index |
| `Window` | `CpWindow` | index |
| `Window::visible` | `CpWindow.visible_{start,end}` | index |
| `Window::overscan` | `CpWindow.overscan_{start,end}` | index |
| `Window::segments` | `CpWindow.segments` | index |
| `SizeIndex` | `CpSizeIndex` | index |
| `SizeIndex::new` | `cp_size_index_new` | index |
| `SizeIndex::replace_keys` | `cp_size_index_replace_keys` | index |
| `SizeIndex::push_back` | `CpSizeIndex.send` 5 | index |
| `SizeIndex::push_front` | `CpSizeIndex.send` 6 | index |
| `SizeIndex::pop_back` | `CpSizeIndex.send` 7 | index |
| `SizeIndex::pop_front` | `CpSizeIndex.send` 8 | index |
| `SizeIndex::len` | `CpSizeIndex.send` 10 | index |
| `SizeIndex::key` | `cp_size_index_key` | index |
| `SizeIndex::position` | `CpSizeIndex.send` 11 | index |
| `SizeIndex::height` | `CpSizeIndex.send` 12 | index |
| `SizeIndex::prefix` | `cp_size_index_prefix` | index |
| `SizeIndex::total_height` | `cp_size_index_total_height` | index |
| `SizeIndex::measurement_token_at` | `CpSizeIndex.send` 12 | index |
| `SizeIndex::is_measured_at` | `CpSizeIndex.send` 12 | index |
| `SizeIndex::range_measured` | `CpSizeIndex.send` 15 | index |
| `SizeIndex::invalidate_all` | `CpSizeIndex.send` 21 | index |
| `SizeIndex::invalidate_row` | `cp_size_index_invalidate_row` | index |
| `SizeIndex::set_measured_height_at` | `CpSizeIndex.send` 20 | index |
| `SizeIndex::window` | `CpSizeIndex.send` 33 with viewport leads | index |
| `SizeIndex::window_led` | `cp_size_index_window_led` | index |
| `SizeIndex::capture_anchor` | `cp_size_index_capture_anchor` | index |
| `SizeIndex::restore_anchor` | `cp_size_index_restore_anchor` | index |
| `SizeIndex::arm` | `CpSizeIndex.send` 1 | index |
| `SizeIndex::disarm` | `CpSizeIndex.send` 2 | index |
| `SizeIndex::rollback` | `CpSizeIndex.send` 3 | index |

### `src/lists/index/sum_tree.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `HeightPreview::total_height` | `cp_height_preview_total_height` | index |

### `src/lists/margin.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Margin` | `CpMargin` | lists |
| `Margin::parse` | `cp_margin_parse` | lists |
| `Margin::resolve` | `cp_margin_resolve` | lists |

### `src/live_time.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `live_time` | `cp_live_time module` | clocks |
| `TimeContext` | `CpTimeContext` | clocks |
| `TimeContext::epoch_at_zero` | `CpTimeContext.epoch_bits` | clocks |
| `TimeContext::utc_offset` | `CpTimeContext.offset_bits` | clocks |
| `TimeContext::locale` | `CpTimeContext.locale` | clocks |
| `TimeContext::time_zone` | `CpTimeContext.time_zone` | clocks |
| `TimeContext::from_host_facts` | `cp_time_context_from_host_facts` | clocks |

### `src/motion.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `press_opacity_active` | `cp_press_opacity_active` | paint |
| `press_scale_active` | `cp_press_scale_active` | paint |
| `AnimEasing (Linear, Ease, EaseIn, EaseOut, EaseInOut, CubicBezier)` | `CpAnimEasing` | paint |
| `AnimStop` | `CpAnimStop` | paint |
| `AnimStop::offset` | `CpAnimStop.offset_bits` | paint |
| `AnimStop::easing` | `CpAnimStop.easing` | paint |
| `AnimStop::opacity` | `CpAnimStop.opacity` | paint |
| `AnimStop::translate` | `CpAnimStop.translate` | paint |
| `AnimStop::scale` | `CpAnimStop.scale` | paint |
| `AnimStop::rotate` | `CpAnimStop.rotate` | paint |
| `AnimStop::background` | `CpAnimStop.background` | paint |
| `AnimEntry` | `CpAnimEntry` | paint |
| `AnimEntry::name` | `CpAnimEntry.name` | paint |
| `AnimEntry::duration_ms` | `CpAnimEntry.duration_bits` | paint |
| `AnimEntry::delay_ms` | `CpAnimEntry.delay_bits` | paint |
| `AnimEntry::iterations` | `CpAnimEntry.iterations` | paint |
| `AnimEntry::infinite` | `CpAnimEntry.infinite` | paint |
| `AnimEntry::paused` | `CpAnimEntry.paused` | paint |
| `AnimEntry::direction` | `CpAnimEntry.direction` | paint |
| `AnimEntry::fill_mode` | `CpAnimEntry.fill_mode` | paint |
| `AnimEntry::easing` | `CpAnimEntry.easing` | paint |
| `AnimEntry::stops` | `CpAnimEntry.stops` | paint |
| `AnimList` | `CpAnimList` | paint |
| `AnimList::new` | `cp_anim_list_new` | paint |
| `AnimList::entries` | `cp_anim_list_entries` | paint |
| `AnimList::is_exit` | `cp_anim_list_is_exit` | paint |

### `src/native_tables.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `native_tables` | `cp_native_tables module` | native |
| `appkit_settings_shortcut` | `cp_native_tables_appkit_settings_shortcut` | native |
| `appkit_window_name` | `cp_native_tables_appkit_window_name` | native |
| `is_alertdialog_role` | `cp_native_tables_is_alertdialog_role` | native |
| `is_popover_command` | `cp_native_tables_is_popover_command` | native |
| `is_popover_hide_action` | `cp_native_tables_is_popover_hide_action` | native |
| `uikit_refuses_popover_root` | `cp_native_tables_uikit_refuses_popover_root` | native |
| `uikit_admits_popover_close` | `cp_native_tables_uikit_admits_popover_close` | native |
| `literal_viewport_cover` | `cp_native_tables_literal_viewport_cover` | native |
| `selection` | `cp_native_tables_selection` | native |
| `selection_for_native` | `cp_native_tables_selection_for_native` | native |
| `NativeTables` | `CpNativeTables` | native |
| `NativeTables::field` | `CpNativeTables.field` | native |
| `NativeTables::viewport` | `CpNativeTables.viewport` | native |
| `NativeTables::title` | `CpNativeTables.title` | native |
| `NativeTables::effect` | `CpNativeTables.effect` | native |
| `NativeTables::dialog` | `CpNativeTables.dialog` | native |
| `NativeTables::dialog_part` | `CpNativeTables.dialog_part` | native |
| `NativeTables::snap` | `CpNativeTables.snap` | native |
| `NativeTables::presentation` | `CpNativeTables.presentation` | native |
| `NativeTables::UIKIT_TEST` | `CP_NATIVE_TABLES_UIKIT_TEST` | native |
| `NativeTables::select` | `cp_native_tables_select` | native |
| `NativeTables::mask` | `cp_native_tables_mask` | native |
| `CommandTargets` | `CpCommandTargets` | native |
| `CommandTargets::record` | `cp_command_targets_record` | native |
| `CommandTargets::resolve` | `cp_command_targets_resolve` | native |
| `CommandTargets::is_empty` | `cp_command_targets_is_empty` | native |
| `Reader` | `cp_reader dispatch id` | native |
| `Field` | `cp_field dispatch id` | native |
| `Effect` | `cp_effect dispatch id` | native |
| `Dialog` | `cp_dialog dispatch id` | native |
| `Part` | `cp_part dispatch id` | native |
| `Snap` | `cp_snap dispatch id` | native |
| `scroll_edges` | `cp_native_tables_scroll_edges` | native |
| `is_refresh_owner` | `cp_native_tables_is_refresh_owner` | native |
| `node_binds_refreshing` | `cp_native_tables_node_binds_refreshing` | native |
| `binding_is_refreshing` | `cp_native_tables_binding_is_refreshing` | native |

### `src/paint.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `paint` | `cp_paint module` | paint |
| `PaintValue (None, Current, Pair, Origin, Fit, Index, Opacity, Role, Points, Em, Percent)` | `CpPaintValue` | paint |
| `Tint (Current, Pair, Role)` | `CpColour` | paint |
| `VectorColor (None, Current, Pair, Role)` | `CpColour` | paint |
| `ScopeColor (Auto, Inherit, Pair)` | `CpColour` | paint |
| `Palette` | `CpSpan` | paint |
| `LinearFill` | `CpLinearFill` | paint |
| `LinearFill::axis` | `CpLinearFill.axis` | paint |
| `LinearFill::corner` | `CpLinearFill.corner` | paint |
| `LinearFill::ramps` | `CpLinearFill.ramps` | paint |
| `Gradient` | `retained CpLinearFill id` | paint |
| `PaintInputs` | `CpPaintInputs` | paint |
| `PaintInputs::shadows` | `CpPaintInputs op shadows` | paint |
| `PaintInputs::owned_shadows` | `CpPaintInputs.owned_shadows` | paint |
| `PaintInputs::background` | `CpPaintInputs op background` | paint |
| `PaintInputs::gradient` | `CpPaintInputs op gradient` | paint |
| `PaintInputs::roles` | `CpPaintInputs op roles` | paint |
| `PaintInputs::borders` | `CpPaintInputs op borders` | paint |
| `PaintInputs::object_fit` | `CpPaintInputs op object_fit` | paint |
| `PaintInputs::press_haptic` | `CpPaintInputs op press_haptic` | paint |
| `PaintInputs::foreground_blur` | `CpPaintInputs op foreground_blur` | paint |
| `PaintInputs::symbol_rendering` | `CpPaintInputs op symbol_rendering` | paint |
| `PaintInputs::symbol_palette` | `CpPaintInputs op symbol_palette` | paint |
| `PaintInputs::tint` | `CpPaintInputs op tint` | paint |
| `PaintInputs::corners` | `CpPaintInputs op corners` | paint |
| `PaintInputs::placeholder` | `CpPaintInputs op placeholder` | paint |
| `PaintInputs::z_index` | `CpPaintInputs op z_index` | paint |
| `PaintInputs::opacity` | `CpPaintInputs op opacity` | paint |
| `PaintInputs::fill` | `CpPaintInputs op fill` | paint |
| `PaintInputs::stroke` | `CpPaintInputs op stroke` | paint |
| `PaintInputs::translate` | `CpPaintInputs op translate` | paint |
| `PaintInputs::translate_percent` | `CpPaintInputs op translate_percent` | paint |
| `PaintInputs::translate_z` | `CpPaintInputs op translate_z` | paint |
| `PaintInputs::scale` | `CpPaintInputs op scale` | paint |
| `PaintInputs::skip_transition` | `CpPaintInputs op skip_transition` | paint |
| `PaintInputs::scale_origin` | `CpPaintInputs op scale_origin` | paint |
| `PaintInputs::color_scheme` | `CpPaintInputs op color_scheme` | paint |
| `PaintInputs::accent_color` | `CpPaintInputs op accent_color` | paint |
| `PaintInputs::caret_color` | `CpPaintInputs op caret_color` | paint |
| `PaintInputs::glass_tint` | `CpPaintInputs op glass_tint` | paint |
| `PaintInputs::press_opacity` | `CpPaintInputs op press_opacity` | paint |
| `PaintInputs::press_opacity_to` | `CpPaintInputs op press_opacity_to` | paint |
| `PaintInputs::press_scale` | `CpPaintInputs op press_scale` | paint |
| `PaintInputs::press_background_color` | `CpPaintInputs op press_background_color` | paint |
| `PaintInputs::enter_anims` | `CpPaintInputs op enter_anims` | paint |
| `PaintInputs::owned_enter_anims` | `CpPaintInputs.owned_enter_anims` | paint |
| `PaintInputs::exit_anims` | `CpPaintInputs op exit_anims` | paint |
| `PaintInputs::owned_exit_anims` | `CpPaintInputs.owned_exit_anims` | paint |
| `PaintInputs::scroll_edge_effect` | `CpPaintInputs op scroll_edge_effect` | paint |
| `PaintInputs::scroll_edge_hidden` | `CpPaintInputs op scroll_edge_hidden` | paint |
| `PaintInputs::symbol` | `cp_paint_inputs_symbol` | paint |
| `PaintOp` | `CpPaintOp` | paint |
| `PaintOp::field` | `CpPaintOp.field` | paint |
| `PaintOp::value` | `CpPaintOp.value` | paint |
| `PaintOp::z_index` | `cp_paint_op_z_index` | paint |
| `PaintOp::opacity` | `cp_paint_op_opacity` | paint |
| `PaintOp::background` | `cp_paint_op_background` | paint |
| `PaintOp::border` | `cp_paint_op_border` | paint |
| `PaintOp::border_current` | `cp_paint_op_border_current` | paint |
| `PaintOp::fill` | `cp_paint_op_fill` | paint |
| `PaintOp::stroke` | `cp_paint_op_stroke` | paint |
| `PaintOp::role` | `cp_paint_op_role` | paint |
| `PaintOp::tint` | `cp_paint_op_tint` | paint |
| `PaintOp::symbol_rendering` | `cp_paint_op_symbol_rendering` | paint |
| `PaintOp::fit` | `cp_paint_op_fit` | paint |
| `PaintOp::points` | `cp_paint_op_points` | paint |
| `PaintOp::em` | `cp_paint_op_em` | paint |
| `PaintOp::percent` | `cp_paint_op_percent` | paint |
| `PaintOp::translate` | `cp_paint_op_translate` | paint |
| `PaintOp::translate_percent` | `cp_paint_op_translate_percent` | paint |
| `PaintOp::translate_z` | `cp_paint_op_translate_z` | paint |
| `PaintOp::transform_origin` | `cp_paint_op_transform_origin` | paint |
| `PaintOp::skip_transition` | `cp_paint_op_skip_transition` | paint |
| `PaintOp::foreground_blur` | `cp_paint_op_foreground_blur` | paint |
| `PaintOp::press_haptic` | `cp_paint_op_press_haptic` | paint |
| `PaintOp::scale` | `cp_paint_op_scale` | paint |
| `PaintOp::color_scheme` | `cp_paint_op_color_scheme` | paint |
| `PaintOp::accent_color` | `cp_paint_op_accent_color` | paint |
| `PaintOp::caret_color` | `cp_paint_op_caret_color` | paint |
| `PaintOp::glass_tint` | `cp_paint_op_glass_tint` | paint |
| `PaintOp::scroll_edge_effect` | `cp_paint_op_scroll_edge_effect` | paint |
| `PaintOp::scroll_edge_hidden` | `cp_paint_op_scroll_edge_hidden` | paint |
| `PaintOp::press_opacity` | `cp_paint_op_press_opacity` | paint |
| `PaintOp::press_opacity_to` | `cp_paint_op_press_opacity_to` | paint |
| `PaintOp::press_scale` | `cp_paint_op_press_scale` | paint |
| `PaintOp::press_background_color` | `cp_paint_op_press_background_color` | paint |
| `PaintRows` | `CpPaintRows` | paint |
| `MetricLink` | `cp_metric_link dispatch id` | paint |
| `PaintUnit` | `CpPaintUnit` | paint |
| `PaintUnit::prepare` | `CpPaintUnit.prepare` | paint |
| `FIXED` | `CP_FIXED` | paint |
| `BOUND` | `CP_BOUND` | paint |
| `fixed_with` | `cp_paint_fixed_with` | paint |
| `bound_with` | `cp_paint_bound_with` | paint |
| `dynamic_bound_with` | `cp_paint_dynamic_bound_with` | paint |
| `Reader` | `CpReader` | paint |
| `Reader::list_generation` | `cp_reader_list_generation` | paint |
| `Reader::list_total_count` | `cp_reader_list_total_count` | paint |
| `Reader::paint` | `cp_reader_paint` | paint |

### `src/paint_field.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `PaintField (Background, ObjectFit, SymbolRendering, SymbolPalette, Tint, Shadows, Gradient, ZIndex, Opacity, PressHaptic, ForegroundBlur, Fill, Stroke, Translate, TranslatePercent, TranslateZ, Scale, Transition, TransformOrigin, ColorScheme, AccentColor, CaretColor, GlassTint, ScrollEdgeEffect, PressOpacity, PressOpacityTo, PressScale, PressBackgroundColor, Animation, ExitAnimation, ScrollEdgeHidden, Border, Corner)` | `CpPaintField` | paint |
| `PaintField::supports_open_scalar` | `cp_paint_field_supports_open_scalar` | paint |
| `field` | `cp_field` | paint |

### `src/panels.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `native_bar` | `cp_native_bar` | sites |
| `tabs` | `cp_tabs` | sites |

### `src/presentation.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `presentation` | `cp_presentation module` | native |
| `Policies` | `CpSpan` | native |
| `Presentation` | `CpPresentation` | native |
| `Presentation::continuous` | `CpPresentation.continuous` | native |
| `Presentation::selection` | `CpPresentation.selection` | native |
| `Presentation::rotation` | `CpPresentation.rotation` | native |
| `Presentation::touch` | `CpPresentation.touch` | native |
| `Presentation::transitions` | `CpPresentation.transitions` | native |
| `Presentation::timing` | `CpPresentation.timing` | native |
| `Presentation::layout` | `CpPresentation.layout` | native |
| `Presentation::background` | `CpPresentation.background` | native |
| `Presentation::depth` | `CpPresentation.depth` | native |
| `Presentation::photo` | `CpPresentation.photo` | native |
| `Presentation::target` | `CpPresentation.target` | native |
| `hears_pan` | `cp_presentation_hears_pan` | native |
| `selects` | `cp_presentation_selects` | native |
| `Presentation::planar_rotation` | `cp_presentation_policy_planar_rotation` | native |
| `Presentation::styled` | `cp_presentation_styled` | native |
| `carries` | `cp_presentation_carries` | native |
| `uses_layout_motion` | `cp_presentation_uses_layout_motion` | native |
| `planar_rotation` | `cp_presentation_planar_rotation` | native |
| `invalid_handles` | `cp_presentation_invalid_handles` | native |
| `resolve` | `cp_presentation_resolve` | native |
| `scale_origin` | `cp_presentation_scale_origin` | native |
| `has_gesture` | `cp_presentation_has_gesture` | native |

### `src/queries.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `any_command` | `cp_any_command` | bytecode |
| `needs_dialogs` | `cp_needs_dialogs` | bytecode |
| `root_font_command_required` | `cp_root_font_command_required` | bytecode |
| `dialog_commands_required` | `cp_dialog_commands_required` | bytecode |
| `haptic_commands_required` | `cp_haptic_commands_required` | bytecode |
| `list_seek_required` | `cp_list_seek_required` | bytecode |
| `back_guards_required` | `cp_back_guards_required` | bytecode |
| `app_source_names` | `cp_app_source_names` | bytecode |
| `app_sources` | `cp_app_sources` | bytecode |
| `has_app_sources` | `cp_has_app_sources` | bytecode |
| `never_wakes` | `cp_never_wakes` | bytecode |
| `surface_resource_reads` | `cp_surface_resource_reads` | bytecode |

### `src/regions.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `DescriptionMargins` | `CpDescriptionMargins` | links |
| `RegionTree` | `CpRegionTree` | links |
| `RegionTree::attach` | `CpRegionTree.attach` | links |
| `RegionTree::reconcile` | `CpRegionTree.reconcile` | links |
| `RegionLinks` | `CpRegionLinks` | links |
| `RegionLinks::shape` | `CpRegionLinks.shape` | links |
| `RegionLinks::interval` | `CpRegionLinks.interval` | links |
| `RegionLinks::lower` | `CpRegionLinks.lower` | links |
| `RegionLinks::tree` | `CpRegionLinks.tree` | links |
| `RegionLinks::render` | `CpRegionLinks.render` | links |
| `RegionLinks::descriptions` | `CpRegionLinks.descriptions` | links |
| `RegionLinks::kept` | `CpRegionLinks.kept` | links |
| `RegionLinks::with_descriptions` | `cp_region_links_with_descriptions` | links |

### `src/shadows.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `ShadowColour (Fixed, Pair)` | `CpColour` | paint |
| `ShadowLayer` | `CpShadowLayer` | paint |
| `ShadowLayer::geometry` | `CpShadowLayer.geometry` | paint |
| `ShadowLayer::colour` | `CpShadowLayer.colour` | paint |
| `ShadowLayer::inset` | `CpShadowLayer.inset` | paint |
| `ShadowList` | `CpShadowList` | paint |
| `ShadowList::new` | `cp_shadow_list_new` | paint |
| `ShadowList::layers` | `cp_shadow_list_layers` | paint |

### `src/sites.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `clock_minutes` | `cp_clock_minutes` | sites |
| `ancestor_nodes` | `cp_ancestor_nodes` | sites |
| `Site` | `CpSite` | sites |
| `Site::declaration` | `CpSite.declaration` | sites |
| `Site::node_type` | `CpSite.node_type` | sites |
| `Site::control` | `CpSite.control` | sites |
| `Site::root` | `CpSite.root` | sites |
| `Site::clips` | `CpSite.clips` | sites |
| `Site::placeholder_colour` | `CpSite.placeholder_colour` | sites |
| `Site::press` | `CpSite.press` | sites |
| `Site::content_sizing` | `CpSite.content_sizing` | sites |
| `Site::section_header` | `cp_site_section_header` | sites |
| `Site::with_styles` | `cp_site_with_styles` | sites |
| `button_box` | `cp_button_box` | sites |
| `needs_clips` | `cp_needs_clips` | sites |
| `bound_overflows` | `cp_bound_overflows` | sites |
| `bound_overflow` | `cp_bound_overflow` | sites |

### `src/state.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `MAX_CLOCK` | `CP_MAX_CLOCK` | session |
| `Session` | `CpSession` | session |
| `ActionError` | `CpFault` | session |
| `Session::retained` | `cp_session_retained` | session |
| `Session::style_reader` | `cp_session_style_reader` | session |
| `Session::route` | `cp_session_route` | session |
| `Session::keeps_rows` | `cp_session_keeps_rows` | session |
| `Session::anchor_sub_arena` | `CpSession.send` 3 | session |
| `Session::anchored_sub_arena` | `CpSession.send` 4 | session |
| `Session::unanchor_sub_arena` | `CpSession.send` 5 | session |
| `Session::row_fields` | `cp_session_row_fields` | session |
| `Session::slot` | `CpSession.send` 23 for numbers, 31 for the borrowed pending view, 117 and 119 at settlement | session |
| `Session::derive` | `cp_session_derive` | session |
| `Session::role` | `cp_session_role` | session |
| `Session::journal` | `CpSession.send` 10 or 50 | session |
| `Session::open_modals` | `CpSession.send` 8 | session |
| `Session::commands` | `CpSession.send` 121 mode 0 | session |
| `Session::drain_commands` | `CpSession.send` 48 mode 0, then 121 and 122 | session |
| `Session::drain_matching_commands` | `CpSession.send` 121 for names, 48 mode 2 with predicate answers, then 121 and 122 | session |
| `Session::drain_command_overloads` | `CpSession.send` 121 for names, 48 mode 2 with predicate answers, then 121 and 122 | session |
| `Session::restore_commands` | `CpSession.send` 120 mode 0 | session |
| `Session::drain_named_commands` | `CpSession.send` 48 mode 1, then 121 and 122 | session |
| `Session::set_validate_dialog_commands` | `CpSession.send` 42 | session |
| `Session::take_did_reset` | `CpSession.send` 46 | session |
| `Session::check_guards_all_tabs` | `cp_session_check_guards_all_tabs` | session |
| `Session::guards_allow_all_tabs` | `cp_session_guards_allow_all_tabs` | session |
| `Session::set_intrinsic_size` | `cp_session_layout_step` | session |
| `Session::set_intrinsic_sizes` | `cp_session_layout_step` | session |
| `Session::set_split_geometry` | `CpSession.send` 210 through 214 and `cp_table_panes` | session |
| `Session::set_covered_headers` | `cp_session_layout_step` | session |
| `Session::close_modal` | `CpSession.send` 7 | session |
| `Session::observed_views` | `CpSession.send` 217 with the core names provider | session |
| `Session::target` | `CpSession.send` 217 with the core names provider | session |
| `Session::for_each_test_identifier` | `CpSession.send` 217 with the core names provider | session |
| `Session::handler` | `cp_session_handler` | session |
| `Session::handler_row` | `cp_session_site mode 3 and cp_session_handler` | session |
| `Session::node_site` | `cp_session_site mode 0` | session |
| `Session::dispatch` | `cp_session_event_step`, `cp_session_payload` and `cp_session_forward` with typed evaluator loans | session |
| `Session::dispatch_at` | `cp_session_event_step`, `cp_session_payload` and `cp_session_forward` with typed evaluator loans | session |
| `Session::dispatch_at_args` | `cp_session_event_step`, `cp_session_payload` and `cp_session_forward` with typed evaluator loans | session |
| `Session::dispatch_control_event` | `cp_session_event_step`, `cp_session_payload` and `cp_session_forward` with typed evaluator loans | session |
| `Session::dispatch_reorder_drop` | `cp_session_event_step`, `cp_session_payload` and `cp_session_forward` with typed evaluator loans | session |
| `Session::now` | `CpSession.send` 1 | session |
| `Session::set_change_key` | `CpSession.send` 36 | session |
| `Session::reschedule_live_due` | `CpSession.send` 53 and `cp_reschedule_live` | session |
| `Session::advance` | `CpSession.send` 2 | session |
| `Session::set_route` | `cp_session_set_route` | session |

### `src/state/actions.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Session::action` | cp_session_invoke and cp_session_invoke_reply for the writer, `CpSession.send` 24 for numeric bodies, cp_session_scalars and cp_session_values for mounted actions, 113–115 for active sites, cp_session_sends and cp_session_send_reply for staged sends, cp_session_hook_mode for marker loans and snapshot width, cp_session_write_action for scope and hook intent publication | session |

### `src/state/boot.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `boot_selected` | `cp_boot_selected` | session |
| `boot_product` | `cp_boot_product` | session |
| `boot_linked` | `cp_boot_linked` | session |
| `Admitted` | `CpAdmitted` | session |
| `Admitted::new` | `cp_admitted_new` | session |
| `Admitted::plan` | `cp_admitted_plan` | session |
| `Admitted::used` | `cp_admitted_used` | session |
| `Admitted::boot` | `cp_admitted_boot` | session |
| `Admitted::boot_with_facts` | `cp_admitted_boot_with_facts` | session |
| `Admitted::boot_with_options` | `cp_admitted_boot_with_options` | session |
| `Admitted::boot_with_kept` | `cp_admitted_boot_with_kept` | session |

### `src/state/columns.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Session::relink_columns` | `cp_session_relink_columns` | styles |

### `src/state/data.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Delivered` | `CpDelivered` | data |
| `Delivered::answer_committed` | `CpDelivered.answer_committed` | data |
| `Delivered::writes` | `CpDelivered.writes` | data |
| `Delivered::refused` | `CpDelivered.refused` | data |
| `Session::retained_work` | `cp_session_retained_work` | data |
| `Session::member_work` | `cp_session_member_work` | data |
| `Session::member_call_write` | `cp_session_member_call_write` | data |
| `Session::resource_asked` | `cp_session_resource_asked` | data |
| `Session::work_state` | `cp_session_work_state` | data |
| `Session::take_calls` | `cp_session_take_calls` | data |
| `Session::take_http` | `cp_session_take_http` | data |
| `Session::work_target` | `cp_session_work_target` | data |
| `Session::work_source` | `cp_session_work_source` | data |
| `Session::is_http` | `cp_session_is_http` | data |
| `Session::take_cancelled` | `cp_session_take_cancelled` | data |
| `Session::is_resource_current` | `cp_session_is_resource_current` | data |
| `Session::work_events` | `cp_session_work_events` | data |
| `Session::call_type` | `cp_session_call_type` | data |
| `Session::call_page_budget` | `cp_session_call_page_budget` | data |
| `Session::queued` | `cp_session_queued` | data |
| `Session::settle_answer` | `cp_session_settle_answer` | data |
| `Session::deliver_at` | `cp_session_deliver_at` | data |
| `Session::deliver_answer_at` | `cp_session_deliver_answer_at` | data |
| `Session::deliver_answer_unlanded` | `cp_session_deliver_answer_unlanded` | data |
| `Session::settle_work` | `cp_session_settle_work` | data |
| `Session::publish_module_value` | `cp_session_publish_module_value` | data |
| `Session::resource_value` | `cp_session_resource_value` | data |
| `Session::due` | `cp_session_due` | data |
| `Session::visit_due` | `cp_session_visit_due` | data |
| `Session::visit_due_bounded` | `cp_session_visit_due_bounded` | data |
| `Session::defer_due_mutation` | `cp_session_defer_due_mutation` | data |
| `Session::queue_stall_basis` | `cp_session_queue_stall_basis` | data |
| `Session::run_due` | `cp_session_run_due` | data |
| `Session::run_due_at` | `cp_session_run_due_at` | data |
| `Session::take_work_events` | `cp_session_take_work_events` | data |

### `src/state/delivered.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `DELIVERED` | `CP_DELIVERED` | data |
| `delivered_regions` | `cp_delivered_regions` | data |
| `delivers` | `cp_delivers` | data |
| `DeliveredRegion` | `CpDeliveredRegion` | data |
| `delivered_interval` | `cp_delivered_interval` | data |
| `delivering` | `cp_delivering` | data |
| `delivered_rows` | `cp_delivered_rows` | data |
| `delivered_tabs` | `cp_delivered_tabs` | data |
| `Door::conforms` | `cp_door_conforms` | data |
| `Session::decode_http` | `cp_session_decode_http` | data |
| `Session::http_answer` | `cp_session_http_answer` | data |

### `src/state/guards.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `TabGuardVerdict (Allow, Hold, Redirect)` | `CpTabGuardVerdict` | data |

### `src/state/hooks.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `hooks` | `cp_hooks module` | session |
| `RootSettings` | `cp_root_settings dispatch` | session |
| `RootSettings::load` | `cp_root_settings_load` | session |
| `RootSettings::save` | `cp_root_settings_save` | session |
| `Admitted::set_root_settings` | `cp_admitted_set_root_settings` | session |
| `ActionHook` | `cp_action_hook dispatch` | session |
| `ActionHook::markers` | `cp_action_hook_markers` | session |
| `ActionHook::eval_marked` | `cp_session_overrides` for the pending snapshot, CpSession.send 180 for the body, host callback for evaluation | session |
| `ActionHook::commit_concluded` | `cp_action_hook_commit_concluded` | session |
| `Session::open_modal` | `CpSession.send` 6 | session |
| `Session::set_action_hook` | `cp_session_set_action_hook` | session |
| `Session::needs_geometry` | `CpSession.send` 15 | session |
| `Session::set_geometry_frames` | `CpSession.send` 27, read with 28 | session |
| `Session::enable_accounts` | `cp_session_enable_accounts` | session |
| `Session::account_seal` | `cp_session_account_seal` | session |
| `Session::write_slots` | `CpSession.send` 22 for numbers | session |
| `Session::set_slots_direct` | `CpSession.send` 21 for dense numbers, 116 and 118 for sparse primitives and pooled values | session |
| `Session::push_log` | `CpSession.send` 9 | session |
| `Session::journal_lines` | `CpSession.send` 10 or 50 | session |
| `Session::site_of` | `cp_session_site mode 1` | session |
| `Session::armed_timers` | `cp_session_armed` | session |
| `Session::is_live_slot` | `cp_session_site mode 2` | session |
| `Session::slot_by_name` | `CpSession.send op 33 on slots` | session |
| `Session::derive_by_name` | `CpSession.send op 33 on derives` | session |
| `Session::resource_asked_by_name` | `cp_session_named` (partial) | session |
| `Session::resource_by_name` | `cp_session_named` (partial) | session |
| `Session::resource_settled_value` | `cp_session_named` and `cp_session_resource_visible` (partial) | session |
| `Session::resource_tail` | `cp_session_named` (partial) | session |
| `Session::resource_snapshot` | `cp_session_named` and `cp_session_failure_target` (partial) | session |
| `Session::mutation_snapshot` | `cp_session_named` (partial) | session |
| `Session::last_write_pc` | `CpSession.send` 23 on numeric roots or 40 on mounted graphs | session |
| `Session::clear_last_write_pcs` | `CpSession.send` 41 | session |
| `Session::failed_resources` | `cp_session_failure_target` (partial) | session |
| `Session::evaluate_canvas_surfaces` | `cp_session_evaluate_canvas_surfaces` | session |
| `Session::replace_design_plan` | `cp_session_replace_design_plan` | session |
| `Session::failure_read_target` | `cp_session_failure_read_target` | session |
| `Session::canonical_encode` | `CpSession.send` 58–63 for clock, slots, routes, graph cells, modals, timers and scene traversal | session |
| `CanonicalPlanOptions` | `CpCanonicalPlanOptions` | session |
| `CanonicalPlanOptions::include_raw_epoch_seed` | `CpCanonicalPlanOptions.include_raw_epoch_seed` | session |
| `CanonicalPlanOptions::omit_first_slot_seed` | `CpCanonicalPlanOptions.omit_first_slot_seed` | session |
| `CanonicalPlanOptions::omit_cached_resources_seed` | `CpCanonicalPlanOptions.omit_cached_resources_seed` | session |
| `CanonicalPlanOptions::force_opaque_seed` | `CpCanonicalPlanOptions.force_opaque_seed` | session |
| `CanonicalPlanOptions::quadratic_rescan_seed` | `CpCanonicalPlanOptions.quadratic_rescan_seed` | session |

### `src/state/list.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Session::shown_target` | `cp_session_shown_target` | windows |

### `src/state/list/feedback.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `WindowFeedback` | `CpWindowFeedback` | windows |
| `WindowFeedback::offset` | `CpWindowFeedback.offset_bits` | windows |
| `WindowFeedback::maximum` | `CpWindowFeedback.maximum_bits` | windows |
| `WindowFeedback::measured` | `CpWindowFeedback.measured` | windows |
| `WindowFeedback::reached_start` | `CpWindowFeedback.reached_start` | windows |
| `WindowFeedback::reached` | `CpWindowFeedback.reached` | windows |
| `Session::list_reorder_has_key` | `cp_session_list_reorder_has_key` | windows |
| `Session::list_reorder_next_key` | `cp_session_list_reorder_next_key` | windows |
| `Session::list_remember_reorder_drop` | `cp_session_list_remember_reorder_drop` | windows |
| `Session::virtualized_list_slots` | `cp_session_virtualized_list_slots` | windows |
| `Session::list_total_count` | `cp_session_list_total_count` | windows |
| `Session::list_placement` | `cp_session_list_placement` | windows |
| `Session::seek_window_by_id` | `cp_session_seek_window_by_id` | windows |
| `Session::reveal_row` | `cp_session_reveal_row` | windows |
| `Session::unmeasured_window_offset` | `cp_session_unmeasured_window_offset` | windows |
| `Session::first_visible_row` | `cp_session_first_visible_row` | windows |
| `Session::window_position` | `cp_session_window_position` | windows |
| `Session::observe_native_offset` | `cp_session_observe_native_offset` | windows |
| `Session::observed_window_position` | `cp_session_observed_window_position` | windows |
| `Session::window_remeasures` | `cp_session_window_remeasures` | windows |
| `Session::window_quiet_interval` | `cp_session_window_quiet_interval` | windows |
| `Session::rearm_window_start` | `cp_session_rearm_window_start` | windows |
| `Session::rearm_window_end` | `cp_session_rearm_window_end` | windows |
| `Session::report_window` | `cp_session_report_window` | windows |
| `Session::measure_window` | `cp_session_measure_window` | windows |

### `src/state/root_font.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Session::root_font_preference` | `cp_session_root_font_preference` | styles |

### `src/state/rows.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Patch::live` | `CpPatch.live` | rows |
| `Program::links` | `CpProgram.links` | rows |
| `Program::program` | `CpProgram.program` | rows |
| `Program::member_questions` | `CpProgram.member_questions` | rows |
| `Program::page_append` | `CpProgram.page_append` | rows |
| `Program::theme` | `CpProgram.theme` | rows |
| `Program::positions` | `CpProgram.positions` | rows |
| `Program::publish` | `CpProgram.publish` | rows |
| `Program::hook` | `CpProgram.hook` | rows |
| `Program::enclosing` | `CpProgram.enclosing` | rows |
| `Fns::whole` | `CpFns.whole` | rows |
| `Fns::placed` | `CpFns.placed` | rows |
| `Fns::turn` | `CpFns.turn` | rows |
| `Fns::install` | `CpFns.install` | rows |
| `Fns::reads_any` | `CpFns.reads_any` | rows |
| `Fns::reads_index` | `CpFns.reads_index` | rows |
| `Fns::describe` | `CpFns.describe` | rows |
| `Program::whole` | `cp_program_whole` | rows |
| `Rows::placed` | `cp_rows_placed` | rows |
| `Rows::reads_any` | `cp_rows_reads_any` | rows |
| `Rows::turn` | `cp_rows_turn` | rows |
| `Rows::charge_and_limit` | `cp_rows_charge_and_limit` | rows |
| `Rows::nested_placed` | `cp_rows_nested_placed` | rows |
| `Rows::seed_copy_live` | `cp_rows_seed_copy_live` | rows |
| `Rows::seed_eager` | `cp_rows_seed_eager` | rows |
| `Rows::seed_reader` | `cp_rows_seed_reader` | rows |
| `Rows::seed_stage_late` | `cp_rows_seed_stage_late` | rows |

### `src/state/rows/install.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Rows::install` | `cp_rows_install` | rows |

### `src/state/rows/readers.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Readers::ids` | `cp_readers_ids` | rows |
| `Readers::contains` | `cp_readers_contains` | rows |
| `Readers::count` | `cp_readers_count` | rows |
| `Readers::cells` | `cp_readers_cells` | rows |
| `Readers::change` | `cp_readers_change` | rows |
| `Readers::add` | `cp_readers_add` | rows |

### `src/state/rows/runs.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `RunPatch::runs` | `CpRunPatch.runs` | rows |
| `RunPatch::len` | `CpRunPatch.length` | rows |
| `RunPatch::inserted` | `CpRunPatch.inserted` | rows |

### `src/state/selection.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `direct` | `cp_direct` | admission |
| `needs_session` | `cp_needs_session` | admission |

### `src/state/splits.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `exact_core::layout_seam::OwnerBlock` | `core / OwnerBlock` | styles |
| `Session::has_content_owner` | `cp_session_has_content_owner` | styles |
| `Session::update_owner` | `cp_session_update_owner` | styles |
| `Session::local_safe_area` | `cp_session_local_safe_area` | styles |
| `Session::port_observation` | `cp_session_port_observation` | styles |

### `src/state/terminal_reload.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `TerminalCarry` | `CpTerminalCarry` | data |
| `TerminalCarry::old_plan` | `CpTerminalCarry.old_plan` | data |
| `TerminalCarry::root_slots` | `CpTerminalCarry.root_slots` | data |
| `TerminalCarry::open_modals` | `CpTerminalCarry.open_modals` | data |
| `TerminalCarry::settled_resources` | `CpTerminalCarry.settled_resources` | data |
| `TerminalCarry::surface` | `CpTerminalCarry.surface` | data |
| `CarryReport` | `CpCarryReport` | data |
| `CarryReport::carried_slots` | `CpCarryReport.carried_slots` | data |
| `CarryReport::reset_slots` | `CpCarryReport.reset_slots` | data |
| `CarryReport::carried_resources` | `CpCarryReport.carried_resources` | data |
| `CarryReport::route_reset` | `CpCarryReport.route_reset` | data |
| `CarrySeed::carry` | `CpCarrySeed.carry` | data |
| `CarrySeed::boot_inits` | `CpCarrySeed.boot_inits` | data |
| `CarrySeed::report` | `CpCarrySeed.report` | data |
| `types_compatible` | `cp_types_compatible` | data |
| `Session::snapshot_root_slot_inits` | `cp_session_snapshot_root_slot_inits` | data |
| `Session::extract_terminal_carry` | `cp_session_extract_terminal_carry` | data |
| `Session::queued_terminal_work_count` | `cp_session_queued_terminal_work_count` | data |
| `Session::drain_live_tickets` | `cp_session_drain_live_tickets` | data |
| `Admitted::boot_terminal_with_carry` | `cp_admitted_boot_terminal_with_carry` | data |

### `src/state/turns.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Session::take_layout_retirement` | `cp_session_take_layout_retirement` | session |
| `Session::limits` | `cp_session_limits` | session |
| `Session::core` | `cp_session_core` | session |
| `Session::set_native_button_sizing` | `cp_session_set_native_button_sizing` | session |
| `Session::set_layout_env_revision` | `cp_session_set_layout_env_revision` | session |
| `Session::resize_roots` | `cp_session_resize_roots` | session |
| `Session::set_modal_container_bounds` | `CpSession.send` 198 through 202 and `cp_session_bound_reply` | session |
| `Session::resize_session` | `cp_session_points`, `cp_session_resize_reply`, `cp_session_resize_geometry`, `cp_session_resize_edit`, `cp_session_resize`, `cp_session_resize_path` and `CpSession.send` 213 and 214 | session |
| `Session::resize_sample` | `cp_session_resize_geometry`, `cp_session_resize_edit`, `cp_session_resize`, `cp_session_resize_path` and `CpSession.send` 213 and 214 | session |
| `Session::resize_sample_using` | `cp_session_resize_geometry`, `cp_session_resize_edit`, `cp_session_resize`, `cp_session_resize_path` and `CpSession.send` 213 and 214 | session |
| `Session::resize_env_sample` | `cp_session_resize_geometry`, `cp_session_resize_edit`, `cp_session_resize`, `cp_session_resize_path` and `CpSession.send` 213 and 214 | session |
| `Session::update_terminal_surface` | `cp_session_host_change` | session |
| `Session::refresh_terminal_sources` | `cp_session_host_change` | session |
| `Session::host_facts` | `cp_session_host_change` | session |
| `Session::set_window_page` | `cp_session_host_change` | session |
| `Session::update_host_facts` | `cp_session_host_change` | session |
| `Session::set_time_context` | `cp_session_time_open` and `cp_session_time_reply` | session |
| `Session::taken` | `cp_session_taken` | session |
| `Session::settle_receipt` | `cp_session_settle_receipt` | session |
| `Session::reader` | `cp_session_reader` | session |
| `Session::take_revision` | `cp_session_take_revision` | session |
| `Session::acknowledge` | `cp_session_acknowledge` | session |
| `Session::release_records` | `cp_session_release_records` | session |
| `Session::forget_outcomes` | `cp_session_forget_outcomes` | session |
| `Session::remeasure_text` | `cp_session_remeasure_text` | session |

### `src/style_selection.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `style_operand` | `cp_style_operand` | display |
| `unread_style` | `cp_unread_style` | display |
| `unread_rows` | `cp_unread_rows` | display |
| `unsupported_blocks` | `cp_unsupported_blocks` | display |
| `plain_text_style` | `cp_plain_text_style` | display |
| `selection_binding` | `cp_selection_binding` | display |
| `uses_text_selection` | `cp_uses_text_selection` | display |
| `uses_selection_group` | `cp_uses_selection_group` | display |
| `selectable_group` | `cp_selectable_group` | display |
| `selectable_text` | `cp_selectable_text` | display |
| `suppress_focus_ring` | `cp_suppress_focus_ring` | display |
| `grid_guard_in_scope` | `cp_grid_guard_in_scope` | display |
| `grid_style_links` | `cp_grid_style_links` | display |
| `grid_templates` | `cp_grid_templates` | display |
| `grid_template_id` | `cp_grid_template_id` | display |
| `grid_column_count` | `cp_grid_column_count` | display |
| `measures_typography` | `cp_measures_typography` | display |
| `needs_offset_bases` | `cp_needs_offset_bases` | display |
| `OffsetLink` | `CpOffsetLink` | display |
| `OFFSET_BASES` | `CP_OFFSET_BASES` | display |
| `needs_paint_order` | `cp_needs_paint_order` | display |
| `POSITIONED_VIEWPORT_GEOMETRY` | `CP_POSITIONED_VIEWPORT_GEOMETRY` | display |

### `src/tabs.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `TAB_REGIONS` | `CP_TAB_REGIONS` | tabs |
| `tab_regions_with` | `cp_tab_regions_with` | tabs |
| `tab_regions_without_windows` | `cp_tab_regions_without_windows` | tabs |
| `tab_panels` | `cp_tab_panels` | tabs |

### `src/tabs/windows.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `WindowSelection::program` | `CpWindowSelection.program` | tabs |
| `WindowSelection::plan` | `CpWindowSelection.plan` | tabs |
| `WindowSelection::windows` | `CpWindowSelection.windows` | tabs |
| `WindowSelection::kept` | `CpWindowSelection.kept` | tabs |
| `WindowSelection::patch` | `CpWindowSelection.patch` | tabs |
| `WindowSelection::outer` | `CpWindowSelection.outer` | tabs |

### `src/tags.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `needs_conditional_descriptions` | `cp_needs_conditional_descriptions` | sites |

### `src/theme.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `colour` | `cp_colour` | styles |
| `family` | `cp_family` | styles |
| `fixed_scalar` | `cp_fixed_scalar` | styles |
| `fixed_literal` | `cp_fixed_literal` | styles |
| `themed` | `cp_themed` | styles |
| `rows` | `cp_rows` | styles |
| `any_token` | `cp_any_token` | styles |
| `themed_full` | `cp_themed_full` | styles |
| `rows_full` | `cp_rows_full` | styles |
| `FULL_THEME` | `CP_FULL_THEME` | styles |

### `src/tier2.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `Tier2Promotion` | `CpTier2Promotion` | display |
| `Tier2Promotion::node` | `CpTier2Promotion.node` | display |
| `Tier2Promotion::property` | `CpTier2Promotion.property` | display |
| `Tier2Promotion::reason` | `CpTier2Promotion.reason` | display |
| `tier2_text_promotions` | `cp_tier2_text_promotions` | display |
| `needs_tier2_text` | `cp_needs_tier2_text` | display |
| `tier2_carried_style` | `cp_tier2_carried_style` | display |
| `format_tier2_promotion_diagnostic` | `cp_format_tier2_promotion_diagnostic` | display |

### `src/translate.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `linked_literal` | `cp_linked_literal` | styles |
| `linked_declaration` | `cp_linked_declaration` | styles |
| `names_text_style` | `cp_names_text_style` | styles |
| `mount_order` | `cp_mount_order` | styles |

### `src/visibility.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `visibility` | `cp_visibility module` | sites |
| `selected` | `cp_visibility_selected` | sites |
| `declaration` | `cp_visibility_declaration` | sites |
| `at` | `cp_visibility_at` | sites |
| `carried` | `cp_visibility_carried` | sites |
| `hidden_label` | `cp_visibility_hidden_label` | sites |

### `src/vocab.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `vocab` | `cp_vocab module` | catalogue |
| `exact_schema::material` | `schema / material` | catalogue |
| `exact_schema::metrics::Column` | `schema / Column` | catalogue |
| `exact_schema::metrics::column_index` | `schema / column_index` | catalogue |
| `exact_schema::MATERIALS` | `schema / MATERIALS` | catalogue |
| `exact_schema::NodeType` | `schema / NodeType` | catalogue |
| `exact_schema::Overflow` | `schema / Overflow` | catalogue |
| `exact_schema::PropId` | `schema / PropId` | catalogue |
| `exact_schema::ScrollEdgeEffect` | `schema / ScrollEdgeEffect` | catalogue |
| `exact_schema::StyleId` | `schema / StyleId` | catalogue |
| `exact_schema::WhiteSpace` | `schema / WhiteSpace` | catalogue |
| `list_row_inset` | `cp_list_row_inset` | catalogue |
| `f64_fract_is_zero` | `cp_f64_fract_is_zero` | catalogue |

