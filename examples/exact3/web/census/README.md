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
| want, record, drops | web_census_want, web_census_record, web_census_entries, web_census_delta, web_census_drops | Census owns expected keys and unique classes per publication and per document. |
| plan, finish | web_census_plan, web_census_claims, web_census_finish | Census marks excluded sites, settles immutable bindings and reports missing or conflicting keys in byte order. |
| RouterWork::counts, PublicationWork::record_timer_guard, record_url_write, observe_routes | web_census_work | K accumulates URL bytes, writes and maximum length. The other counters and route sharing are Rust. |
| check_source, check_session | web_check_source, web_check_session | K joins paths, computes relative offsets and identifies one allowed warning. Rust owns overlays, compilation, preparation and application of the path map. |
| authored_account, account_sources, account_refusal, compile_refusal | web_census_account, web_census_compile_refusal | K formats messages, recognizes error codes and fix suffixes and finds line starts. Rust owns manifest admission, account source lookup and range construction. |
| authored_data, snapshot_data | web_census_data, web_census_snapshot | K checks each word and formats snapshot errors. Rust reads arrays and evaluates the route. |
| omit_native_hatch_props, authored_hatches | web_census_hatch, web_census_replacements | K classifies hatches and plans stable substitutions. Rust still owns the plan, mutation and diagnostics. |
| admit, admit_static, reject, Source | web_census_admit, web_census_static, web_census_reject | K decides applicable requirements, active sites and rejection messages. Rust supplies plan facts and commits diagnostics. |
| repeated | web_census_repeated | Admission walks node and arm ancestors over immutable plan edges. |
| auth, clock | sibling web modules | Their Rust files belong to other groups. |

### Ownership and wire formats

The [lead descriptor](../types.lsrk) names the shared tables. All public
Census fields stay in Rust until their producers can return deltas. These
include the session and caches, policy and feature flags, scripts, styles,
controls, regions, routes, strings, sites, source locations and the live
publisher's expected, emitted, document and refusal maps. K holds no host
pointer. It builds private ordered tables per call, then releases them.
The Rust adapter packs facts and applies marks to the live maps.

* Accounting events contain a tag, two little-endian u32 lengths and UTF-8
  key and class bytes. Tags 0 and 1 mean want and record. Settlement adds
  tags 2 and 3 for constant and dependent bindings. It returns build marks
  in binding order and reports all bad keys in byte order.
* The full ordered index uses tags 4, 5 and 6 for document reset and
  publication-only or document-only cache replay. It returns input event
  ordinals for every retained entry. Each destination can be rebuilt from
  the same unmodified log. The typed WebCensusEmission consumer reads key and class handles from
  one table of (offset, length) pairs, validates both spans and emits an
  event only for applicable destinations. The current adapter uses the settlement summary
  and does not consume this separate full index.
* Refusals have a tag, two lengths, action, pc and the site and message.
  The low bit marks a command, the next bit selects replacing insertion.
  Ordinals carry the selected diagnostic's identity back to the caller.
* Signed length results reserve −1 for capacity, −2 for invalid text and
  −3 for malformed input. Discard scratch output on failure. A positive
  message length is a successfully formatted business refusal.

### Running the group

Use the pinned port environment and set `RUST_TREE` to the Exact3 root.
The lane environment also permits the local rust directory by default.

| Command | Scope |
|---|---|
| `./check.sh` | Build and verify, regenerate and compare Rust answers, replay, mutate, run the package and a dependent, write evidence even on failure. |
| `./check.sh k` | Both targets and replay including explicit faults from committed vectors, without a Rust checkout. |
| `./check.sh mutations` | Seed each implementation with kmutate and repeat changed boundary cases. |
| `./check.sh vectors` | Rebuild the Rust harness and check committed vectors, skipping the larger sweep and integration. |
| `./check.sh bench` | Alternate optimized one_handler calls including error allocation, reporting elapsed time and process peak RSS. |

The harness adds a private test module to a scratch copy of the crate.
The original Rust bodies supply the answers. In the TSV a dash in the
last column represents an empty field. Another scratch copy replaces
selected bodies with the K adapter. The integration driver partitions
the Cargo targets from metadata and runs each test target once, plus the
library and documentation. On Linux the web lead's offline runner blocks
Internet sockets. Keep the original tests and receipts intact.

The Rust harness and benchmark are 525 and 30 lines. The Rust adapter
fragments total 258 lines. The Python installer is 78 lines and the
integration driver is 162 lines. None of these count as ported source.
