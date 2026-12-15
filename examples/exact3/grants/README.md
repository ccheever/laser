# Exact grants in portable K

This experimental port targets Exact3 fa6a2bcc. K implements the nine
source modules. The two Rust test files stay in Rust and supply replay
inputs. All eleven files run through the integration harness. See
[coverage.csv](coverage.csv) for per-file evidence and
[research.md](research.md) for limitations. Shipping Rust is unchanged.
The [independent audit response](AUDIT-RESPONSE.md) lists the regression
inputs and the checks for each finding.

## Reproduction

Run `./check.sh` from this directory with `LASER`, `LASER_LEAN_CHECK`,
`LASER_CACHE_DIR`, `CARGO_TARGET_DIR` and `RUST_TREE` set to absolute
paths. Select the pinned Rust toolchain. Set `K_PIN` or `LASER_PIN`
to the compiler commit for an unpacked binary. The compiler and Rust
identities observed in the last complete run are in [evidence.json](evidence.json).
Run `./check.sh build` to build K with no Rust tree. The default command
collects inputs in a scratch copy and checks the
recorded answers against the original locked crate. It joins the K files
in `order`, builds and verifies the library with Lean, checks native and
Wasm results, runs the mutation checks and tests the Rust adapter. A
successful run writes `$CARGO_TARGET_DIR/grants-check/evidence.json`.
The [committed snapshot](evidence.json) records a clean run of the complete check.
Logs, generated bindings, compiled objects and staged workspaces stay under
`$CARGO_TARGET_DIR/grants-check`. Cargo runs offline with the reference toolchain.
On the provisioned Mac the script detects the older compatible SDK from
the package receipt. An explicit SDKROOT takes priority. Wasm runs in
Node with a 1 MiB linker stack. The URL comparison locates the pinned
url 2.5.9 test data through offline Cargo metadata and verifies its hash.
The driver resolves the physical temporary directory and compares both
exact-secrets suite counts against an unmodified build on the same host.

Every full run checks the committed UTS 46 data byte for byte against the
locked Rust libraries. It compares K and Rust origins for every Unicode
scalar in two label positions and for 1,136,367 generated labels. The K
boundary also rejects all 2,048 surrogate encodings. The other native
sweeps include 7,524 generated JSON diagnostics. These comparisons
supplement the committed replay vectors and require no network access.

The full run compares [one seeded driver](oracle/adapter/grammar.inc)
compiled against both implementations. It streams one million results
per group for origins, paths, presence, process lines, grant specs and
JSON policies. It also compares one million byte sequences for UTF-8
validation and SHA-256. A mismatch reports the case and input.

[Adapter checks](oracle/adapter/ownership.py) compare all nine staged
source files with their [reviewed hashes and K call lists](oracle/adapter/delegation.json).
When the bridge changes, review those differences before updating the
manifest. The checker substitutes each original Rust module and requires
its rejection. It then omits each required K call in turn using test-only
bindings. The unmodified unit test executable must pass first. Each
injected failure must identify the omitted entry and its error code.
All non-test builds use the original generated bindings.

The vendored text file matches `base/snapshot/006`. Every mode checks
its published hash and compares it with the latest sibling snapshot
when available. A standalone export needs only this directory.

`./check.sh replay` runs the native test arms against recorded vectors
only. `./check.sh bench` runs the paired SHA-256 workload once. Neither
shortcut publishes evidence.

## Extra audit checks

With the same tool environment, `python3 oracle/trace.py` builds the
joined replay, instruments a scratch copy of its emitted C and reports
unreached functions. This checks entry coverage only. It runs independently
of the release, sanitizer, Pilot and Wasm comparisons.

For a file-by-file fault sweep, set `LASER_SOURCE` to the compiler source
checkout at the commit in the evidence and put `kmutate` on PATH. Build
the probe once outside this directory. It links the compiler's Pilot
library and runs every K test with a fresh state, stopping on failure.
Each copy joins its own source and packs the committed Rust vectors.
The loop records each report even when the tool exits 1 for survivors.

```bash
export PYTHONDONTWRITEBYTECODE=1
export GR_PILOT="$CARGO_TARGET_DIR/pilot-grants"
mkdir -p "$CARGO_TARGET_DIR/mutations"
python3 oracle/make_probe.py "$LASER_SOURCE" "$GR_PILOT"
while read -r module; do
    report="$CARGO_TARGET_DIR/mutations/$(basename "$module").tsv"
    if [[ $module == vendor/* ]]; then report="$CARGO_TARGET_DIR/mutations/base-text.tsv"; fi
    kmutate "$module.lsrk" --root "$PWD" --jobs 2 --seed 1 --max 40 --out "$report" \
        --run 'python3 oracle/km.py' || test -s "$report" || exit 1
done < order
```

[Run totals](oracle/mutation-runs.tsv) and [replay outcomes](oracle/mutation-replay.tsv)
identify the source and test revisions. The [remaining changes](mutation-survivors.tsv)
have individual equivalence arguments. The 108 curated mutations in the
full gate separately require the same nonzero vector ID on all three arms.

## Interface and ownership

Names below use the gr_ prefix, omitted in the K column for readability.
Inputs are borrowed UTF-8 byte slices, binary for hashing. Indices and
lengths are u32 and byte totals u64. K stages results and owns all
validation, ordering, deduplication and allocation within supplied space.
Publish only successful results. A short loan is a refusal and a retry
starts afresh. A trap discards the unpublished job with unknown cost.
There is no suspended work or shared mutable state. The embedding caller
retains input storage, supplies actual path resolutions and graph data,
and releases output storage. No file, network or credential I/O occurs.

| Rust public item | K counterpart | State owner |
|---|---|---|
| Origin {scheme,host,port}, new, origin_of | origin, origin_of, origin_text, origin_request, origin_size, origin_complete | K canonical host bytes and port |
| PathPrefix new, covers, components, Display, namespace_refusal | path, covers, normalized components, display, namespace_refusal | K normalized path with namespace |
| WindowsPath {drive,parts}, validate_component, parse, spelling, prefix | windows_component, windows_path, windows_prefix, public_prefix | K drive and component stack |
| HttpMethod {Get,Head,Post,Put,Patch,Delete,Options}, ALL, parse, as_str, Display | method bit 0..6, method_word | immutable declaration order |
| FetchTarget {Origin,Subdomains,Scheme,LocalNetwork}, admits_origin | target kind, target_covers | K grant row |
| Operation {Fetch,FetchMethod,WebSocket,FsRead,FsWrite,EnvRead,SqliteOpen,SecretKeep,StorageKv,NativeModule} | permits family, target, method or op | borrowed request |
| Grant {Fetch,FetchSubdomains,FetchScheme,WebSocket,WebSocketSubdomains,WebSocketScheme,FetchLocalNetwork,WebSocketLocalNetwork,FetchMethods,FsRead,FsWrite,EnvRead,SqliteOpen,SecretKeep,StorageKv,NativeModule}, family_name | grant row, family | K set, method and op sets distinct from unrestricted |
| GrantSet none, with, parse, is_empty, iter, permits, subsumes, map_fs | empty range, insert, position, parse, count, ordered rows, permits, set_covers, map_fs | K staged sorted set, resolver results borrowed |
| GrantSet kv_scopes, kept_secrets, readable_env, capability_specifiers | next, specifier, hash_grants | K set projections |
| valid_name | valid_name | borrowed bytes |
| LOCAL_NETWORK, DEVELOPMENT, is_local_network, is_cloud_metadata, is_service_type | LOCAL_NETWORK, DEVELOPMENT, is_local_network, is_cloud_metadata, is_service_type | K address scratch |
| PRESENCE_PREFIX, PLATFORM_WORDS, Policy {UserPresence,BiometryAny,BiometryCurrentSet,DeviceCredential}, ALL, word, from_word, may_use_biometry | PRESENCE_PREFIX, platform, policy_word, policy, may_use_biometry | immutable tables |
| Presence {policy,optional,words}, line_words, has, line_presence, presence_words | presence_push, line_words, has, line_presence, presence_words, presence_public | K ordered platform codes or unrestricted words |
| process SPAWN, LOGIN, HOLD, SpawnTarget {Name,Path}, parse, admits | SPAWN, LOGIN, HOLD, spawn, admits, target_admits | K checked target |
| process is_process_line, validate, admitting, spawns, login_variables, held_secrets, named_twice | process_line, validate, process projections | K scan in source order |
| sha256 Sha256 new, default, clone, update, finalize, sha256, hex_digest | sha_init, state copy, sha_update, sha_final, sha256, hex_digest | K digest words, pending block and byte total |
| subsumes fetch_target_subsumes, grant_subsumes, grant_set_subsumes, set_subsumes_grant, origin_covered_by_subdomains | target_covers, grant_covers, set_covers, set_covers_grant, under | K traversal, immutable rows |
| policy APP_PRINCIPAL, ALLOWED_INJECT_GLOBALS, RunnerEntitlement {cap,target} | app, globals, entitlement pairs | K constants and sorted pairs |
| CarrierBudgetSpec {max_calls,max_request_bytes,max_response_bytes,max_bytes_out,max_concurrent}, is_within_ceiling | limit nodes, within, ceiling | K budget map |
| PackageGrantConfig {inject_globals,allow_importers,grants,limits}, default | package ranges, default app importer | K policy |
| AppGrantPolicy {version,app,app_secret_presence,runner_entitlements,packages,limits}, empty, parse_json, resolve | v1 policy, document, resolve_policy, typed | K decoded text, ordered tables and queues |
| ModuleGraphInput {packages,edges}, ResolvedPolicy policy, allowed_imports, grants_for_principal, allows_capability_binding, package_budget, app_budget | graph, resolved rows, allowed_imports, principal, binding, budget | K published policy and graph closure |
| StoreCeiling {app,runner_entitlements,limits}, validate_ota_ceiling | store policy view, ota | K ordered violations |
| ApprovedDeployRecord {ibc_sha256,compile_policy_digest,resolved_policy_digest}, from_artifacts, verify_module_load | approval, verify_load | K three 32-byte digests |
| DiffEntry {scope,detail}, PolicyDiff {added,widened,content_changed,narrowed,removed}, requires_human_approval, is_empty, diff_resolved, canonical_grant_label | diff, diff_category, diff_has, label, row_text | K category order and text |

## Storage contract

The K files share private records from `types.lsrk`. The joined library
uses no Rust implementation. It exposes scalars and disjoint slices.
The Rust-facing adapter materializes the public Rust types for its callers.

* `gr_public_prefix` takes the public drive byte and FF-terminated UTF-8
  parts. A u64 count is checked before conversion and before each part
  is read. K returns `gr_NONE` for a missing part and the Rust method
  restores the out-of-bounds panic. `gr_target_admits` accepts either
  constructed variant without applying the text parser a second time.
* `gr_parse` writes eight u32 words per grant and stores referenced bytes in
  `t`. The low result word counts rows. A nonzero high word gives the error
  length. A high word of u32::MAX refuses insufficient storage or invalid
  input encoding. Pass only the published row prefix to `gr_permit_rows`,
  `gr_compare` and `gr_next`. The latter filters by family, with zero
  selecting POSIX paths for the resolver. `gr_realized` consumes one reply.
* `gr_resolve_policy` takes a v1 policy and a JSON pair of package hashes
  and importer-to-target lists. Start with four zero cursor words. K
  allocates sorted nodes in `j`, decoded strings in `d`, grant rows in
  `rows` and their payloads in `t`. Supply `buf` large enough for the
  largest canonical label. Success publishes the root offset, advances
  the cursor and writes the compile and resolved SHA-256 values to the
  first 64 bytes of `dst`. On failure the cursor stays put. Discard the
  attempted append and retry with more space if the high word is u32::MAX.
* Query only a published root with its original storage. The 12-word node
  layout is in `json.lsrk`. A zero offset means absent. Append both
  versions to the same document for `gr_diff`. Its high word flags human
  approval and the low word counts output bytes. The text groups changes
  by category, scope and detail. `gr_ota` accepts store grant rows and a
  ceiling node with entitlement and budget children. Its output is an
  ordered sequence of refusals. FF separates records and FE separates
  fields. Neither byte can appear in a UTF-8 field.
* `gr_typed` accepts a three-word cursor, typed grant rows and a metadata
  document. The latter carries version, app count, entitlements, package
  counts and settings, limits and an independent presence map. See
  `oracle/adapter/engine.inc` for the transport. Without a graph it
  registers an existing snapshot or ceiling. With a graph it runs the
  same resolver and hashes as the schema path. Typed operation names
  use eight ASCII hexadecimal length digits followed by that many bytes.
  `gr_position` selects the insertion index or refuses a duplicate.
* `gr_origin_text` owns standalone URL parsing. The optional browser
  protocol starts from four zero words. `gr_origin_request` publishes
  the target length and wildcard flag. The caller keeps the target
  available while asking its executor for a size. `gr_origin_size`
  validates that size. Reacquire storage, copy the executor reply and
  call `gr_origin_complete` with the actual count. Phase 3 publishes,
  phase 4 refuses. No borrowed pointer crosses a request.
* The caller provides a 26-word state for incremental SHA-256. A copy
  clones all pending bytes, counters and digest words. Process queries
  return offsets into the original specification. Presence uses one u32
  for policy, optionality and up to four distinct platform keys in the
  strict grammar. `gr_presence_public` borrows FF-terminated strings for
  programmatically constructed values. The high word reports membership
  and the low word gives the byte count of the rendered line.

## Integration boundary

The staged workspace replaces eight modules, keeps the public Rust data
shapes and redirects the root module's behavior to K. GrantSet stores
the order K chose in a vector. The adapter materializes Rust collections,
returns references to published values, converts tagged rows and invokes
the supplied path callback in K traversal order. It passes graph and
policy metadata by value. Rust does no URL parsing, policy resolution,
hashing or diff classification on the K path. The browser protocol is
tested with replayed replies and malformed completions. The Wasm build
runs in Node without a live browser executor.

The oracle contains 2,638 source lines and the adapter 1,564, including
their scripts, the offline data extractor and replay helpers. The 51-line
driver and 643 lines of private K tests are separate. Manifests, lockfiles,
mutation data, vectors and generated bindings are excluded. No scaffolding
earns ported lines.
