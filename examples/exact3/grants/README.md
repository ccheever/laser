# Exact grants in portable K

This experimental port targets Exact3 fa6a2bcc. Six of nine source files
have complete K counterparts. The remaining files cover the public grant
interface, policy engine and JSON parser. Both Rust test files stay in
Rust and supply replay inputs. See [coverage.csv](coverage.csv) for the
per-file evidence and [research.md](research.md) for known differences.
The production Rust checkout is unchanged.

## Reproduction

Run these commands in the grants lane on the provisioned Mac.

```bash
source "$LANE_ROOT/lane-env.sh"
export RUST_TREE="$LANE_ROOT/rust"
cd "$LANE_ROOT/laser/examples/exact3/grants"
./check.sh
./check.sh bench
```

From another checkout supply `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`,
`CARGO_TARGET_DIR` and `RUST_TREE` as absolute paths. Supply `LASER_PIN` when
the compiler is outside a checkout and no KPORT pin file is available.
Run `./check.sh build` to build K with no Rust tree. The default command collects inputs in a scratch copy and checks the
recorded answers against the original locked crate. It joins the K files
in `order`, builds and verifies the library with Lean, checks native and
Wasm results, runs the mutation checks and tests the Rust adapter. A
successful run writes [evidence.json](evidence.json). Logs, generated C
and Rust bindings, compiled objects and staged workspaces stay under
`$CARGO_TARGET_DIR/grants-check`. Cargo runs offline with the reference toolchain.
Native test linking uses the installed MacOSX26.5 SDK. Wasm runs in Node.

`./check.sh replay` runs the native test arms against recorded vectors
only. `./check.sh bench` runs the paired SHA-256 workload once. Neither
shortcut publishes evidence.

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
| Origin {scheme,host,port}, new, origin_of | origin, origin_of, origin_text | K canonical host bytes and port |
| PathPrefix new, covers, components, Display, namespace_refusal | path, covers, normalized components, display, namespace_refusal | K normalized path with namespace |
| WindowsPath {drive,parts}, validate_component, parse, spelling, prefix | windows_component, windows_path, windows_prefix | K drive and component stack |
| HttpMethod {Get,Head,Post,Put,Patch,Delete,Options}, ALL, parse, as_str, Display | method bit 0..6, method_word | immutable declaration order |
| FetchTarget {Origin,Subdomains,Scheme,LocalNetwork}, admits_origin | target kind, target_covers | K grant row |
| Operation {Fetch,FetchMethod,WebSocket,FsRead,FsWrite,EnvRead,SqliteOpen,SecretKeep,StorageKv,NativeModule} | permits family, target, method or op | borrowed request |
| Grant {Fetch,FetchSubdomains,FetchScheme,WebSocket,WebSocketSubdomains,WebSocketScheme,FetchLocalNetwork,WebSocketLocalNetwork,FetchMethods,FsRead,FsWrite,EnvRead,SqliteOpen,SecretKeep,StorageKv,NativeModule}, family_name | grant row, family | K set, method and op sets distinct from unrestricted |
| GrantSet none, with, parse, is_empty, iter, permits, subsumes, map_fs | empty range, insert, parse, count, ordered rows, permits, set_covers, map_fs | K staged sorted set, resolver results borrowed |
| GrantSet kv_scopes, kept_secrets, readable_env, capability_specifiers | next, specifier, hash_grants | K set projections |
| valid_name | valid_name | borrowed bytes |
| LOCAL_NETWORK, DEVELOPMENT, is_local_network, is_cloud_metadata, is_service_type | LOCAL_NETWORK, DEVELOPMENT, is_local_network, is_cloud_metadata, is_service_type | K address scratch |
| PRESENCE_PREFIX, PLATFORM_WORDS, Policy {UserPresence,BiometryAny,BiometryCurrentSet,DeviceCredential}, ALL, word, from_word, may_use_biometry | PRESENCE_PREFIX, platform, policy_word, policy, may_use_biometry | immutable tables |
| Presence {policy,optional,words}, line_words, has, line_presence, presence_words | presence_push, line_words, has, line_presence, presence_words | K ordered platform codes |
| process SPAWN, LOGIN, HOLD, SpawnTarget {Name,Path}, parse, admits | SPAWN, LOGIN, HOLD, spawn, admits | K checked target |
| process is_process_line, validate, admitting, spawns, login_variables, held_secrets, named_twice | process_line, validate, process projections | K scan in source order |
| sha256 Sha256 new, default, clone, update, finalize, sha256, hex_digest | sha_init, state copy, sha_update, sha_final, sha256, hex_digest | K digest words, pending block and byte total |
| subsumes fetch_target_subsumes, grant_subsumes, grant_set_subsumes, set_subsumes_grant, origin_covered_by_subdomains | target_covers, grant_covers, set_covers, set_covers_grant, under | K traversal, immutable rows |
| policy APP_PRINCIPAL, ALLOWED_INJECT_GLOBALS, RunnerEntitlement {cap,target} | app, globals, entitlement pairs | K constants and sorted pairs |
| CarrierBudgetSpec {max_calls,max_request_bytes,max_response_bytes,max_bytes_out,max_concurrent}, is_within_ceiling | limit nodes, within | K budget map |
| PackageGrantConfig {inject_globals,allow_importers,grants,limits}, default | package ranges, default app importer | K policy |
| AppGrantPolicy {version,app,app_secret_presence,runner_entitlements,packages,limits}, empty, parse_json, resolve | v1 policy, parse_json, resolve_policy | K decoded text, ordered tables and queues |
| ModuleGraphInput {packages,edges}, ResolvedPolicy policy, allowed_imports, grants_for_principal, allows_capability_binding, package_budget, app_budget | graph, resolved rows, allowed_imports, principal, binding, budget | K published policy and graph closure |
| StoreCeiling {app,runner_entitlements,limits}, validate_ota_ceiling | store policy view, ota | K ordered violations |
| ApprovedDeployRecord {ibc_sha256,compile_policy_digest,resolved_policy_digest}, from_artifacts, verify_module_load | approval, verify_load | K three 32-byte digests |
| DiffEntry {scope,detail}, PolicyDiff {added,widened,content_changed,narrowed,removed}, requires_human_approval, is_empty, diff_resolved, canonical_grant_label | diff, diff_category, approval flag, byte count, label | K category order and text |

## Storage contract

The K files share private records from `types.lsrk`. The joined library
uses no Rust implementation. It exposes scalars and disjoint slices.
The Rust-facing adapter materializes the public Rust types for its callers.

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
  ordered sequence of refusals.
* The caller provides a 26-word state for incremental SHA-256. A copy
  clones all pending bytes, counters and digest words. Process queries
  return offsets into the original specification. Presence uses one u32
  for policy, optionality and up to four distinct platform keys.

## Integration boundary

The staged workspace substitutes K for local classification, presence,
process grants, SHA-256, subsumption and Windows paths. It also redirects
name validation, path construction, display and coverage, grant parsing,
permissions, filesystem mapping and the three name projections. The rest
of `lib.rs`, including the Rust data types and set constructors, and the
Rust policy engine and policy parser still run in that workspace. The
independent vector replay exercises K policy code. Full Unicode URL
normalization, all serde_json failure details and unrestricted
programmatic Rust policy construction remain outside the covered surface.

The oracle contains 1,575 source lines and the adapter 670, counted
separately with their scripts and K replay helpers. The 40-line check
driver, manifests, lockfiles, mutation data, vectors and generated
bindings are separate. None of this scaffolding earns ported lines.
