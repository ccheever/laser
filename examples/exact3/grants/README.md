# Exact grants in portable K

Experimental interface at Exact3 fa6a2bcc. This table specifies the intended
port. See coverage.csv for implemented portions. The unmodified Rust crate
remains in production and is the reference for oracle/ (test code only).
No Rust is linked into K. Join files in dependency order to retain private
record identity (LLP 0041#language-priorities-for-the-next-ports).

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
| Origin {scheme,host,port}, new, origin_of | origin, origin_of | K canonical host bytes and port |
| PathPrefix new, covers, components, Display, namespace_refusal | path, covers, component, display, namespace_refusal | K normalized path with namespace |
| WindowsPath {drive,parts}, validate_component, parse, spelling, prefix | windows_component, windows_path, windows_prefix | K drive and component stack |
| HttpMethod {Get,Head,Post,Put,Patch,Delete,Options}, ALL, parse, as_str, Display | method bit 0..6, method_word | immutable declaration order |
| FetchTarget {Origin,Subdomains,Scheme,LocalNetwork}, admits_origin | target kind, target_covers | K grant row |
| Operation {Fetch,FetchMethod,WebSocket,FsRead,FsWrite,EnvRead,SqliteOpen,SecretKeep,StorageKv,NativeModule} | permits family, target, method or op | borrowed request |
| Grant {Fetch,FetchSubdomains,FetchScheme,WebSocket,WebSocketSubdomains,WebSocketScheme,FetchLocalNetwork,WebSocketLocalNetwork,FetchMethods,FsRead,FsWrite,EnvRead,SqliteOpen,SecretKeep,StorageKv,NativeModule}, family_name | grant row, family | K set, method and op sets distinct from unrestricted |
| GrantSet none, with, parse, is_empty, iter, permits, subsumes, map_fs | empty range, insert, parse, count, ordered rows, permits, set_covers, map_fs | K staged sorted set, resolver results borrowed |
| GrantSet kv_scopes, kept_secrets, readable_env, capability_specifiers | filtered rows and specifiers | K set projections |
| valid_name | valid_name | borrowed bytes |
| LOCAL_NETWORK, DEVELOPMENT, is_local_network, is_cloud_metadata, is_service_type | LOCAL_NETWORK, DEVELOPMENT, is_local_network, is_cloud_metadata, is_service_type | K address scratch |
| PRESENCE_PREFIX, PLATFORM_WORDS, Policy {UserPresence,BiometryAny,BiometryCurrentSet,DeviceCredential}, ALL, word, from_word, may_use_biometry | PRESENCE_PREFIX, platform, policy_word, policy, may_use_biometry | immutable tables |
| Presence {policy,optional,words}, line_words, has, line_presence, presence_words | presence, line_words, has, line_presence, presence_words | K ordered platform codes |
| process SPAWN, LOGIN, HOLD, SpawnTarget {Name,Path}, parse, admits | SPAWN, LOGIN, HOLD, spawn, admits | K checked target |
| process is_process_line, validate, admitting, spawns, login_variables, held_secrets, named_twice | process_line, validate, process projections | K scan in source order |
| sha256 Sha256 new, default, clone, update, finalize, sha256, hex_digest | sha_init, state copy, sha_update, sha_final, sha256, hex_digest | K digest words, pending block and byte total |
| subsumes fetch_target_subsumes, grant_subsumes, grant_set_subsumes, set_subsumes_grant, origin_covered_by_subdomains | target_covers, grant_covers, set_covers, set_covers_grant, under | K traversal, immutable rows |
| policy APP_PRINCIPAL, ALLOWED_INJECT_GLOBALS, RunnerEntitlement {cap,target} | app, globals, entitlement pairs | K constants and sorted pairs |
| CarrierBudgetSpec {max_calls,max_request_bytes,max_response_bytes,max_bytes_out,max_concurrent}, is_within_ceiling | budget values and presence mask, within | K budget map |
| PackageGrantConfig {inject_globals,allow_importers,grants,limits}, default | package ranges, default app importer | K policy |
| AppGrantPolicy {version,app,app_secret_presence,runner_entitlements,packages,limits}, empty, parse_json, resolve | v1 policy, parse_json, resolve | K decoded text, ordered tables and queues |
| ModuleGraphInput {packages,edges}, ResolvedPolicy policy, allowed_imports, grants_for_principal, allows_capability_binding, package_budget, app_budget | graph, resolved rows, principal lookup, binding, budget | K published policy and graph closure |
| StoreCeiling {app,runner_entitlements,limits}, validate_ota_ceiling | store policy view, ota | K ordered violations |
| ApprovedDeployRecord {ibc_sha256,compile_policy_digest,resolved_policy_digest}, from_artifacts, verify_module_load | approval, verify_load | K three 32-byte digests |
| DiffEntry {scope,detail}, PolicyDiff {added,widened,content_changed,narrowed,removed}, requires_human_approval, is_empty, diff_resolved, canonical_grant_label | diff rows, approval mask, count, diff, label | K category order and text |
