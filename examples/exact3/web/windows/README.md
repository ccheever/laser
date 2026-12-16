# Web list windows

This is the windows group of exact-static-web. The table specifies the
intended interface. See coverage.csv for implemented portions and evidence.
All function names below take the prefix `web_`. Each call borrows
read-only plan facts and publishes to its caller only on success. A
writer returns its byte count or a negative refusal per PLAN.md. The
caller retains and releases the destination. Window, selection, drag and
pointer tables belong to one plan generation. Census owns publication
of diagnostic deltas. No row stores a Rust borrow.

| Rust item in scope | K counterpart | Owner |
|---|---|---|
| list_window::Window (pitch, port, document, measured, pins, end, start, scroll, fragments, edge_margin, lazy, recycle, item_only_key, row_root) | WebWindow and WebWindowItems with raw f64 payloads, WebWindowsEntry | windows, cached by facts |
| Window::cold_count, row_fields | window_cold_count, window_row_fields | projection takes count and field bytes |
| pitch, enabled, contains_region, owns_intersection, contains_node | window_store, window_publish, window_find, window_chain, window_index, window_root, window_walk, window_literal, window_pitch, window_summary bit 0, window_contains with three policies | windows reads indexed ancestry |
| lazy_parent and lazy::lazy_parent | window_lazy_parent | windows filters cached parent |
| kept_ports, containment, unwindowed_reach | window_kept_ports, window_summary bits 1 and 2 | windows reduces live plan facts |
| Selection (reach, measured_reach, measured_end, scroll, fragments, patch_items, edge_margin, margin, lazy, page_items_indexed, recycle) | WebWindowSelection and WebWindowRuntime, margin payload | census owns accumulated selection |
| Selection::include, include_lazy, merge_from, estimated, enabled | list_window_select, window_include_lazy, window_merge, window_estimated, window_selection_enabled | windows computes selection deltas |
| route_restore, runtime | window_route_restore, window_runtime | windows assembles JS, history takes restore bytes |
| lazy::classify, parts, LazyParts (recycle_selection, close_scopes, discover_open, discover_close, slot_scope_drop, clear_stub, leave_slot, enter_slot, pool_drain, drop_node_scope, patch_runtime, slot_item, lazy_runtime) | window_lazy_node, window_lazy_policy, window_classify and inline lazy fragments of window_runtime | windows owns eligibility and JS |
| reach::EdgeMargin::{Uniform, StartOnly}, default, parse, start_only, uniform, nonzero, expressions | WebWindowsMargin and margin_default, margin_parse, margin_start_only, margin_uniform, margin_nonzero, windows_expression (inline in reach_runtime) | windows owns lengths and unit flags |
| reach::enabled, admit, runtime | reach_enabled, reach_admit, reach_runtime | windows emits refusal and edge helper |
| grouped::{LIST, ROW, SYMBOL}, selected, neutral | WEB_WINDOWS_LIST, WEB_WINDOWS_ROW, WEB_WINDOWS_SYMBOL, grouped_selected, grouped_intern, grouped_neutral, grouped_compact | windows drafts neutral bindings, code and remaps |
| grouped::symbol_mark, row, document_sheet | grouped_symbol_mark, grouped_row, grouped_emit | windows owns marked attributes and sheet |
| grouped::PointerChecks, pointer_checks, admit | WebWindowsGuard, grouped_sites, grouped_media, grouped_pointer_checks, grouped_admit | K assembles ordered sites and checks guard regions and media subjects |
| height_drag::{HeightDrags, Checked}, releases, admit, selected, attributes | WebWindowsWord, WebWindowsTarget, height_words, height_releases, height_resolve, height_schedule, height_target, height_drag_read, height_selection, height_attributes | K ranks strings and schedules targets. The plan holds numeric buffers |
| HeightDrags::choice_declaration, style, script, transition_css | height_match, height_find_choice, height_choice_declaration, height_style, height_script, transition_css | windows writes declarations and spring script, facts owns transition use |

Run `./check.sh` with the port environment and RUST_TREE pointing at
the pinned Exact3 checkout. Use `./check.sh bench` for paired samples.
The named baseline is cold projection count for fixed, measured and
document windows, comparing equal result sums over the same repeated
inputs with optimized native builds. Record elapsed nanoseconds and
process peak RSS, with no speed threshold.

## Running the checks

Keep the sibling active, facts, resources, shared and sources directories
and the web types file beside windows. Archive verification also reads the
Laser source crates used by the Pilot probe.
Use the environment in the web README. Set RUST_TREE to the Exact3
checkout, CARGO_TARGET_DIR to a disposable build directory, LASER and
LASER_LEAN_CHECK to the pinned tools and LASER_CACHE_DIR to scratch.
The replay requires the version 2 test report and checks every named entry.
The evidence uses K_PIN, EXACT3_PIN and the selected rustc. Run here.

| Command | Work |
|---|---|
| `./check.sh` | Stock fixture controls and accepted height publications, K checks, per-file mutation archive verification, isolated linked web and dependent suites. Writes evidence.json and rejects changes to the stock failure sets, incomplete batches and missing dispatch. Raw suite exits remain visible. |
| `./check.sh k` | Native and wasm release builds with Lean, execution, comparison with Rust, three-engine replay, per-binding early returns and hand seeds. Verifies the recorded mutation inputs and results. |
| `./check.sh build` | Build both K targets from committed sources without Exact3. |
| `./check.sh replay` | Just the three-engine replay with the checked-in data and shared types. Does not need an Exact3 checkout. |
| `./check.sh controls` | Stock grouped and height publications, keyed-stack construction, browser parser, three list declaration controls, the route split measurement and the painted pixel test. Captures the stock failures. |
| `./check.sh record` | Regenerate the vectors from Rust, including the grouped publisher. Review diffs before adopting them. |
| `bash oracle/mutate.sh` | Refresh mutation evidence for changed files named on the command line. Without names it sweeps all implementations. Each copy must pass unchanged first. |
| `./check.sh bench` | Rebuild both release libraries and collect seven raw pairs for cold_count. |

The large Cargo suite runs six test targets per batch plus separate
library and documentation runs. A runner releases the test executables
under the disposable Cargo target after execution. The slot for a
previous run's published fixtures is never reused. Linux tests inherit
the lead's offline socket restriction. A complete suite run can be
slow on a shared host. The focused tests overlap with the full run.

## Boundaries

* Reach uses the plan's wire IDs. The adapter borrows text and converts
  the two edge units, IEEE payloads and option tag. K parses, admits
  and generates the helper. Static JS fragments are in K source.
  Fields over 64 KiB travel in chunks. K retains decimal position, 800
  significant digits and a sticky digit across calls. The differential
  feeds both parse paths identical bytes. Margin parsing rejects NaN,
  compares signed zeros by bits and keeps the sign of underflow to zero.
  Numeric membership tests compare NaN by Rust equality semantics.
* The four plan consumers import the lead's shared/plan_view.lsrk.
  The overlay links shared/adapter/plan_view.rs by path. Each query
  borrows columns for the duration of the call. The plan retains window
  and drag results. No Rust reference is stored in a K row.
* view.lsrk constructs the window links and child index, decodes
  literal and derived bindings, classifies style tags, remaps route
  events and looks up action parameters. lazy_view.lsrk reads the same
  columns for arm ancestry, event and property checks. It requests
  projections from the plan group through the sources peer. Navigation
  uses the resources group’s K shell walk. Rust supplies CSS point
  conversions, slot owner rows, route selection, component and baked
  facts. The active group’s K walk
  follows derives and resource inputs for the depth and capture checks.
* cards.lsrk resolves grouped ownership, literal sources, card guards
  and list styles, orders children, selects arms and emits a program
  for the K adjacency check. K also interns strings, compacts ranges,
  remaps bindings and writes the sheet. The adapter supplies scoped
  expression values and projection results, installs plan changes
  and sends refusals to census.
* drag_view.lsrk checks baked paths and handler and property rows.
  It resolves ancestor names by UTF-8 rank and schedules each target.
  K parses motion, compares choices, checks properties and springs
  and emits JS, curves and CSS. Rust supplies finite expression
  values, projection names, easing text and ranged diagnostics.
* No structure passed to K contains a Rust pointer. The owner discards
  drafts on failure. Byte writers return -1 for a short buffer. Other
  negative statuses are specific to the API, including malformed spans
  and refusal. A release window draft can be larger than its compacted
  script. Its caller retries with a larger buffer.

The six size-only growth probes use the input expressions and assertions
from the Rust test and the limits in web/ratchets. The K comparator in
oracle/ratchets.lsrk only runs during testing. The wasm check also
measures the emitted helper with Node Brotli. The original cost test
uses the Rust Brotli crate on the linked web publication.

The adapter and harness are excluded from coverage. At this revision
oracle/adapter contains 1,653 lines including the staging script.
The other Rust, Python, JS and shell files under oracle total 3,279
lines, excluding K tests, captured output, vectors and generated bindings.
The overlay is deliberately partial. No file claims rung 3.

The Update 6 overlay substitutes a typed destination for the single
list_windows field in the disposable plan copy. K owns the ordered
entries, insertion validation, mixed flags, lookup and ancestry. The
host supplies the plan lifetime and converts returned entries to the
existing Rust Window interface. The test-only accessors read that
same prefix. No Rust test body changes. The repro directory contains
small K witnesses for missing inputs. The replay appends them to the
production module so they see the same private helpers.
