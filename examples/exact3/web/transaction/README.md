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
| has_cold_interactive_handlers, has_virtualized_list, has_reactive_each | transaction_has_cold_interactive_handlers, transaction_virtualized, transaction_has_reactive_each | Transaction scans borrowed plan rows |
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
| activation_cache | activation_cache_eligible, transaction_cache and transaction_merge_flags own sorted keys, lookup and publication, hit and miss accounting, activation and shape bytes, and flag union. | Rust lends storage across calls, obtains provider output, retains the remaining opaque objects and captures and replays collection deltas. |
| region_tx | transaction_region_gate, transaction_region_plan, transaction_region_actions, transaction_guarded_split and transaction_active own eligibility and closure. transaction_constant_candidates, transaction_literal and transaction_folded select and render settled values. transaction_shapes, transaction_session_probe, transaction_session and transaction_bound select the session. region_tx_emit builds the patched HTML. transaction_region_errors writes the extraction and duplicate marker diagnostics. transaction_files_nav, transaction_files_read, transaction_files_modules and transaction_files_publish own document lookup, paths, replacement and import-map placement. | Rust invokes projection, route and engine settlement services, passes Oxc results, closes the templates, supplies import-map markup and collects the ranges and census records. |
| tx_lazy | transaction_timers_off visits timers, active bodies, gates and slot initializers. transaction_lazy_eligible checks plan facts. transaction_files_lazy selects input files, calls transaction_lazy_batch and publishes the ordered HTML and JS. transaction_single owns individual wrapping. | Rust supplies projected provider facts, asks exact_plan for frozen plan bytes for kept resources, and converts the file map on entry and return. |
| tx_opt | transaction_virtualized selects List nodes with a Virtualized property from borrowed binding columns. transaction_mutation_closure resolves sends and continuations. transaction_prune follows nonfolded derives and renders smaller records. transaction_url_map orders and quotes URLs. transaction_nav_rows selects roots and escapes their names for inline scripts. transaction_navigation_errors formats the failures. transaction_body_ops, transaction_route_name and transaction_expr_pure_static check code. tx_opt, transaction_apply_write, transaction_mutation_row, transaction_emit_cold_boot and the navigation writers emit bytes. | Rust still selects static keeps, assembles source tables, initial navigation, hoists and sibling registrations. Eight OnceLock slots preserve the static lifetime of K output, indexed by the three input flags. Every call runs K and checks the bytes. Plan::route_static_pages decodes page arguments. The static_pages provider expands dynamic patterns. Control hooks finish adoption. |
| tx_patch | transaction_wire_cold_patch, transaction_patch_anchor and transaction_patch_error own ordered edits and error bytes. | The caller lends distinct scratch, retries capacity refusal and takes the returned string. |
| tx_wake | transaction_maybe_defer_boot and transaction_boot_url select the boot, rewrite both artifacts, compute both paths and integrity, and return lengths. | transaction_files_publish inserts the boot file in K. The Rust caller presents Plan facts and sorted integrity pairs, marshals DeferredBoot and takes the returned HTML and integrity entry. |

WEB_TRANSACTION_BOOT, WEB_TRANSACTION_VALUE and WEB_TRANSACTION_NAV
hold the corresponding marker bytes. The full nav handler remains in Rust.
The frozen WebTxDoc and WebActivationCache declarations are imported from
the lead. The full key and return values travel as scalar and slice
arguments. There is no separate shared DeferredBoot declaration.

## Publication files

The [web map](../shared/file_map.lsrk) defines WebFile. The group
imports it once in the joined transaction source via 00_imports.lsrk.
The isolated build hard-links the same module into its temporary
directory, staging the same bytes across devices. The Rust boundary imports [flat and unflat](../shared/adapter/file_map.rs)
through the private workspace. Both crossings preserve binary bodies.
Each K operation loads its own path index and byte arena. Only a
successful store replaces the flat result. A short output retries
with a larger loan. A missing file and an empty file are distinct.

A split converts the map once on entry and once on return, even for a
later error. K tests navigation markers, reads current document bytes,
computes module paths in navigation-first order and inserts the module
set. Both the wake helper and the cold publisher use the same K write
operation. The latter also finds the last head closer, falls back to
the last inline opener and splices the import-map markup. The caller
records K's returned range with the provider's digest. A missing anchor
leaves the last successful version in place, including any boot module.

The lazy root takes the flat file list and a separate ordered set of
requested paths. For each path K looks up the shared row, copies its body
into a snapshot and remembers the request ordinal. Missing paths and
binary documents are skipped. An insertion may shift later rows, so K
uses the ordinal to recover the original path from the request bytes.
After the batch returns, K publishes accepted rows in order, then stores
the entire map. The adapter has no pending-file loop or path lookup.
transaction_documents remains available as a direct key-merge utility.

## Ownership and failure

A cache belongs to one build. Its sorted index has five words per row.
The first four delimit the key, activation and shape in an append-only
byte pool. The fifth identifies a provider value. A four-word header
counts entries, hits, publications and committed bytes. K compares the
whole key, including the 32-byte digest, optional values, sized collections
and full-width arm indices. A probe never inserts. Duplicate publication
preserves the old value. A short loan leaves the committed prefix intact.
The original fixed-key functions remain available for existing consumers.

WebTransactionBody and WebTransactionInstruction have one declaration in
walk.lsrk. K owns their stacks, visited sets and instruction lists. A
mutation continuation gets a fresh traversal with a persistent mutation
mask. A folded derive ends a separate field walk. One unprojected read
prevents that record from being pruned. The caller lends flattened plan
columns, string bytes and code. The shared build uses [order](order).

The inner batch takes one byte store and exclusive end offsets. K skips
invalid documents. It allocates candidate IDs, hashes, modes, offsets
and sizes in local arenas. The caller lends three info words, a leader
and four result words per input plus disjoint temporary and result bytes.
Each accepted row names the input index, HTML offset, HTML length and
optional JS length. A positive JS length means that a 54-byte path and
the JS follow that HTML. Duplicate paths emit once. A negative status
discards the entire draft. On capacity refusal (-1) the adapter grows
the buffers and starts again. A zero-row batch leaves the file list unchanged.
The publisher commits in row order after success only.

## Reproduction

Source the lane environment and set RUST_TREE to the pinned checkout
if LANE_ROOT is unavailable. From this directory run these commands
sequentially. They use CARGO_TARGET_DIR for scratch and never edit the
reference. Run the default check last to retain its complete evidence.

```sh
bash check.sh build
bash check.sh differential
python3 -B oracle/plan_bench.py
bash check.sh bench
bash check.sh integrated
bash check.sh
```

The first command needs no Rust source. The differential command
compares the committed vectors with the pinned private bodies, runs
laser test, checks the native ABI on generated inputs and replays
the predicates on native and wasm32. With shared arena imports the Wasm
linker requires its default stack. Nine large replay-only byte buffers
use zeroed arenas of the same sizes. Each predicate gets an independent
export whose name, return status and boolean result are checked. The Plan benchmark uses the differential build before another release
build can replace its Rust dependencies. It writes [binding samples](plan-baseline.txt).
The two other timing commands write
[section samples](baseline.txt) and [publication samples](publication.txt).
The default checks the [mutation results](oracle/mutation-results.json).
Run `bash check.sh seeds` for this step alone. Each file has a digest
over the compiler pin, joined K including shared and vendor bytes, order,
probe code, recorded vectors, full replay and its [focused predicates](oracle/focus.py).
The full replay is the fallback, so changing a shared input can invalidate
several records. Missing or changed records require a new sweep. Each
uses seed 1, up to 40 faults and two workers. A worker first runs the
native predicates that reach the file. A survivor must also pass the
whole native probe. The [two equivalent edits](mutation-survivors.tsv)
are checked by file, line and replacement. No generated Rust comparisons
run inside a sweep.

The [review edits](oracle/audit.py) require a nonzero failing case
with ABI status zero. The edited files get new results when swept.
The [audit response](AUDIT-RESPONSE.md) distinguishes retained sites and
the original pin from the two sweeps performed for this round.

Before running adapted Rust the check verifies the six reviewed overlays against
[their hashes](oracle/adapter/overlay.json). It rejects a simulated default
answer at each call site and restoration of each shipping module.
For every entry in entries.rs it also rebuilds the overlay with just that
Rust body restored and requires rejection before Cargo compilation. Test-only
binding wrappers record each successful ABI call. The check requires the
[observed entry list](oracle/adapter/receipts.json) and repeats the matching
test with each call suppressed. For the file map, a second pass changes
the answer after a real K call. It requires a failing test or different
output files in each trial. The plan decoder and route-name predicate
have separate generated comparisons. The three error writers have
direct cases. These five entries have no receipt in the assigned tests.
Timing uses the generated binding without instrumentation. Unit and adoption
tests keep their assertions. A Node fixture's explicit temporary directory
is redirected to scratch. The default requires green focused and bake suites.
It runs routes and the entire web suite twice, first in a pristine copy
and then with the adapter. The [gate](oracle/adapter/gate.py) compares
the Cargo command, target inventory, counts, failed names and panic sites.
Missing results, different failures and unexpected Cargo errors fail the
check. Evidence keeps both raw statuses. Matching known failures cannot
earn a clean rung 3 result.

Native and Wasm bindings carry u32 slice lengths. The patch and wake
adapters check offsets and retry sizes before crossing. A request beyond
the ABI returns an explicit limit error. The differential checks size
arithmetic at the limit without allocating multi-gigabyte arrays. No
claim covers Rust strings or flat maps beyond this address range.

There are 2,603 lines of group production K, excluding vendor. The
harness and check script have 3,026 lines and the adapter has 1,271,
excluding generated bindings and vector data. Neither count earns
port credit. The test files remain Rust. The direct replay does not
simulate a full compiler, browser or publication. See [research](research.md)
for the boundary between direct vectors and tests over the mixed build.
