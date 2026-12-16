# Incremental compiler sessions

These are the interface targets for PLAN v1. The four source rows are
partial. [Coverage](coverage.csv) and [the measurements](research.md)
distinguish direct replay from the subset invoked by the Rust adapter.

## Ownership

* The session lends a seven-word counter block and three tables to K.
  K hashes, validates, searches, chooses a victim and writes its index.
  A miss charges the counter and reserves a key. Completion publishes a
  clean parse or cancels the reservation. The traversal can keep one
  private spill of up to 1,024 entries. The active table stores live
  path IDs. Each FileLoad pins its own evicted names and digests, even
  while a second traversal recycles IDs or the session clears its cache.
  Shared cache_tables selects the new occupants of the two affected slots.
  The adapter grows the backing on request, calls the parsers and moves
  or drops Arc payloads at the chosen indices. It remaps spans and
  supplies the file summary. K starts the traversal with CliFileLoad,
  binds the spill, interns each path and publishes valid data without
  another call from Rust.
* The context borrows the session for one compile. K selects overlay
  keys, builds the canonical parent join and searches the current map's
  key bytes. K owns sorted path and text ranges in the session. Extra
  overlays use a snapshot that is discarded when the check returns.
  The adapter still lends a Rust map to imports,
  edits and source loading, and obtains filesystem and policy results.
  It packs raw Unix path bytes for K's ordering and deduplication.
  Observation frames use disjoint suffixes. Pop the inner frame into the
  parent on both ordinary refusal and success.
* Retention consumes an offer at most once. K selects reuse, retention,
  stale state and scan invalidation. K keeps source paths in their original
  order and compares Debug bytes. The session binds the retained cell in K
  and offers its current row on every read. A mutable caller can replace
  the Rust Option between calls. The shared kept_rows module validates
  a checked loan, publishes the CliKept row and returns the payload IDs on
  reuse. K advances a session cursor beyond the offered generation.
  The Rust SDK exposes File identity and the checked pair at keep time.
  K borrows one opaque root and seals a local header for that pair.
  Rust still supplies structural comparisons, Forma parses, the full
  syntax and checked values, scans, captures and graph clones.
* Each ID is a borrowed or pinned reference. 0xffffffff means absent.
  A short loan leaves the old public root live. Supply more backing and
  retry. Discard unpublished work on a trap. Rust drives compiler callbacks
  in the integrated run. [The request interface](NOTES.md) exercises
  sequencing, cancellation and stale replies directly in K.

## Interface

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
| `session` | `CompileSession::retained` | `cli_session_kept_slot` | Session |
| `session` | `CompileSession::retained_mut` | `cli_compile_session_retained_mut`, `cli_session_kept_slot` | Session |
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
| cache | CachedFileUnit, FileLoad, file_load, parse_unit, intern_data_bytes | CliCachedFileUnit, CliFileLoad, cli_cache_start, cli_cache_acquire, cli_cache_transfer | Session and traversal |
| cx | CompileCx, empty, policy_root, is_verification_edit | CliCompileCx, cli_cx_empty, cli_cx_policy_root, cli_cx_is_verification_edit | Compilation |
| cx | held_contract_text, contract_text, design_text, has_design_overlay, advance_design_text | cli_cx_ plus method name | Compilation |
| cx | try_parse_cached, intern_cached_data_bytes | cli_cx_ plus method name | Borrowed session |
| cx | contract_key, missing_file_key, design_key | cli_cx_key_step and cli_ plus function name | Workspace lookup |
| retained | RetentionState, new, reuse, keep | CliRetentionState, cli_retention_new, cli_take_loan, cli_next_check, cli_save_checked | Compilation |
| retained | verify, refused_fresh, keep_paths | cli_retention_verify_bytes, cli_retention_refused_fresh, cli_capture_paths | Compilation |
| retained | retention_build_in, check_path_reusing_in, verifying | cli_ plus function name | Compilation |
| session | with_cx | cli_scope_open, cli_scope_finish | Session |

## Checks

Source the lane environment. From other checkouts set the variables in
PORTING.md including RUST_TREE, K_PIN, EXACT3_PIN and RUSTUP_TOOLCHAIN.
Use a fresh CARGO_TARGET_DIR for a new Rust pin. Run from this directory.

* `./check.sh` stages shared.lsrk and base snapshot 007, joins the modules
  in `order`, verifies and builds a release library. It regenerates the
  Rust vectors and compares them byte for byte before running the three
  test arms, Wasm32, targeted mutations, binding controls and generated
  byte and path comparisons. It runs the unchanged contract and
  exact-agent-mcp tests in a private copy with only the four source
  files adapted. It writes evidence.json even on integration failure.
  The inventory checks 86 sites and the digest of each rendered source.
  Replacing each of 75 binding results with its default must fail
  the linked control. The graph test runs the rendered method on both
  graph outcomes. The retained probe runs the rendered cell methods and
  checks a foreign root, disabled keep and session transfer. Some other template calls are tested directly.
  These probes cannot establish complete runtime ownership.
  The independent cache comparison runs four overlapping-load traces
  against the original Rust module, including a clear with live loads.
* `./check.sh --control` runs all failed names and the eight assigned
  cases against a separate unmodified copy of the pin. It preserves
  the Cargo exit code. See control.json and the raw logs under
  CARGO_TARGET_DIR/contract-session.
* `./check.sh --differential` skips integration and writes differential.json
  there. `./check.sh --k-only` uses committed vectors without a Rust build.
  `./check.sh --refresh` updates the vectors from the pinned source.
* `./oracle/mutate.sh cache cache_paths callbacks cx observe path_order retained session`
  samples 40 faults per implementation with kmutate and replays the
  committed cases in Wasm. Repeat for `overlays overlay_rows watch
  cache_loan cx_keys scope file_load leases storage kept_slot`. The import list has no executable statements.
* After a full check, run `python3 oracle/kept.py` to compare public
  retention calls against the Cargo release library with verification
  off and on. The script builds the staged CLI from the same optimized
  dependencies and writes paired timings to the scratch bench-kept.csv.
  Use `python3 oracle/kept.py --repeat` to rerun both existing binaries
  and write bench-kept-repeat.csv. Both runs also emit kept-trace.txt
  with the temporary directory replaced after the comparison.
* `./check.sh bench` prints raw nanoseconds for alternating pairs of
  10,000 nested observation turns and separate one-turn allocation counts.
  It also checks descending and mixed 20k, 40k and 80k path sets.
  See [paired times](bench-steer.csv) and [allocation requests](memory-steer.csv).

## Scaffolding

The scaffolding under oracle, including the Rust adapter, contributes
no ported source lines. The native join stages unmodified shared modules
and places the callback continuation in session_callbacks.lsrk once.
Use oracle/join.py to reproduce that split. The Wasm runner supplies the
98,376-byte production table in linear memory to respect the multi-module
linker's 64 KiB stack. All three other arms use the fixed local table.

The Cargo runner lists the selected integration cases, runs every case
except the known stack abort in one invocation, then runs that case
alone in a fresh process. Failure of either invocation fails the suite.
This preserves the original test body and the 2 MiB thread it creates.
The separate abort is reported alongside ordinary passed, failed and
ignored counts. See oracle/failures for the first failure and the
paired diagnostic excerpts.
