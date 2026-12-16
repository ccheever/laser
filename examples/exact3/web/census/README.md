# Web census and admission

The group owns web/src/census.rs and web/src/admission.rs. See [the web
plan](../PLAN.md) for the shared descriptors and build order. This table
specifies the interface and names the remaining Rust responsibilities. [Coverage](coverage.csv) records implementation.

| Rust item | K counterpart | State owner |
|---|---|---|
| Census, Default, design, ShadowEdit | WebCensus descriptor | Rust still constructs defaults, design state and shadow alternatives. The session keeps its compiler and caches. |
| has_omitted_styles, uses_omitted_style_reader | web_census_omitted | Census consumes site origin presence and keep flag. |
| refuse, refuse_at, refuse_unmapped_node | web_census_refuse | Census orders site, message and optional action and pc. The first equal key keeps its diagnostic. |
| take | web_census_take | Caller owns value and placeholder. K selects a handle. Rust records the generic failure. |
| expression, action_expression, check_expression | web_census_expression | Expressions supplies value and errors. Census keeps command sites for actions only. |
| diagnostics, CommandSite | web_census_site, web_census_owner, web_census_diagnostics | K parses site IDs, finds the first owner and selects range priority, labels and resource hints. Rust supplies plan rows and source locations. |
| one_handler, handler_count | web_census_one_handler, web_census_handler_count | Census counts current document, subtracts excluded dead handlers and checks both counts. |
| want, record, drops | web_census_want, web_census_record, web_census_entries, web_census_delta, web_census_heads, web_census_drops | K indexes keys and unique classes. K marks cache group boundaries. Rust stores transport buffers and materializes the selected sequence. |
| plan, finish | web_census_plan, web_census_claims, web_census_finish | Census marks excluded sites, settles immutable bindings and reports missing or conflicting keys in byte order. |
| RouterWork::counts, PublicationWork::record_timer_guard, record_url_write, observe_routes | web_census_work | K accumulates URL bytes, writes and maximum length. The other counters and route sharing are Rust. |
| check_source, check_session | web_census_begin, web_census_complete, web_check_source, web_check_session, web_census_source_index | K requests canonicalization, compilation and release preparation, handles replies, joins paths, chooses the last matching source and selects warnings. Rust performs the requested work, owns overlays and retains payloads. |
| authored_account, account_sources, account_refusal, compile_refusal | web_census_account, web_census_compile_refusal | K formats messages, recognizes error codes and fix suffixes and finds line starts. K uses the records owner for compiler diagnostics and Unicode ranges. Rust owns manifest admission and account source lookup. |
| authored_data, snapshot_data | web_census_data, web_census_snapshot, web_census_quoted | K checks each word and formats snapshot errors. Rust reads arrays, evaluates the route and supplies unquoted words and route names. K escapes and joins the list. |
| omit_native_hatch_props, authored_hatches | web_census_hatch, web_census_replacements, web_census_quoted | K classifies hatches and plans stable substitutions. Rust owns the plan and applies changes. It supplies the manifest hosts, raw word and provenance. |
| admit, admit_static, reject, Source | web_census_admit, web_census_static, web_census_reject | K decides applicable requirements, active sites and rejection messages. Rust supplies plan facts and converts K records to the host API. |
| repeated | web_census_repeated | Admission walks node and arm ancestors over immutable plan edges. |
| auth, clock | sibling web modules | Their Rust files belong to other groups. |

### Ownership and wire formats

The [lead descriptor](../types.lsrk) names the shared tables. The live
adapter holds byte logs, static class references, source payloads and
caller buffers. K uses private arenas for the publication, document and
refusal indexes. It processes all input events, including cache extension
and projection resets. The adapter appends expected keys for K to
deduplicate at settlement. The K stable merge groups entries without
moving a suffix on every insertion. An insert invalidates the cached
ordinal view. Only a read triggers K to rebuild the refusal order. A
document reset drops obsolete transport bytes and static label references.
The scratch overlay changes two activation cache fields to lists of
key and class rows. K orders the keys, removes duplicate classes and
marks each new key. The adapter copies those rows in sequence and
uses collect_map to serialize them. It checks that the sequence is
strictly increasing and rejects a K ordering error. The original cache
and its typed members still require a host lifetime.
Session state, concurrent routing counters, caches, style and policy
objects, source maps, scripts, labels and final JSON remain Rust-owned.

* Accounting events contain a tag, two little-endian u32 lengths and UTF-8
  key and class bytes. Tags 0 and 1 mean want and record. Settlement adds
  tags 2 and 3 for constant and dependent bindings. It returns build marks
  in binding order and reports all bad keys in byte order.
* The full ordered index uses tags 4, 5 and 6 for document reset and
  publication-only or document-only cache replay. It returns input event
  ordinals for every retained entry. Each destination can be rebuilt from
  the same unmodified log. The typed WebCensusEmission consumer reads key and class handles from
  one table of (offset, length) pairs, validates both spans and emits an
  event only for applicable destinations. The linked adapter feeds each live
  append through this interface. web_census_events converts the retained
  classes back to record events for handler counting and settlement.
* Refusals have a tag, two lengths, action, pc and the site and message.
  The low bit marks a command, the next bit selects replacing insertion.
  Ordinals carry the selected diagnostic's identity back to the caller.
* Each synchronous editor check has an epoch, a request serial, one
  session handle, a root fallback flag and a packed status and operation.
  These five u64 words retain no borrowed pointers. The host canonicalizes
  the root, compiles a mapped overlay and prepares a release. K rejects
  stale completions and selects compiler errors, filtered warnings or
  remapped findings. Rust still handles non-UTF-8 OS paths.
* Signed length results reserve −1 for capacity, −2 for invalid text and
  −3 for malformed input. Discard scratch output on failure. A positive
  message length is a successfully formatted business refusal.


The snapshot and hatch adapters encode raw names as WebSpan pairs.
web_census_quoted formats the list using the unchanged Debug string
writer and scalar ranges from kernel/style. The committed selection
in vendor/census_debug.lsrk also includes its ks_append and the num
writer's num_byte and num_char. It requires no Rust source at build time.

### Diagnostic payloads

The web module imports WebDiagnostic from types.lsrk. The standalone
check stages the record group's catalogue, diagnostic, path and range
functions behind one import in names.lsrk. The web join resolves the
same declarations in place. web_census_issue selects a record and remedy.
web_census_change issues an exact-diag field operation and argument.
The high word is the operation and the low word its byte count. Zero
means preserve the field, including an existing authored range. An empty
actual value still produces an update when present. K owns the required
style hint and command, the expected text, repeated site and hatch
messages, and the generic compiler and account locations.

The diagnostic owner's runtime is built from ../../diag by its join
and imported via dg_run by the standalone transport. It applies range,
expected, actual and fix updates (30, 32, 33 and 36) in the caller's
scratch space. Its all-ones result requests more capacity. A failed
attempt publishes no payload. Each scratch length is capped at u32::MAX
elements, including the wider table. The diagnostic interface still
requires a single slice for each serialized input and output. The adapter retains byte buffers and
converts complete records to and from Rust with serde_json. The 404
publisher still edits the message through a mutable Rust callback.
Provenance, the selection of active expressions, manifest facts,
OS reads and the host Diagnostic
and Range conversions remain outside K. Both source rows stay partial.

### Running the group

Use the pinned port environment and set `RUST_TREE` to the Exact3 root.
The lane environment also permits the local rust directory by default.
The driver defaults to CARGO_TARGET_DIR/census. Set WEB_CENSUS_WORK to
isolate a run and its follow-up probes in a separate scratch directory.
On macOS the driver respects SDKROOT. If unset it looks beside the
active SDK for an installed macOS 26 SDK compatible with the linker.

| Command | Scope |
|---|---|
| `./check.sh` | Build and verify, regenerate and compare Rust answers, replay, mutate, run the package and a dependent, write evidence even on failure. |
| `./check.sh k` | Both targets and replay including explicit faults from committed vectors, without a Rust checkout. |
| `./check.sh mutations` | Sweep changed implementations with kmutate and repeat targeted boundary cases. |
| `./check.sh vectors` | Rebuild the Rust harness and check committed vectors, skipping the larger sweep and integration. |
| `./check.sh verify && python3 -B oracle/repro.py` | Run both missing-input examples against the joined K source. |
| `./check.sh timing` | After a full run, alternate the two drawer test images six times each, keeping the original elapsed-time assertion. |
| `./check.sh bench` | Alternate optimized one_handler calls including error allocation, reporting elapsed time and process peak RSS. |

The harness adds a private test module to a scratch copy of the crate.
The original Rust bodies supply the answers. In the TSV a dash in the
last column represents an empty field. Another scratch copy replaces
selected bodies with the K adapter. The integration driver partitions
the Cargo targets from metadata and runs each test target once, plus the
library and documentation. On Linux the web lead's offline runner blocks
Internet sockets. Keep the original tests and receipts intact.

The opt-in phase stages Cargo's assigned binaries, builds the workspace's
exact-web-bake offline and supplies it to the three Duo Lab tests.
Those processes use the Wasm manifest's release LTO setting. The two
publishing cases and the opt-in census group must reach web_census_finish.
All six cases run separately from Cargo's normal counts.
After a full run, `./check.sh editor`, `./check.sh bake` and
`./check.sh controls` repeat the editor probe, staged Duo Lab checks and
three local stock comparisons respectively. The last command checks
agreement on the outcome and panic site, so see the per-process exit
codes in [the control report](oracle/local-controls.json).
A temporary additional integration target compares complete diagnostic
output for six editor inputs through both fresh and reused sessions.
The linked harvest visits every generated entry with a meaningful result.
It replays the Rust test with a skipped call, a zeroed answer after K,
and a saved equal answer returned without forwarding the current one.
The first two must fail comparison. A return-path check detects the third.
The test also verifies the unchanged path before and after injection. Package binding
counts record one successful call per name and test thread. Running a
case through the mixed library cannot by itself earn a replay row.

The mutation driver rebuilds a copy with each change. It selects all
replay functions that transitively call the changed declaration and
uses their committed vector bytes. An unchanged input runs first for
each file. Trial reuse requires the same mutated source, emitted unit,
vendored files, compiler pin, driver and Wasm runner. The saved sweeps
in oracle/prior-mutations.json have separate pins and dependency hashes.
The corresponding [raw trials](oracle/prior-mutations.tsv) supply the
results and survivor identities. The driver checks them against the
summary and mutation-survivors.tsv. To force a fresh file run, invoke
python3 -B oracle/audit.py with the name of the implementation file
and TMPDIR set to the check scratch directory's tmp subdirectory.
A change to a reachable declaration, vector or test invalidates that entry.
The unmodified full comparison always uses the complete replay.

The integration gate checks required bindings, target execution, test
names and process status. The web lead's stock controls supply known
failures. A newly failing test must also fail in the local original
Rust crate. The comparison never changes a test or its limits. Mixed
failures stay visible in evidence even when the stock control agrees.
A matching failure set does not confer rung 3.

The Rust harness uses 669 lines for harvesting, 151 for diagnostics,
94 for binding controls, 27 for the editor, 30 for the benchmark, 31
for scale and 27 for overflow. Rust adapter fragments total 707 lines.
The K transport has 5 lines. The installer and integration driver have
120 and 232 lines, the assigned runner 115, editor and controls 56 each
and diagnostic fault injection 61. The alternating drawing control uses 59 lines. These are test and integration code.
