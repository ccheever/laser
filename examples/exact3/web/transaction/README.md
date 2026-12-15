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
