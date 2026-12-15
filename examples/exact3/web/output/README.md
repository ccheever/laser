# Web output

This group owns the final publication attempt. The table names the intended
interface. See coverage.csv for the implemented subset. A byte writer borrows
validated inputs and returns an i64 length, or a negative refusal per PLAN.md.
Only the caller may publish a successful prefix.

| Rust item | K interface | State and lifetime |
|---|---|---|
| output::COVERING_CSS, TABPANEL_COVERING_CSS, DOCUMENT_END | WEB_OUTPUT_CSS, WEB_OUTPUT_TABS, WEB_OUTPUT_END | Immutable bytes in K |
| plan_has_tabpanel, is_tabpanel | web_plan_has_tabpanel, web_is_tabpanel | Borrow literal role values from projection |
| covering_css, covering_script_if | web_covering_css, web_covering_script_if | Caller retains rendered prefix |
| append_scheme, document_sheet, open_document | web_append_scheme, web_document_sheet, web_open_document | Output composes escaped page pieces into caller storage |
| folded, check_document_assets | web_output_folded, web_check_document_assets | K owns canonical keys and first conflicting name, images owns fingerprints |
| publish, publish_with_measure (tests), publish_recorded | web_output_write | Output owns sorted paths, revision deduplication, staging, receipt and final rename. Host executes individual file requests |
| output_measure::Measure::{ExactBrotli,RawOnly} | WebMeasure.tag 0, 1 | Immutable policy held by publication |
| measure_brotli_parallel, brotli_bytes | web_measure_brotli_parallel, web_brotli_bytes | Output owns work queue and ordered counts, workers borrow blobs |
| agent_manifest::SIDECAR_PATH | WEB_OUTPUT_SIDECAR | Immutable path |
| build_with_agent_manifest, build_recorded_with_agent_manifest | web_build_with_agent_manifest, web_build_recorded_with_agent_manifest | Select one build attempt with fresh census, optional recording borrowed |
| agent_manifest::attach | web_output_agent_attach | Check files then assets before transferring public JSON |
| delivery::prepare_for_build, prepare | web_delivery_prepare_for_build, web_delivery_prepare | Borrow canonical config and frame digest bytes, skip fragments |
| delivery::attach_prepared | web_delivery_attach_prepared | K owns module and HTML insertion. Prepared files own accepted replacements |
| local_delivery::check | web_local_delivery_check | K owns token stream, lexical scopes and first omitted helper diagnostic |

Run ./check.sh with RUST_TREE pointing to the reference checkout and LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR set. The benchmark
workload is repeated module insertion at root and nested HTML paths. Compare
optimized runs on identical strings, checking all bytes, in alternating order
and report raw times and peak process RSS. No parity claim.
