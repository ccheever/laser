# Transaction group

The table is the intended contract. Coverage and evidence distinguish delivered functions from planned ones. All function names below have prefix `web_`. Rows and interned identifiers are local to one frozen build. Callers lend validated UTF-8 and exclusive destination storage. A failed rewrite discards its unpublished destination. Publication owns all committed files. The browser runs the emitted bytes.

| Rust module and item | K counterpart | State owner |
|---|---|---|
| activation_cache ActivationInput, ActivationOutput | WebActivationInput, WebActivationOutput | Build owns immutable interned payloads and deltas |
| ActivationCache, hits, misses | WebActivationCache | Cache indexes keys and owns counters per build |
| ActivationCache::eligible, key, run | activation_cache_eligible, activation_cache_key, activation_cache_get and activation_cache_put | Cache publishes only after successful script production with no refusals. Census applies deltas |
| TxRouteFacts, TxRouteCache::get_or_compute | WebTransactionRouteFacts, transaction_route_get and transaction_route_put | Cache retains per-split arm facts |
| region_tx TX_BOOT_MARK, TX_VAL_MARK | transaction_boot_mark, transaction_val_mark | Transaction owns static marker bytes |
| TxDoc and record | WebTxDoc and transaction_record | Transaction retains URL, file, route name, tab, each and handler flags |
| TxDoc::init_plan_route, prepare_projection_plan, run_splits | transaction_init_plan_route, transaction_prepare_projection_plan, transaction_run_splits | Transaction owns plan overlay and split candidates |
| check_eligible, eligible, constant_derives, split_tx | transaction_check_eligible, transaction_eligible, transaction_constant_derives, region_tx_emit | Transaction owns decisions, folded values and module buffers |
| tx_lazy maybe_wrap_documents, wrap_document | transaction_maybe_wrap_documents, transaction_wrap_document | Transaction groups candidates and transfers accepted replacements |
| tx_opt release_single_session, newest_only_no_resources, no_resources, no_delivery_routed | transaction_release_single_session, transaction_newest_only_no_resources, transaction_no_resources, transaction_no_delivery_routed | Immutable plan decisions |
| has_cold_interactive_handlers, has_virtualized_list, has_reactive_each | transaction_has_cold_interactive_handlers, transaction_has_virtualized_list, transaction_has_reactive_each | Transaction scans borrowed plan rows |
| prune_dead_mutation_runtime, apply_write, mutation_row, emit_cold_boot | tx_opt, transaction_apply_write, transaction_mutation_row, transaction_emit_cold_boot | Transaction owns script candidates |
| cold_patch_eligible, is_unconditional_static_keep, expr_pure_static | transaction_cold_patch_eligible, transaction_is_unconditional_static_keep, transaction_expr_pure_static | Transaction owns purity traversal |
| TX_COLD_NAV_MARK, TX_NAV_HANDLER | transaction_cold_nav_mark, transaction_nav_handler | Static script bytes |
| defer_nav_eligible, cold_nav_core, cold_nav_init, cold_nav_intercept, build_nav_module | transaction_defer_nav_eligible, transaction_cold_nav_core, transaction_cold_nav_init, transaction_cold_nav_intercept, transaction_build_nav_module | Transaction owns navigation strings |
| literal_url_map_json, prune_constant_record_fields | transaction_literal_url_map_json, transaction_prune_constant_record_fields | Transaction owns map encoding and field sets |
| hoist_mutations_eligible, route_mutations | transaction_hoist_mutations_eligible, transaction_route_mutations | Transaction owns closure and fetch pairs |
| emit_source_tables, emit_hoisted_mutations, emit_sibling_mutation_registration | transaction_emit_source_tables, transaction_emit_hoisted_mutations, transaction_emit_sibling_mutation_registration | Transaction writes candidate JS |
| tx_patch wire_cold_patch | transaction_wire_cold_patch | Transaction owns ordered edits and first refusal |
| tx_wake DeferredBoot, maybe_defer_boot | WebTransactionDeferredBoot, transaction_maybe_defer_boot | Transaction owns candidate HTML, integrity and boot path until accepted |

## Delivered interface

The first table is the design inventory. The following entries specify
which parts actually run in K. The [ledger](coverage.csv) counts whole
Rust files. The names here omit the web_ prefix too.

| File | What runs in K | What remains outside K |
|---|---|---|
| activation_cache | activation_cache_eligible, activation_cache_get, activation_cache_put, transaction_route_get. The last entry probes on candidate zero and commits a missing row on a nonzero candidate. | Rust builds and interns compound keys, retains the objects behind handles, calls the producer and captures and replays its changes. |
| region_tx | transaction_record selects the marker. transaction_non_link, transaction_fold and transaction_worth_splitting check action and size facts. transaction_span selects script bytes. region_tx_emit rewrites HTML with the supplied context, class names, value, navigation and import map. | Rust still creates TxDoc, obtains the selected plan, settles it, computes values, closes templates over bindings, invokes siblings and publishes the split. |
| tx_lazy | transaction_lazy_eligible, transaction_timer_slot and transaction_timer_cold_off consume plan facts. transaction_analyze, transaction_maybe_wrap_documents, transaction_build_wrap_payload, transaction_wrap_document and transaction_lazy_batch own selection, grouping, normalization, payload caching and the ordered file draft. | Rust walks the frozen plan, iterates timers, supplies the encoded plan for keep, lends the sorted document snapshot and inserts the returned files. |
| tx_opt | The plan gates, tx_opt, transaction_apply_write, transaction_mutation_row, transaction_emit_cold_boot, transaction_expr_pure_static, transaction_route_name, transaction_route_mutations, transaction_cold_nav_core, transaction_cold_nav_intercept and transaction_build_nav_module implement their respective byte or row operations. | Rust supplies active instructions, route and handler facts, visits subtrees, decides unconditional keeps, builds initial navigation and the URL map, prunes record fields and assembles source, hoist and registration tables. The static string apply_write API still uses Rust in the adapter. Control hooks finish adoption. |
| tx_patch | transaction_wire_cold_patch, transaction_patch_anchor and transaction_patch_error own ordered edits and error bytes. | The caller lends distinct scratch, retries capacity refusal and takes the returned string. |
| tx_wake | transaction_maybe_defer_boot and transaction_boot_url select the boot, rewrite both artifacts, compute both paths and integrity, and return lengths. | The caller marshals the DeferredBoot fields, inserts the file and takes the returned HTML and integrity entry. |

WEB_TRANSACTION_BOOT, WEB_TRANSACTION_VALUE and WEB_TRANSACTION_NAV
hold the corresponding marker bytes. The full nav handler remains in Rust.
The frozen WebTxDoc and WebActivationCache declarations are imported from
the lead. The full key and return values travel as scalar and slice
arguments. There is no separate shared DeferredBoot declaration.

## Ownership and failure

Cache handles last one build. The activation table uses 19 key words
and one nonzero output handle per row. It compares all eight words of
the constant digest. Its three-word header holds the committed count,
hits and misses. Failed and refused producers never publish. The route
table uses three words per row and a one-word count. Absence and a
present empty map differ. The adapter retains payloads as long as their
tables, and drops both together.

The batch takes one UTF-8 byte store and exclusive end offsets. K skips
invalid documents. It allocates candidate IDs, hashes, modes, offsets
and sizes in local arenas. The caller lends three info words, a leader
and four result words per input plus disjoint temporary and result bytes.
Each accepted row names the input index, HTML offset, HTML length and
optional JS length. A positive JS length means that a 54-byte path and
the JS follow that HTML. Duplicate paths emit once. A negative status
discards the entire draft. On capacity refusal (-1) the adapter grows
the buffers and starts again. A zero-row result has no file transfers.
The publisher commits in row order after success only.

## Reproduction

Source the lane environment and set RUST_TREE to the pinned checkout
if LANE_ROOT is unavailable. From this directory run these commands
sequentially. They use CARGO_TARGET_DIR for scratch and never edit the
reference. Run the default check last to retain its complete evidence.

```sh
bash check.sh build
bash check.sh differential
bash check.sh bench
bash check.sh integrated
bash check.sh
```

The first command needs no Rust source. The differential command
compares the committed vectors with the pinned private bodies, runs
laser test, checks the native ABI on generated inputs and replays
the predicates on native and wasm32. The two timing commands write
[section samples](baseline.txt) and [publication samples](publication.txt).
The default also runs kmutate and Cargo through an overlay in scratch.
It writes [evidence](evidence.json) even on Rust suite failures and
returns nonzero for them. The unchanged tests run with two test threads.
An explicit /tmp prefix in one Node fixture is redirected to scratch.
No test assertions or expected outputs are patched.

There are 1,397 lines of group production K, excluding vendor. The
harness and check script have 1,266 lines and the adapter has 561,
excluding generated bindings and vector data. Neither count earns
port credit. The test files remain Rust. The direct replay does not
simulate a full compiler, browser or publication. See [research](research.md)
for the boundary between direct vectors and tests over the mixed build.
