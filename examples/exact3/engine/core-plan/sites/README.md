# Static sites in exact-core-plan

The sites group owns the four files below. The table defines the target
interface. See coverage.csv for what is implemented and evidence.json for
the last check. [The audit response](AUDIT-RESPONSE.md) maps each finding to a test. Public names in the K column have the prefix `cp_`.

| Rust module and item | K name after cp_ | State and lifetime |
|---|---|---|
| sites::clock_minutes | clock_minutes | Borrow canonical text, return minutes or 0xffffffff |
| sites::ancestor_nodes | ancestor_nodes | K owns traversal, visited sets, stack and ordered output in a temporary loan |
| sites::Site | CpSite (shared type, no function prefix) | Site builder initializes declaration, node_type, control, root, clips, placeholder_colour, press and content_sizing. Session retains published rows and colour pairs |
| Site::section_header | site_section_header | Reads enclosing list and section facts |
| Site::with_styles | site_with_styles | Stages a site with synchronous clip and style completions |
| Site::control | site_control | Returns a borrowed plan string id |
| sites::button_box | button_box | Reads last href writer |
| sites::needs_clips | needs_clips | Reads node type and bindings |
| sites::bound_overflow | bound_overflow | Reads literal scan result and horizontal axis |
| sites::bound_overflows | bound_overflows | K builds a binding bitmap and list flag for admission |
| tags::needs_conditional_descriptions | needs_conditional_descriptions | Reads the region forest and literal tag facts |
| visibility::selected | visibility_selected | Borrows census keys |
| visibility::declaration | visibility_declaration | Borrows binding kind and id |
| visibility::at | visibility_at | Reads node binding span |
| visibility::carried | visibility_carried | Checks the binding and independent label together |
| visibility::hidden_label | hidden_label | Walks parents and regions, borrows handler and expression facts |
| panels::native_bar | native_bar | Reads every binding including unreferenced rows |
| panels::tabs | tabs | Reads route flags |

The plan owner keeps the decoded tables and strings live during each
call. K computes site fields from the projected tables. No borrowed view escapes. Scratch may
be dropped on refusal or trap. Only a successful result can enter the
session. The caller implements other groups' links and core turn effects.
The oracle and compatibility adapter are scaffolding.

The named baseline is parsing mixed canonical and invalid clock text.
Compare checksums on alternating optimized Rust and K runs, reporting
raw elapsed ns and memory. No shipping decision follows from this sample.

## Build and evidence

Run `./build.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and
LASER_CACHE_DIR set. It imports the shared CpSite record by name and
builds the library and generated bindings under CARGO_TARGET_DIR/sites.
It needs no Rust sources. The oracle reads RUST_TREE or falls back to EXACT3_BASE. Set it to the
pinned Exact3 checkout with its pinned Rust toolchain on PATH.

* `./check.sh quick` exercises the K targets, the committed sample and
  the clock reference. It leaves the full evidence untouched.
* `./check.sh` first runs `python3 -B oracle/seeded.py` for the
  independent audit edits and their combined library. The separate
  [audit log](oracle/seeded.json) includes the compiler and test hashes.
  The main gate runs the repository checks, copies the Rust tree to
  scratch, runs the stock packages, builds the observer with harvesting
  disabled, runs the test binaries with harvesting enabled, replaces
  all four Rust modules for
  the integration run, checks the census and per-test outcomes, mutates
  all eight K files with 24 samples apiece and compares every harvested
  reply in native K. The check compares the vendored base text against
  the published snapshots and requires the newest match.
  Cargo uses offline locked builds and omits test debug symbols
  to limit disk use. Test assertions and overflow checks stay enabled. A failing upstream test still makes
  the command fail. Logs, candidate censuses and full traces stay in
  scratch. The main gate writes evidence.json even on failure. Set
  K_PIN or LASER_PIN to the compiler commit. EXACT3_PIN supplies the
  Rust commit for a source tree without Git metadata. The gate uses
  Python 3, Node, npm, kmutate, rustc and Cargo from PATH.
* To reproduce a single sample set, run
  `python3 -B oracle/mutate.py sites`. The driver supplies CP_SCHEMA
  pointing to the parent directory for the frozen declarations. The
  worker joins and tests its own copy with the committed vectors.
* `./check.sh bench` prints nine rotating triples of 452,000 calls each.
  Each checksum must equal the first. The Linux process high-water mark
  includes both implementations, input storage, bindings and executable.
  Neither parser allocates from the heap during a call.

## Checking the adapter and the byte readers

The observer and adapter builds add the same unit test in a disposable
tree. It calls every exported or crate-visible entry of the four modules,
including Site's Default implementation. The harness compares the Rust
results, callback output, implied rules and mount refusal against the
K-backed results. It records successful K returns at the generated FFI
boundary and requires the expected function and query number per call.
A second invocation sets CP_FORCE_SKIP only for the audit test. The
instrumented methods then return early. The gate requires that invocation
to fail and name every missing entry, including ones whose expected answer
already equals the default. The integration comparison accounts separately
for the added tests and checks every original name and outcome.
The adapter build also replays committed replies with the linked
library and requires coverage of all 36 operation IDs.

The generator uses seed 0x5be11. It exercises the clock grammar, bytecode,
progress queries, key lists, vocabulary and refusal text. The Rust clock,
visibility, bytecode, literal-property and progress bodies come directly
from the pin. The observer defines the word ordinals. Two further
tests put generated text in the plan string pool and compare table_part
and form_control with the pinned Rust bodies. The K side classifies
the words independently. The diagnostic
reference formats the keys emitted by the original callbacks. For byte
sequences outside Rust's string domain, the reference first checks UTF-8
per string. The K side receives the raw bytes. The counter named negative
records absent times, invalid vocabulary bytes, false visibility,
unpublished diagnostics, possible None instructions or missing
layout kinds as appropriate. For floating-point inputs, height results are
integer units or absence. There are no floating-point results to compare
by NaN class.

## Ownership at the adapter

The plan and linked providers are external to these four files. The
adapter borrows the plan, translates typed ids, copies provider replies
to fixed-width tables and supplies temporary output storage. K walks
the graph, records visited ids, stages the site fields, builds the
promotion bitmap, resolves axis and layout choices and writes ordered
refusals and default style operands. K decides when tag inspection needs
the region test, description acceptance or a missing-value callback.
The adapter performs these calls and carries their results back.
The exact-core turn owns declarations, style compilation and installation.
The four adapters use no serialization derives, file operations, clocks,
threads or network calls. Clock text is a borrowed value.
A caller can discard a failed request and retry with a larger buffer.

Other groups still supply the Rust plan decoder, region forest, plain
text style test, promotion candidates, code scanner, expression domains,
catalogue and theme lookups. The adapter projects one row or its
parent chain for ordinary tree queries. It builds the full projection
for global scans and paths crossing region arms. The benchmark measures clock parsing alone and says nothing
about the expense of rebuilding those views. The Rust compatibility
struct exposes Option, cfg-dependent fields and a borrowed string to
existing callers. K site rows hold indices and no Rust references.

## File accounting

The eight local production K files total 995 lines, excluding the
vendor copies. The differential harness has 1,189 Rust lines, 677 Python
lines, 644 K test lines and a 14-line JavaScript runner. The adapter has
781 Rust lines, including 172 lines of projection code shared with the
observer. Generated bindings are scratch output. None of the scaffolding
contributes to the Rust line total.

Private compatibility methods use cp_sites_query. The operation groups
are listed below. A missing id is 0xffffffff. A string option is a pool
index, a layout result is a LayoutKind ordinal and a clip pair is a
two-bit mask. Other operations either return a scalar predicate or
fill the caller's initialized prefix.

| Operations | Rust requests |
|---|---|
| 1–3 | native_bar, tabs and deferred |
| 4–6 | hidden_label, at and carried |
| 7–10 | ancestor_nodes, bound_overflows, horizontal_ports and needs_conditional_descriptions |
| 11–15 | enclosing_row, literal_prop, button_box, dialog_block and popover_block |
| 16–19 | table_part, form_control, button and progress |
| 20–25 | needs_clips, clip_axes, editor_sizing, section_header, foreground_text and the placeholder binding |
| 26–28, 36 | conditional_scope, next tag, inspect and the next tag with its literal completion |
| 29–32 | selected_layout_kind, frame_height, scrolls_right and native_paragraph |
| 33–35 | with_styles, timed_progress and defaults |

cp_sites_default initializes the empty Site. cp_sites_promote writes the
membership bitmap. cp_sites_domain folds the theme completions of a
closed expression. cp_sites_report carries inspection results from one
word to the next. cp_sites_diagnostic constructs a complete UTF-8
refusal key. cp_sites_mount requests the declaration and initial style
only for the applicable tags. The compatibility layer translates its
InvalidPlan status to CoreFault.
