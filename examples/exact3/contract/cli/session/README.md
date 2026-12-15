# Incremental compiler sessions

Interface targets follow PLAN.md v1. See coverage.csv for the implemented subset.
Session owns its overlay keys, policy reference, observation frames, cache slots,
statistics, traversal spill and retained program. A compile context borrows the
session until callback completion. Rust supplies OS completions and unresolved
parser, graph and driver results. Foreign artifact IDs must stay pinned through
their last use. All ID arrays use 0xffffffff for absence.

| Rust module | Item | K counterpart | Owner |
|---|---|---|---|
| `cache` | `MAX_CACHE_ENTRIES` | `CLI_MAX_CACHE_ENTRIES` | Read-only |
| `cache` | `CacheStats { file_hits, file_misses, design_hits, design_misses, data_hits, data_misses }` | `CliCacheStats` | Session |
| `cache` | `SessionCache` | `CliSessionCache` | Session |
| `cache` | `SessionCache::stats` | `cli_session_cache_stats` | Session |
| `cache` | `SessionCache::reset_stats` | `cli_session_cache_reset_stats` | Session |
| `cache` | `SessionCache::clear` | `cli_session_cache_clear` | Session |
| `cache` | `SessionCache::parse_design` | `cli_session_cache_parse_design` | Session |
| `retained` | `Kept` | `CliKept` | Session |
| `retained` | `Retained { retention, candidates, kept, reused, stale, rows, paths, left }` | `CliRetained` | Session |
| `retained` | `Stop { View, Refusal }` | `CliStop` | Session |
| `retained` | `retention_build` | `cli_retention_build` | Session |
| `retained` | `Check { first, reused }` | `CliCheck` | Session |
| `retained` | `check_path_reusing` | `cli_check_path_reusing` | Session |
| `session` | `CompileSession` | `CliCompileSession` | Session |
| `session` | `CompileSession::observe_source_paths` | `cli_compile_session_observe_source_paths` | Session |
| `session` | `CompileSession::record_input_lookup` | `cli_compile_session_record_input_lookup` | Session |
| `session` | `CompileSession::new` | `cli_compile_session_new` | Session |
| `session` | `CompileSession::with_workspace_policy` | `cli_compile_session_with_workspace_policy` | Session |
| `session` | `CompileSession::set_workspace_policy` | `cli_compile_session_set_workspace_policy` | Session |
| `session` | `CompileSession::workspace_policy` | `cli_compile_session_workspace_policy` | Session |
| `session` | `CompileSession::set_contract_overlay` | `cli_compile_session_set_contract_overlay` | Session |
| `session` | `CompileSession::set_contract_overlays` | `cli_compile_session_set_contract_overlays` | Session |
| `session` | `CompileSession::clear_contract_overlays` | `cli_compile_session_clear_contract_overlays` | Session |
| `session` | `CompileSession::set_design_overlay` | `cli_compile_session_set_design_overlay` | Session |
| `session` | `CompileSession::design_overlay` | `cli_compile_session_design_overlay` | Session |
| `session` | `CompileSession::contract_overlay` | `cli_compile_session_contract_overlay` | Session |
| `session` | `CompileSession::parse_design` | `cli_compile_session_parse_design` | Session |
| `session` | `CompileSession::cache_stats` | `cli_compile_session_cache_stats` | Session |
| `session` | `CompileSession::reset_cache_stats` | `cli_compile_session_reset_cache_stats` | Session |
| `session` | `CompileSession::clear_cache` | `cli_compile_session_clear_cache` | Session |
| `session` | `CompileSession::retained` | `cli_compile_session_retained` | Session |
| `session` | `CompileSession::retained_mut` | `cli_compile_session_retained_mut` | Session |
| `session` | `CompileSession::compile_path` | `cli_compile_session_compile_path` | Session |
| `session` | `CompileSession::compile_path_all` | `cli_compile_session_compile_path_all` | Session |
| `session` | `CompileSession::compile_path_mapped` | `cli_compile_session_compile_path_mapped` | Session |
| `session` | `CompileSession::compile_path_mapped_with_omissions` | `cli_compile_session_compile_path_mapped_with_omissions` | Session |
| `session` | `CompileSession::check_target` | `cli_compile_session_check_target` | Session |
| `session` | `CompileSession::compile_path_mapped_with_omissions_and_warnings` | `cli_compile_session_compile_path_mapped_with_omissions_and_warnings` | Session |
| `session` | `CompileSession::compile_path_ported_for_target` | `cli_compile_session_compile_path_ported_for_target` | Session |
| `session` | `CompileSession::compile_path_ported` | `cli_compile_session_compile_path_ported` | Session |
| `session` | `CompileSession::compile_path_for_build` | `cli_compile_session_compile_path_for_build` | Session |
| `session` | `CompileSession::source_graph` | `cli_compile_session_source_graph` | Session |
| `session` | `CompileSession::source_graph_base` | `cli_compile_session_source_graph_base` | Session |
| `session` | `CompileSession::params_of` | `cli_compile_session_params_of` | Session |
| `session` | `CompileSession::edit_design_token` | `cli_compile_session_edit_design_token` | Session |
| `session` | `CompileSession::retention_build` | `cli_compile_session_retention_build` | Session |
| `session` | `CompileSession::check_path_reusing` | `cli_compile_session_check_path_reusing` | Session |
| `session` | `CompileSession::symbols_json` | `cli_compile_session_symbols_json` | Session |
| `session` | `CompileSession::editor_symbols_json` | `cli_compile_session_editor_symbols_json` | Session |
| `session` | `CompileSession::excerpt` | `cli_compile_session_excerpt` | Session |
| `session` | `CompileSession::check_path_source` | `cli_compile_session_check_path_source` | Session |
| `session` | `CompileSession::check_path_source_with_overlays` | `cli_compile_session_check_path_source_with_overlays` | Session |
| cache | CachedFileUnit, FileLoad, file_load, parse_unit, intern_data_bytes | CliCachedFileUnit, CliFileLoad, cli_file_load, cli_parse_unit, cli_intern_data_bytes | Session and traversal |
| cx | CompileCx, empty, policy_root, is_verification_edit | CliCompileCx, cli_cx_empty, cli_cx_policy_root, cli_cx_is_verification_edit | Compilation |
| cx | held_contract_text, contract_text, design_text, has_design_overlay, advance_design_text | cli_cx_ plus method name | Compilation |
| cx | try_parse_cached, intern_cached_data_bytes | cli_cx_ plus method name | Borrowed session |
| cx | contract_key, missing_file_key, design_key | cli_ plus function name | Workspace lookup |
| retained | RetentionState, new, reuse, keep, verify, refused_fresh, keep_paths | CliRetentionState and cli_retention_ plus method name | Compilation |
| retained | retention_build_in, check_path_reusing_in, verifying | cli_ plus function name | Compilation |
| session | with_cx | cli_compile_session_with_cx | Session |

Run ./check.sh with the PORTING.md environment. Benchmark workload will compare
the same nested source path observations on optimized builds, recording paired
elapsed times and storage costs. No performance gate.
