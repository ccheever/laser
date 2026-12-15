# Web census and admission

The group owns web/src/census.rs and web/src/admission.rs. See [the web
plan](../PLAN.md) for the shared descriptors and build order. This table
specifies the interface. [Coverage](coverage.csv) records implementation.

| Rust item | K counterpart | State owner |
|---|---|---|
| Census, Default, design, ShadowEdit | WebCensus, web_census_design | One attempt owns its selection flags, shadow alternatives and script handles. The session keeps its compiler and caches. |
| has_omitted_styles, uses_omitted_style_reader | web_census_omitted | Census consumes site origin presence and keep flag. |
| refuse, refuse_at, refuse_unmapped_node | web_census_refuse | Census orders site, message and optional action and pc. The first equal key keeps its diagnostic. |
| take | web_census_take | Caller owns value and placeholder. Census selects and records failure. |
| expression, action_expression, check_expression | web_census_expression | Expressions supplies value and errors. Census keeps command sites for actions only. |
| diagnostics, CommandSite | web_census_diagnostics | Census selects first binding and handler owners, ranges, labels and resource hints. Records owns source locations. |
| one_handler, handler_count | web_census_one_handler, web_census_handler_count | Census counts current document, subtracts excluded dead handlers and checks both counts. |
| want, record, drops | web_census_want, web_census_record, web_census_drops | Census owns expected keys and unique classes per publication and per document. |
| plan, finish | web_census_plan, web_census_finish | Census claims dead sites, settles immutable bindings and reports missing or conflicting keys in byte order. |
| RouterWork::counts, PublicationWork::record_timer_guard, record_url_write, observe_routes | web_census_work | Test instrumentation shared by the test publication and router. |
| check_source, check_session | web_check_source, web_check_session | Overlay belongs to caller session or a fresh compile session. Admission filters warnings and maps findings back to app paths. |
| authored_account, account_sources, account_refusal, compile_refusal | web_census_account, web_census_compile_refusal | Admission selects account refusal, range and fix. Contract supplies manifest and compiler facts. |
| authored_data, snapshot_data | web_census_data, web_census_snapshot | Admission keeps first invalid word or selected dataset error. |
| omit_native_hatch_props, authored_hatches | web_census_hatch | Admission selects stable binding replacements before mutation and records adapter refusals. |
| admit, admit_static, reject, Source | web_census_admit, web_census_static, web_census_reject | Admission orders requirements and hard errors. Census commits diagnostic deltas. |
| repeated | web_census_repeated | Admission walks node and arm ancestors over immutable plan edges. |
| auth, clock | sibling web modules | Their Rust files belong to other groups. |

All public Census fields are attempt-local. WebCensus names the descriptor
tables for sites, selections, controls, styles, regions, bindings, routes,
scripts, paint and feature flags. Sibling data stays with its producer
until accepted. Failed drafts release their private tables. Test seeds stay
in the oracle. No host pointer is a K handle.

Run `RUST_TREE=/path/to/exact3 ./check.sh` in the configured port environment.
The first benchmark is one_handler on a repeated stream of counts including
0, 1, 2 and u32::MAX. Compare optimized calls with the same returned error
bytes, alternating order and reporting raw elapsed times and peak RSS.

The linked test in a scratch copy of web reads the original private
methods. The adapter supplies class rows and immutable binding facts to
K and applies the returned settlement marks to Rust maps still accessed
by projection and activation. The benchmark and Rust oracle are 131 lines.
The initial adapter is 130 lines plus its Python installer. No adapter
code counts toward the port.
