# Static web CSS and gesture projection

This group contributes to the combined web build in [PLAN](../PLAN.md).
This is the interface inventory. [Coverage](coverage.csv) records what has
actually landed. The Rust items below have crate visibility. The three test
files remain Rust, including StyleSession, its new and read_development
methods and its Engine and StyleRead implementations. CoreEngine owns
their style snapshots and event state.

| Rust in css_sheet.rs | K interface | Owner |
|---|---|---|
| fmt_css_num | web_css_number | K selects precision and renders into a borrowed buffer |
| fold_js_style_parts | web_css_fold | K accumulates adjacent JSON strings and quotes each run |
| can_share_class | web_css_view_share | K follows parents and checks arm membership through the shared plan view |
| can_hoist_site, can_hoist_prefix, dynamic_style_ids | web_css_requests, web_css_view_site, web_css_site | K reduces plan rows and provider replies to eligibility and exclusions |
| normalize_css | web_css_normalize | K owns declaration spans, group selection, order and rendering |
| Sheet, Sheet.enabled, Default | web_css_init, web_css_enabled | One private sheet per census. K sets the initial and retry sizes with web_css_capacity and exposes counts with web_css_count |
| Sheet.MARK, SHEET_SLOT | WEB_CSS_MARK, WEB_CSS_SLOT | Immutable protocol bytes |
| init_for_build, init | web_css_init | K admits the build and clears entries, counts and ranks |
| apply_doc, next_doc | web_css_apply, web_css_next | K owns document number and irreversible disable within a build |
| html_attr, js_attr, html_prefix_attr, js_prefix_attr | web_css_attr | K interns a body before finalization and emits tokens or final attributes |
| emit_js_style_attrs | web_css_js | K selects prefix, shared or inline output. Census owns accepted attributes |
| finalize | web_css_finalize | K owns savings order and class assignment |
| snapshot_uses, diff_uses, replay_uses | web_css_snapshot, web_css_diff, web_css_replay | Sheet counts uses, activation cache retains copied deltas |
| resolve | web_css_resolve | K parses markers, emits substitutions and records used IDs and breakpoints |
| rules_css, rules_pairs | web_css_rules | K orders selected rules by class rank |
| finalize_files | web_css_publish, web_css_sheet_emit | K loads and edits the shared file map, selects document classes, installs rules and remaps activation ranges. Publication owns files |

| Rust in motion.rs | K interface | Owner |
|---|---|---|
| Motion, Clone, Default, enabled field and method | WebMotion, web_css_motion_enabled | Plan and census hold copies of the three flags |
| Motion.detect, is_motion_event | web_css_motion_detect, web_css_motion_event | K combines handler and property facts |
| Motion.init | web_css_motion_request, web_css_motion_init, web_css_motion_publish | K chooses the module and produces both updates. The adapter applies them to the host maps |
| WASM_FIX, DYNAMIC_STYLE_HELPER_JS | web_motion_emit | K owns immutable advice and script bytes |
| runtime | web_motion_emit | K selects script and photo rule. Plan retains the rule set |
| dynamic_style | web_css_motion_style | K selects property and unit, census and bindings supply expression and scope |

All text arguments are UTF-8. A synchronous writer returns the byte count
or -1 for capacity, -2 for malformed UTF-8 and -3 for bad tags or layout.
A failed declaration or class sort, charge or internal allocation can return -4.
Only success publishes output. The caller discards failed scratch and
retries with more space on capacity refusal. No view survives a call.

Run `./check.sh` with RUST_TREE, CARGO_TARGET_DIR, LASER, LASER_CACHE_DIR,
LASER_LEAN_CHECK, EXACT3_PIN and K_PIN set. `./check.sh bench` measures
alternating pairs of optimized calls over the same numeric CSS inputs,
comparing bytes before timing. Retain raw durations and memory measurements.
The Rust oracle and adapter are scaffolding and excluded from coverage.

## Sheet loans

A census gives one build exclusive access to a pair of buffers. Only
K constructs entries, chooses IDs, assigns classes and advances counters.
The adapter grows the backing Vecs to K's requested lengths on a capacity refusal. All callers
must initialize before use, keep the two loans together and discard the
entire scratch output on refusal. The state words begin with enabled,
finalized, document, entry count and used bytes. Six words per entry hold
byte start and length, use and document counts, last document and rank
plus one. Zero in the last word means inline. Publication keeps the
exported files and adopts remapped offsets only after the whole write.

Binding words carry the raw u16 ID in the low half. Bits 16 through 20
mean Style, kept, pointer-owned, link color and literal. K packs these words after selecting bindings from shared plan rows.
The viewport supplies pointer membership. Lowering supplies expression
kinds when K requests them. The nodes and resource providers decide
retention and link color. The vendored plan reader follows unsettled
derives to decide literal status. K reduces them to a 256-byte exclusion vector and
a disposition of 0 (inline), 1 (whole) or 2 (prefix). JS arguments are
concatenated UTF-8 with exclusive end offsets. Separate counts locate
the end of the authored prefix and the beginning of live parts.

## Motion admission

K chooses event and property eligibility, expression formatting, asset
contents, photo alternatives, digest and required exports. The isolated
adapter uses the events group's web_events_view_declares to inspect
dataset expressions with the shared plan bytecode reader. The host still
locates and reads the module, handles optional toolchain installation and
Cargo recovery, validates Wasm with wasmparser and supplies decoded export
facts. After validation, call web_css_motion_need once, web_css_motion_seen
per export and web_css_motion_missing at the end. The last writer returns
the first missing name in byte order. Only an empty name permits hashing.
The parent retains the committed maps, diagnostic context and plan facts.
K builds the asset and digest maps. To avoid flattening unrelated assets
into a single ABI argument, the adapter starts these maps empty and
applies the two updates after success. The current row remains partial.

## Checking this group

* `./check.sh` verifies and builds native64 and wasm32, reharvests and
  compares the Rust answers, runs all three K arms and checks Wasm.
  Cargo uses offline locked dependencies and the pinned Rust toolchain.
  Stock and linked runs start with shadow, omitted, mode_pins and the
  two source modules. The dependent and whole web comparisons require
  matching scoped results and direct K returns for all executed cases.
  A blocked run records an integration attempt separately from rung 3.
* `./check.sh differential` skips Cargo integration. `./check.sh scoped`
  omits the whole web suite. `./check.sh k` replays the committed
  answers without using the Rust tree.
* `./check.sh audit` verifies the mutation ledger and tests changed
  inputs. `./check.sh harvest` explicitly replaces the vector files.
  `./check.sh bench` records raw samples in baseline.json.

The isolated checks compile the original private Rust functions from the
pin with small sibling fixtures. Integration replaces both modules in a
scratch copy of the workspace and preserves the original tests. The
caller uses K writers for two former constants. Each observed case
needs a direct return on the named Rust test thread.

The differential builds the adapter with a small plan and census.
It enumerates the adapter methods and K bindings, checks the expected
bytes and state, then runs a separately compiled Rust specialization
for each entry with its answer supplied by the fixture. The correct
answer alone fails without an observed return from each required
binding. Six additional controls substitute zero at specific K calls.

The sweep ledger in oracle/sweeps.json records the compiler and a SHA-256
digest over each source file, its focused K test program, the mutation
driver and vendored files. It identifies samples confirmed by the
independent audit separately. New sweeps use two jobs, fixed vectors
first, and at most 40 mutations. oracle/guards.py rechecks surviving
edits with additional tests, including one-byte arena budgets.
mutation-survivors.tsv explains the equivalent changes.

The supplementary stock comparison uses `python3 -B oracle/control.py`
with a separate empty CARGO_TARGET_DIR and TMPDIR under scratch. It
runs the unmodified route dependent and web library. The program records
control.json and exits unsuccessfully if either suite fails.

## Publication comparison

The checkout's archive check runs unchanged on both builds. At the pin
it reports absent and stale rows. A separate invocation of the stock
omitted test exports the observed release records into scratch using
its built-in recorder. The linked executable compares against those
records with recording disabled. The check compares every file path,
byte length and SHA-256 as well as the app input hash. The comparison
does not count as passing the original archive test. Its output never
replaces a record under web/tests. Reference and adapter failures remain
separate in the evidence and the oracle logs.
