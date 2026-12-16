# Routing in static web

The table is the interface plan. Both source rows remain partial. [Coverage](coverage.csv) and [evidence](evidence.json)
track which operations have run. Each K name below has the web_ prefix.
The two production modules export nothing outside exact-static-web.

| Rust in routes.rs | K | Owner |
|---|---|---|
| input, enabled, stateful, expanded, joined, varies, activated, repeat_page_gates, wrap_direct_handlers, commit_blurs | routing_facts, routing_varies | Routing reduces immutable plan facts. Facts caches joined. |
| admit, lowered_inputs, entry_frame | routing_admit, routing_inputs, routing_frame | Routing returns the first refusal and ordered handler selection to census. |
| address, hint_routes | routing_address, routing_fields, routing_hints | Routing chooses lookup mode. Location owns resolution and routespec supplies declarations. |
| is_path_href, href, href_helper | routing_path, routing_href, routing_link_piece, routing_href_helper | Routing splits fragments and chooses normalization. Sanitize and fragments supply runtime bytes. |
| literal_documents, documents | routing_publication, routing_manifest, routing_list, routing_fragment, routing_duplicate | K builds samples, paths and the JSON array. Rust collects shell paths and expands static rows through pages. |
| pane_attr, prelude, prelude_encodes, encoder | routing_pane, routing_prelude, routing_encodes, routing_encoder | Routing owns attribute and encoder decisions, output supplies covering script. |
| path_parameter_names, url_row, emit_url_rows, url_prelude | routing_names, routing_fields, routing_url | K owns first occurrence order, canonical spelling and URL row JSON. Rust filters CodecSpec and owns the cache. |
| record_key | routing_record | K writes the ordered retention key. History appends eligible slots and hashes it. |
| script, call | routes_emit, routing_call, routing_next_slot | K builds script pieces. Rust updates the stack and page. Mutation, regions and expressions supply sibling results. |
| select_template, session_template, session, development | routing_select, routing_cut, routing_template, routing_table, routing_ops, routing_live, routing_session, routing_dev | Routing owns alternatives, seam checks, pane and arrival code. History supplies scroll and retention. |
| visit_state, commit_call, visit_runtime | routing_visit, routing_commit, routing_runtime | Routing returns scalar history defaults. |
| codec, emit_guards, locations exports location_params, location_rows, CheckedLocations, LocationLookup, fragment_link | routespec and sibling exports per GROUPS.tsv | Reexports remain with their defining groups. |
| instances, kept_values_note, InstanceSlots, scope_key, split, requests | history and sibling exports, route_requests_emit | Module paths introduce no additional owner. |

| Rust in route_requests.rs | K | Owner |
|---|---|---|
| Launch {html, preconnect, sources}, initial_read, document | WebLaunch, routing_initial, routing_top, routing_guards, routing_document | Routing admits rows, folds gates and owns a private launch until publication. Caller retains the accepted bytes and source set. |
| entry_matches, own_params | routing_resolve | K selects a route from the shared plan strings, calls route_run twice and returns parameter positions. |
| Transport {startup, development, keyed, mutations, app_mutations, modules}, decode_from_row | WebTransport, routing_decode | Immutable transport options from the caller. |
| attach_launch, startup_activation, wire_transport | routing_attach, routing_controls, routing_startup, route_requests_emit | Routing authors launch, adoption, carrier, cancellation and dispatch scripts. Control owns its hooks. |

Stage types.lsrk unchanged. Synchronous writers borrow UTF-8 and caller
scratch for one call. Publish only a nonnegative length. Discard failed
drafts, including on traps. Retry capacity failure with fresh storage.
No external handles survive a call. Shipping Rust stays in place.

## What runs today

* K selects session and navigation alternatives, detects seam errors, builds
  the runtime, handles path terms and href decisions, reduces admission and
  handler facts, and writes document paths and manifest rows. It owns the
  parameter hash table, checks prior document names and assembles manifests. The routes_emit entry finishes the session script.
  It does not yet own the whole page script.
* K folds gates, holds assumptions while evaluating branches, prints JS,
  filters request rows, orders preconnects and source indices, and writes
  the launch, adoption and transport programs. Local arenas hold admitted
  launch rows and the sorted set of source ordinals. The bridge feeds K dense
  words and byte spans. WebLaunch fields are table handles. The adapter
  consumes private lengths and indices before publication.
* Rust still projects the plan, decodes bytecode and lends owner tables, folds sibling facts
  into masks, constructs diagnostics, serializes terms and supplies history,
  control, codec, expression, fetch and location operations. K constructs URL row and record-key JSON. Rust converts the bytes to Value for the existing consumers and retains the cache, route hints, frame enumeration, page and
  census updates, ordered outer document lists and static page expansion. The adapter and generated scratch replacements
  are too substantial for an integrated replacement claim.

The shared plan adapter supplies one pool of UTF-8 and offset/length
pairs. K reads name and pattern ids and uses the plan-view comparison
for both initial and document selection. The supplement in
[NOTES.md](NOTES.md) holds route fields absent from that view.
[The route module](vendor/route/README.md) provides canonical and names
operations. The plain names and marker count queries are distinct.
Template matches are byte searches in the K writers.

## Linked providers

The full comparison links the history group’s stores_live proof for router
writes. Other sibling calls use Rust. A second [joined
probe](providers.json) builds the scroll session with the
history writer, applies the retention transform, emits the URL codec
and uses the expressions group’s stateless script wrapper. The joined
probe also stages the routespec plan and location readers, plain request
formatter and final activation assembly. Rust supplies plan fields,
scope key, app hash, helper definitions, carried requests, page selection
and the inputs to activation. It reconstructs the Rust CodecSpec value
from the K reader's output. The full and joined runs share the same K routing sources.

## Reproduction

Set LASER, LASER_LEAN_CHECK, K_PIN and EXACT3_PIN from the compiler
environment. Set RUST_TREE to the pinned Exact3 checkout or provide
EXACT3_BASE. Use absolute paths for tools and trees. Keep CARGO_TARGET_DIR and LASER_CACHE_DIR in scratch. Run
`./check.sh` here to build, harvest and compare both Rust oracles, replay
the vectors, seed faults, link the scratch tree, run the two package suites
and compare publication with the stock crate. The same command runs
the joined provider probe. It records
`evidence.json` and `providers.json` and compares failures by test name and multiplicity.
A shared failure still leaves complete false. A missing test summary,
different failures, count drift, missing K reach or changed publication
fails the command. The stock request and shell commands select the
same ignored tests as their linked counterparts. The debug Cargo
profile, explicit ignored publication walk and fresh workspace copy are
expensive. Do not share the same scratch target across concurrent runs.

| Command | Scope |
|---|---|
| `./check.sh build` | Build native and Wasm K with Lean using the committed K sources alone |
| `./check.sh sweep chunks.lsrk` | Run 40 seed-1 edits for each named changed file with a fast Wasm check first and at most two jobs |
| `./check.sh generated` | Build the native paired generator and audit early returns for every binding |
| `./check.sh replay` | Compare committed vectors and private tests on the three Laser arms |
| `./check.sh mutations` | Verify cached edits, equivalences, per-file compiler pins and replay input hashes |
| `./check.sh vectors` | Rebuild both targets and check the oracles and mutations, writing vectors.json in scratch |
| `./check.sh siblings` | Join the history, routespec, mutation and expression writers and run the eight publication cases |
| `./check.sh publication-cost` | Immediately after siblings, compare the saved fixture executable with stock under the same test profile |
| `./check.sh bench` | Record 15 optimized pairs and Rust repeats for each of tabs, row writers, route lookup, large inputs and duplicate lookup plus 40 name-table pairs |

Sweep only changed files. The default check verifies the saved seed 1 results. It tests the copied implementation
against committed Rust vectors and private K checks on Wasm. After
adding a regression case, replay each surviving edit with
`python3 -B oracle/recheck.py "$work/sweep" names href` (substitute
the relevant stems). Here `work` is WEB_ROUTING_WORK or the default
CARGO_TARGET_DIR/web_routing_suite. Rechecks cover every matching
column when the tool gives only a line number. The original result
stays in [the sweep](mutation-sweep.tsv). Run
`python3 -B oracle/ledger.py "$work/sweep" chunks.lsrk` with the
same filenames you swept. It verifies the source hashes and requires an
[explanation](mutation-survivors.tsv) for every remaining edit.
The seed 1212 sample is historical. The check no longer seeds a second sweep. See the
[audit response](AUDIT-RESPONSE.md) for the extra resolver edits.

Only the disposable copy links K. The test sources stay unchanged. The
source-contract test still inspects Rust. Node redirects one hardcoded
temporary directory prefix to TMPDIR. The macOS integration run denies
network access, including loopback. See [failure output](oracle/failures).
The tabs benchmark includes call, allocation and UTF-8 costs. The name benchmark includes the output spans, HashSet or arena allocation and gathering the borrowed strings. Keep Rust
until paired primary and integrated results establish parity.

The implementation has 2,439 top-level K lines. The verification
scaffolding includes 954 Rust adapter lines and 3,379 lines of oracle,
private tests and drivers directly under oracle. Those totals exclude
input vectors, diagnostics and 133 lines under oracle/cases.

## Verification boundaries

The generator uses seed 1212. It compares native K with private Rust
spans, unchanged package functions and isolated Rust projections of the
plan predicates. For href it compares the exact argument and operation
requested from the location provider. The location algorithm itself is
outside the comparison. The JSON manifest reference uses serde_json in
the oracle. The adapter still uses Rust JSON values for URL and record
keys. It defines no serde decoding or encoding derives.

Every generated binding has a separate early-return probe. A completion
is recorded immediately after its foreign call, including on a reported
trap. A successful return with no foreign call fails this probe even for
an operation whose real answer is zero. This measures reachability only.
For the generated semantic comparisons, each entry also returns a
deliberate empty answer in a separate run and must differ from Rust.
The same driver must also detect a discarded return after each successful
foreign call it compares. Four additional controls change written bytes
or indices while preserving the returned lengths.
In integration, trace keys starting with web_ count first completions
per thread and entry. The shorter writer keys count finished writes.
The checks overlap. They cannot be added as distinct test cases.

See [provider reproducers](repro/README.md) and [handoff](NOTES.md).

[Library reach](oracle/library.tsv) groups completed bindings by the
original test thread. A dash identifies the active tests with no recorded
K return. The seeded quadratic walk reaches field splitting while its
deliberate linear search stays in Rust. [Fixture reach](oracle/fixtures.tsv) uses the joined run, including
ignored tests. The encoder matrix builds contracts in unnamed Rust
workers. Its entries come from a separate invocation of the same test
binary under --exact. Only those worker returns are attributed to the
encoder test.

## Large inputs

The original binding length is u32. For href, template selection,
single replacements and pre-encoded manifest rows, the adapter lends
bounded byte windows. K maintains the cursor and decides which bytes
to keep. K scans repeated one-MiB input through the 32-bit boundary in
the [large-input probe](oracle/large.rs). Static script templates and
launch draft fields can refer to opaque JS fragments by index. The
name is escaped and the preconnect buffer remains separate. Expansion
reads only the small draft, so embedded NULs in the actual data cannot
be misinterpreted as references. The large-input check compares flat and segmented HTML,
preconnect bytes and source indices for all eight launch flag values.

Plan tables, structured expression packets, launch keys and origins,
the route-owner JSON query and the prior filename index still use
single u32 spans. The port remains partial at those boundaries.
