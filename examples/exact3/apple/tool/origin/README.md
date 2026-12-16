# Apple tool origin group

This is the interface and ownership plan for the nine paths in the origin row of
[GROUPS.tsv](../GROUPS.tsv). See [coverage.csv](coverage.csv) for implementation
status. The lead owns the shared layouts in [types.lsrk](../types.lsrk).

| Rust item in build | K interface | Owned state and lifetime |
|---|---|---|
| account_origin::selected, select, select_in | at_selected, at_origin_select_in | The selection job holds the compile and manifest replies until it publishes a record, absence or the first refusal. |
| account_origin::record, unsupported | at_origin_record, at_origin_unsupported, at_origin_lacking, at_origin_account_message | K reads borrowed auth fields, scopes, grants and plan predicates in order. The caller adopts only successful output bytes. |
| account_origin::C_HEADER, DELIVERY_HOOKS, START, hooks, startup | at_origin_assets, at_origin_startup | K holds static text and builds the filtered registry, declarations and ordered source list. The build owns final buffers. |
| account_origin::archive, link, entitle, transport | at_origin_product_archive, at_origin_auth_link, at_origin_entitle, at_origin_entitlement, at_origin_transport | The link job holds arguments, sign-in choice and XML through host writes and derq completion. |
| origin::Target, Origin | AtOriginTarget, AtOrigin | The source owner lends standalone directory and compile-only state. The build retains envelope, range, collection and optional sign-in record through linking. |
| origin::compile, compile_in, compile_for_build, compile_for_build_in | at_origin_compile | Contract owns session, plan, map and compiler errors. K orders provider calls and target validation before dispatch. |
| origin::admit_ios_collection, Origin::select, window_refusal, view_prefix | at_admit_ios_collection, at_origin_select, at_origin_publish, at_origin_message, at_origin_view_prefix | K chooses the first failure or publishes the selected handles. Selection lends drawer and checked envelope results. |
| origin::collection_declaration_range | at_origin_range, cli_span_byte_range | K derives UTF-8 byte bounds while the map lends source text. |
| origin_product::Probe, build, build_probe | AtProbe (planned handle), at_origin_build | The qualification job validates options and borrows probe name and source through the product request. |
| origin_product::build_target_origin_archive, build_target_origin_archive_with_options | at_build_target_origin_archive | K orders recipe, command, artifact and registry requests. Catalogue and core lend command and archive results. |
| origin_product::product_archive, archive, command | at_origin_product_archive, at_origin_command, at_origin_directory | K selects the unit, output path and ordered arguments. The host releases process resources after completion. |
| origin_product::RESOURCE, START, link, identifiers, startup | at_origin_assets, at_origin_link, at_origin_startup | K chooses entries and resource path. Build owns the envelope until write completion and adopts emitted text and paths. |

## Current boundary

The table describes the interface and intended lifetime of each object.
All nine rows remain partial. K decides when to accept a record, validates
and emits the bytes, builds the source and command lists, and checks a
private candidate before updating the published handles. No K window
escapes its call. A short write returns the negative required length.
Discard any partial bytes before retry. The record writer reserves
`i64::MIN + 1` for an invalid loan and `i64::MIN + 2` for a control
character. The returned grant order preserves nonadjacent duplicates.

In the joined experiment K also reads envelope and registry bytes, checks
eight selection queries and reads live symbols. The Rust bridge projects
plan columns. Swift gesture hooks, dialog and back guard providers, a
hover scan, the account partition, Contract compilation, manifest and
target checks still use Rust. The host owns sessions, buffers, paths,
outer product and diagnostic objects, catalogue calls, artifact reads,
processes, files and cleanup. Rust still supplies static constants to
other consumers. The probe name and source travel as byte loans. The
caller stores the selected account and envelope until the link finishes.

The group has 540 production K lines in seven files, excluding unchanged
providers. Scaffolding has 405 Rust lines in oracle/adapter, 530 Rust
harness and measurement lines, 864 Python lines, 125 K test lines,
11 JavaScript lines and 26 shell lines. These counts exclude generated
bindings, copied sibling projections and data. See [NOTES.md](NOTES.md)
for the handoff.

## Reproduction

Run from this directory in the sourced environment. Supply LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and
RUST_TREE pointing to the pinned workspace. The lane supplies defaults.
Cargo uses its locked offline graph. All overlays go under the target.
The normal entry runs every stage and writes [evidence.json](evidence.json).
It propagates broad failures even when the reference fails identically.

| Command | Work |
|---|---|
| `./check.sh` | Build, harvest and compare, run native and Wasm checks, verify seeded faults, join providers, run unmodified tests and negative controls, compare full library and CLI table, run isolated faults. |
| `./check.sh build` | Release static library and bindings with Lean, without Rust sources. |
| `./check.sh quick` | Three native arms using committed vectors. |
| `./check.sh sweep` | Force the bounded kmutate sweep. The ordinary check reuses its receipt only for an identical compiler and replay image. |
| `./check.sh joined` | Focused unmodified tests with symbols, selection, admission and origin joined in the lead's order. |
| `./check.sh linked` | Diagnostic using the standalone archive after build. |
| `./check.sh bench` | Primary transport predicate workload, 21 alternating pairs of one million calls. |
| `./check.sh record-bench` | Construct the same 90-byte owned sign-in record on both arms, including the bridge and a separate allocation counter run. |
| `./check.sh record-bench reserved` | Test and time the experimental single-write buffer reservation. |

The positive adapter contains no bypass switch. Only the separate
negative overlay can restore an original method. The controlled archive
fixture replaces the external Cargo completion in both of its copies.
The ordinary linked tests use the real host providers. The broad library
runs exclude the test which attempts to signal PID 1. The dependent table
uses a short relative temporary path for its local sockets. The reference
tree is never patched. Keep shipping Rust in place.
