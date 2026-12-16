# exact-module-schema in Laser K

This is an experimental implementation at Exact3 fa6a2bcc. The table maps the
public interface. See coverage.csv and evidence.json for the tested scope.
Run `./check.sh` from this directory to harvest Rust fixtures, compare
three K builds, test seeded faults, verify with Lean, execute Wasm and
link the original schema and receipts suites. Use `./check.sh bench`
for seven alternating pairs after warmup. The workload constructs
500,000 Pascal slugs. RSS covers the entire process.

Set `LASER`, `LASER_LEAN_CHECK` and `K_PIN` from the compiler environment.
`./check.sh k` builds and verifies both targets from the committed K
alone. The full check and benchmark also require `EXACT3_PIN`,
`RUSTUP_TOOLCHAIN=1.100.1` and `RUST_TREE` (or `EXACT3_BASE`). Cargo
runs locked and offline. Put Python 3, Node, kmutate and clang on PATH.
The diagnostic native trace accepts a C compiler override in `CC`.
On macOS the runner prefers the Apple clang reported by `xcrun` and
tests both native arms, including sanitizer startup. Set `SDKROOT` for
the first attempt. If linking fails the runner probes other installed
SDKs. A stuck probe times out after 60 seconds.

Outputs go to `SCHEMA_SCRATCH` or a new temporary directory printed at
startup. The full run writes `evidence.json` and `vectors.jsonl` there,
the standalone build writes `k-build.json` and the benchmark writes
`baseline.json`. Set `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to reuse
build caches. Integration replaces bodies only in a fresh scratch
workspace. The fixture writer rebases three filesystem roots to
`/fixtures` before framing strings. The linked adapter retains real paths.

The driver compares the committed corpus and extra host directory
orders with K. A Rust executable replays every committed row through
the generated native bindings. A second replay counts entries into
each schema function in a separate instrumented copy of the emitted C.
Both compare status and output bytes. The Rust suites use the original
uninstrumented K library. Its generated Rust bindings record a successful
return from each called K entry. Each test process gets a new directory
for these markers. The check requires named calls from the public
example, schema tests and receipts tests independently. The union must cover all
75 ms_ entries. The three public lease operations have a separate sibling
import test on all four arms and direct randomized binding checks.

The marker gate removes each observed marker in turn. It also rejects
the original Rust surface and a restored Rust export. A second gate
challenges one K answer at a time, then checks the public surface and
unmodified Rust suites for an observable change. For both TOML readers
the challenge changes a letter in a successful package ID, preserving
the schema shape. The control in oracle/hits.py installs the audit's
aliased Rust decoder and checks that the changed ID no longer reaches
the suite. A separate native build for each ABI entry calls K on a
fresh Rust success, then tests both returning the changed result and
substituting the original Rust bytes.

The full run compares fifteen entry points on one million generated
inputs each. The driver in oracle/grammar.inc uses a recorded seed
and prints the first mismatch, including the input. JSON reference
functions in the scratch driver take in-memory bytes in place of file
reads. The fixed vectors also exercise real filesystem behavior.
The grammar ledger calls status -2 “panic” because transfer maps
it to an adapter panic. All 121,577 such cases in this run are
intentional unsupported publication tags passed to ms_materialize.
The driver checks that status directly. No K trap is expected.

The historical review populations add three million comparisons.
oracle/review.inc generates the original Contract and TOML inputs.
oracle/review-cases.hex stores one bit per generated comparison, in
parse, module and protocol order, least significant bit first.
Set bits mark historical differences. The driver hashes the exact
input, verdict and Rust bytes for those indices and evaluates every
case, including the unmarked cases. Successful TOML responses are
materialized through K before comparing typed bytes.
A further 500,000 generated documents with seed 8888 exercise escaped
strings in non-string fields and the order of competing errors in each
TOML reader. This makes 19 million comparisons in all. This generator
reconstructs the reported classes of errors independently.

For the named faults oracle/mutants.py copies the changed definition
and every caller on its path to the entry under private names. The
native pass tries the committed vectors for each affected entry. A
changed response selects a witness to run under laser test. Every fault
must produce a separate failed test in a complete report. Private
boundary faults run their corresponding K test directly.

For a single sample run ./oracle/faults.sh toml.lsrk here. The seed is 1
with eight edits per changed core file and at most two jobs. The fast
stage runs a development build against committed answers and private
boundary tests. Remaining edits go through oracle/fault.py with the
three test arms. The runner checks an unchanged copy first. A compiler
rejection is recorded separately from a failed comparison.

oracle/sampled.json records the five current samples. The check hashes
the joined sources, vendors, vectors, test programs, scripts and compiler
pin. oracle/named.json and oracle/provider-trials.json hold the named
fault and provider evidence. The provider key follows its reachable K,
fixture inputs and consumer tests. Removing a current record forces
regeneration in scratch. oracle/prior-trials.json preserves the earlier
measurements and their original compiler pins for unchanged files, with
per-file source, public replay and private test fingerprints. The constant
Unicode table has no candidates. See AUDIT-RESPONSE.md for the new tests
and mutation-survivors.tsv for equivalent edits. Sampling is finite.

## Local Release for the CLI

[The CLI interface](EXPORTS.md) joins oracle/order followed by
oracle/cli-order. The optional library produces a tag 32 Release,
compact JSON, a counted inspection display and structured app.json
errors. It uses the same target and receipt fields as the Apple
provider. The host supplies plan extensions, files and resolver
completions. The CLI owns its command state and publication policy.

Use ./check.sh cli in the complete repository to regenerate
oracle/cli-fixtures.jsonl in scratch, run the CLI's K consumers on
the returned buffers and check the six new bindings. The full check
also runs these tests. Without the CLI tree the general check compares
the provider bytes directly with pinned fixtures. The dedicated cli
command requires the consumer tree. See cli-evidence.json for the
linked run. The K-only command checks the extension without Rust.
The optional joins leave the core ABI and the Apple API unchanged.

## Apple provider extension

[EXPORTS.md](EXPORTS.md) lists the stable types and operations for
apple/tool and contract/cli. Use the two sibling modules for lookup.
For a build, append oracle/provider-order to oracle/order. This keeps
the original library interface and its source digest independent of
the optional Apple build operations. The caller owns the request log
and the storage for each complete result. K publishes the workspace,
selects the target and contributions, and constructs the provider frame.
The Apple package writers consume that frame to produce their Swift
call and view code. Rust still supplies filesystem observations and
performs plan and build orchestration.

The full check also runs `./check.sh providers`. This stage uses the
apple/tool/packages production order from the same Laser checkout and
the original Apple Swift writers in the pinned Rust tree. The Rust
fixture generator in oracle/provider_fixture.rs runs only in scratch.
The provider stage writes provider-evidence.json next to evidence.json.
It checks the 37 generated schema_ bindings and requires a failed test
for each named fault in oracle/provider-mutations and for a separate
kmutate sample in each new file. The K-only command verifies the extended
library without a Rust tree and writes provider-k.json.
The Apple consumer test and the schema tests run in separate compilation
units so the common schema readers appear once per unit.

## Interface and ownership

The caller lends disjoint buffers for one call. K checks UTF-8 and allocates
within the loan, owns scratch, ordering, validation and diagnostic selection,
and publishes only a completed result. A negative capacity status permits
retry with a larger buffer. Discard unpublished work on a trap. Indices
are u32 and byte totals are u64. No slice escapes. No global mutable state.

The Pascal slug adapter lends at most 64 KiB at once. It repeats one
scalar for context and discards the overlap emitted by K. Structured
documents and their tapes still require contiguous loans. The generic
adapter saturates growth at u32::MAX and can panic if an input or result
exceeds that representation. This is a remaining difference from a
64-bit Rust allocation.

Record names below identify logical rows. Public fields and enum variants
retain their Rust names and declaration order. Text uses byte ranges,
collections use ordered child ranges and references use document-local IDs.
A reader borrows rows from the named owner. Return values belong to the caller
after publication. Only the host performs filesystem operations. The local
workspace owns traversal, request order, completion checks and cache lifetime.
The adapter lends schema data, decodes published output, converts returned
indices into Rust references and carries the Rust error types. It dispatches
filesystem requests, including metadata, directory iteration, reads and
canonicalization. Public algorithms call K at runtime. The named Ms records
below describe logical layouts encoded as spans. `fields.lsrk` gives their
field order and variant spellings. `rows.lsrk` validates loan framing.
Callers must supply the typed shape for the selected function. Only entry
points taking raw text accept untrusted syntax directly.

Host filesystem calls and dispatch remain in Rust for local modules,
Apple approvals and releases. See coverage.csv for the measured status
and outstanding work in each row.

`ms_materialize` takes a root tag and an already published K result.
K uses the shared string and number readers, indexes the publication,
and returns declaration-order binary rows. K handles omitted collections,
flattened protocol fields, variants, map pairs and view defaults.
For public typed Rust returns, the adapter copies fields using `Take`,
the inverse of `Loan`. No serde decoder runs on these results.

For pinned and local declarations, [MsSchemaLease](EXPORTS.md) keeps
the materialized schema and its companion payloads in the same K layout
across calls. The host holds the buffers and copies whole rows into
request frames. K looks up fields and publishes an updated workspace
after discovery. The resolver example forbids unpacking typed Rust
values while comparing declarations, inputs and diagnostics. Original public
types retain their derives for callers and the Rust reference tests.

Floating slots distinguish null from `inf`, `-inf` and `NaN`. The numeric
payload carries IEEE bits. Nonfinite comparisons treat NaNs as one
class. A 160-frame stack leaves space for all 128 Contract wrappers
and the enclosing declarations. External JSON still uses the shared
reader's depth check. The private publication format expects K output,
with its root tag and fields already valid. It is unsuitable as a
general JSON input API.

## Representation and limits

A loan row starts with a little-endian u32 byte count including its tag.
Tag 0 is absent. Scalar rows carry UTF-8, 64-bit payloads or a boolean.
Products and lists contain complete child rows. Tag 99 is raw input for
JSON readers, including invalid UTF-8. Output status -1 requests more
capacity, -2 signals an invalid ABI input and -3 minus the diagnostic
length represents a domain error or an explicit host request. Requests
are resumed with a completion log. Public return values never borrow the
temporary arenas. A Rust panic on an invalid package ID slice or
reversed manifest bounds becomes -2 in K. The adapter raises a panic
on that status. The comparison measures the panic outcome, without
requiring Rust's panic message.

The module declaration reader uses Contract's published raw lexer,
string decoder and reserved-name table. It reads the type expressions
accepted by the module schema into a bounded stack of wrapper tags and
indices. A separate local walker implements Plan's package extension
selection over slices. The published Plan implementation requires an
arena interface unavailable on Wasm. See `repro/plan_arena.lsrk`.

The shared TOML reader produces an event tape and decoded text.
K handles wide integer conversion, field types, defaults, enum maps,
flattened fields, predicate payloads and source spans. The shared
formatter consumes the reader's error code, byte offset and width.
Numeric conversion errors wait for the typed walk in sorted key order.
The formatter in vendor/toml/diagnostic.lsrk is copied unchanged from
base/toml. Snapshot 007 publishes the reader and position modules.
The port implements the schema entry points. It does not expose general
Contract or serde APIs. Wording and spans for untested malformed documents
remain a risk. Host paths must be UTF-8. Mutation results cover a finite
sample. See research.md for scope and earlier failures.

## Public mapping

| Rust item | K counterpart | State owner |
|---|---|---|
| `android::assemble_android_manifest` | `ms_assemble_android_manifest` | manifest writer |
| `closure::MAX_SIGNED_HEAD_BYTES` | `MS_MAX_SIGNED_HEAD_BYTES` | read-only data |
| `closure::SymbolRef` | `MsSymbolRef` | closure job |
| `closure::SymbolRef::package_id` | `ms_symbol_ref_package_id` | closure job |
| `closure::SymbolRef::symbol_name` | `ms_symbol_ref_symbol_name` | closure job |
| `closure::SymbolRef::kind_tag` | `ms_symbol_ref_kind_tag` | closure job |
| `closure::EmbedMode` | `MsEmbedMode` | closure job |
| `closure::EmbedMode::swift_module_alias` | `ms_embed_mode_swift_module_alias` | closure job |
| `closure::EmbedMode::xcframework_name` | `ms_embed_mode_xcframework_name` | closure job |
| `closure::ArtifactKind` | `MsArtifactKind` | closure job |
| `closure::ArtifactKind::as_str` | `ms_artifact_kind_as_str` | closure job |
| `closure::ArtifactPlan` | `MsArtifactPlan` | closure job |
| `closure::AppModulePlan` | `MsAppModulePlan` | closure job |
| `closure::LinkedSlice` | `MsLinkedSlice` | closure job |
| `closure::SurfaceEntry` | `MsSurfaceEntry` | closure job |
| `closure::ArtifactSurfaceSet` | `MsArtifactSurfaceSet` | closure job |
| `closure::ResolvedActivation` | `MsResolvedActivation` | closure job |
| `closure::EmbedClosure` | `MsEmbedClosure` | closure job |
| `closure::ResolvedClosure` | `MsResolvedClosure` | closure job |
| `closure::ClosureError` | `MsClosureError` | closure job |
| `closure::solve_closure` | `ms_solve_closure` | closure job |
| `closure::ContainmentViolation` | `MsContainmentViolation` | closure job |
| `closure::check_ota_containment` | `ms_check_ota_containment` | closure job |
| `closure::OfflinePreflightInputs` | `MsOfflinePreflightInputs` | closure job |
| `closure::PreflightError` | `MsPreflightError` | closure job |
| `closure::preflight_offline` | `ms_preflight_offline` | closure job |
| `codegen::GeneratedFile` | `MsGeneratedFile` | generator |
| `codegen::VocabEntry` | `MsVocabEntry` | generator |
| `codegen::ReachableTypes` | `MsReachableTypes` | generator |
| `codegen::ReachableTypes::is_empty` | `ms_reachable_types_is_empty` | generator |
| `codegen::reachable_types` | `ms_reachable_types` | generator |
| `codegen::generate_swift6` | `ms_generate_swift6` | generator |
| `codegen::generate_swift6_package` | `ms_generate_swift6_package` | generator |
| `codegen::swift_type` | `ms_swift_type` | generator |
| `codegen::generate_kotlin` | `ms_generate_kotlin` | generator |
| `codegen::generate_kotlin_package` | `ms_generate_kotlin_package` | generator |
| `codegen::generate_rust` | `ms_generate_rust` | generator |
| `codegen::generate_typescript_dts` | `ms_generate_typescript_dts` | generator |
| `codegen::generate_js_mock_harness` | `ms_generate_js_mock_harness` | generator |
| `codegen::generate_vocab_and_docs` | `ms_generate_vocab_and_docs` | generator |
| `codegen::generate_build_server_json` | `ms_generate_build_server_json` | generator |
| `codegen::pascal_slug` | `ms_pascal_slug` | generator |
| `digest::target_schema_digest` | `ms_target_schema_digest` | digest job |
| `digest::TargetImplInputs` | `MsTargetImplInputs` | digest job |
| `digest::target_impl_digest` | `ms_target_impl_digest` | digest job |
| `digest::sha256_hex` | `ms_sha256_hex` | digest job |
| `export::DECLARATION_KIND` | `MS_DECLARATION_KIND` | read-only data |
| `export::DECLARATION_SCHEMA_VERSION` | `MS_DECLARATION_SCHEMA_VERSION` | read-only data |
| `export::package_short_name` | `ms_package_short_name` | declaration writer |
| `export::export_declaration_json` | `ms_export_declaration_json` | declaration writer |
| `export::type_string` | `ms_type_string` | declaration writer |
| `android` | `android.lsrk` | module namespace |
| `closure` | `closure.lsrk` | module namespace |
| `codegen` | `codegen.lsrk` | module namespace |
| `digest` | `digest.lsrk` | module namespace |
| `export` | `export.lsrk` | module namespace |
| `local` | `local.lsrk` | module namespace |
| `predicates` | `predicates.lsrk` | module namespace |
| `support` | `support.lsrk` | module namespace |
| `ModuleKind` | `MsModuleKind` | schema document |
| `Target` | `MsTarget` | schema document |
| `Target::ALL` | `MS_TARGET_ALL` | read-only data |
| `Target::as_str` | `ms_target_as_str` | schema document |
| `Target::is_apple` | `ms_target_is_apple` | schema document |
| `DistributionProfile` | `MsDistributionProfile` | schema document |
| `DistributionProfile::as_str` | `ms_distribution_profile_as_str` | schema document |
| `ExecutionAffinity` | `MsExecutionAffinity` | schema document |
| `ContentionPolicy` | `MsContentionPolicy` | schema document |
| `CoordinatorPolicy` | `MsCoordinatorPolicy` | schema document |
| `StreamContract` | `MsStreamContract` | schema document |
| `ViewReplayPolicy` | `MsViewReplayPolicy` | schema document |
| `RecoveryKind` | `MsRecoveryKind` | schema document |
| `ReceiptClass` | `MsReceiptClass` | schema document |
| `ResourceKey` | `MsResourceKey` | schema document |
| `ResourceKey::new` | `ms_resource_key_new` | schema document |
| `TypeRef` | `MsTypeRef` | schema document |
| `FieldDecl` | `MsFieldDecl` | schema document |
| `ShapeDecl` | `MsShapeDecl` | schema document |
| `EnumDecl` | `MsEnumDecl` | schema document |
| `CallbackDecl` | `MsCallbackDecl` | schema document |
| `OperationDecl` | `MsOperationDecl` | schema document |
| `PublishedValueDecl` | `MsPublishedValueDecl` | schema document |
| `StreamDecl` | `MsStreamDecl` | schema document |
| `ViewCommandDecl` | `MsViewCommandDecl` | schema document |
| `ViewEventDecl` | `MsViewEventDecl` | schema document |
| `ViewDecl` | `MsViewDecl` | schema document |
| `GrantSpec` | `MsGrantSpec` | schema document |
| `ActivationKind` | `MsActivationKind` | schema document |
| `ActivationRoot` | `MsActivationRoot` | schema document |
| `BundleContribution` | `MsBundleContribution` | schema document |
| `SupportPredicate` | `MsSupportPredicate` | schema document |
| `TargetSupport` | `MsTargetSupport` | schema document |
| `SLICE_PREDICATE` | `MS_SLICE_PREDICATE` | read-only data |
| `TargetSupport::refusal_for_slice` | `ms_target_support_refusal_for_slice` | schema document |
| `CoordinatorDecl` | `MsCoordinatorDecl` | schema document |
| `SliceDecl` | `MsSliceDecl` | schema document |
| `SliceDecl::adapter_sources` | `ms_slice_decl_adapter_sources` | schema document |
| `ProviderDecl` | `MsProviderDecl` | schema document |
| `ModuleSchema` | `MsModuleSchema` row and `MsSchemaLease` | schema document or workspace loan |
| `SchemaError` | `MsSchemaError` | schema document |
| `ModuleSchema::from_toml` | `ms_module_schema_from_toml` | schema document |
| `ModuleSchema::validate` | `ms_module_schema_validate` | schema document |
| `ModuleSchema::provider` | `ms_module_schema_provider` | schema document |
| `ModuleSchema::default_provider` | `ms_module_schema_default_provider` | schema document |
| `ModuleSchema::slice` | `ms_module_schema_slice` | schema document |
| `effective_resources` | `ms_effective_resources` | schema document |
| `local::kotlin_package` | `ms_kotlin_package` | local workspace |
| `local::view_tag` | `ms_view_tag` | local workspace |
| `local::slug` | `ms_slug` | local workspace |
| `local::mac_framework_alias` | `ms_mac_framework_alias` | local workspace |
| `local::interface` | `ms_interface` | local workspace |
| `local::declaration` | `ms_declaration` | local workspace |
| `local::inputs` | `ms_inputs` | local workspace |
| `local::android_permissions` | `ms_android_permissions` | local workspace |
| `local::load` | `ms_load` | local workspace |
| `local::AppleAccess` | `MsAppleAccess` | access result |
| `local::apple_access` | `ms_apple_access` | access result |
| `local::Release` | `MsRelease` | release snapshot |
| `local::Release::check` | `ms_release_check` | release snapshot |
| `local::protocol_routes` | `ms_protocol_routes` | release snapshot |
| `local::release` | `ms_release` | release snapshot |
| `local::inspect` | `ms_inspect` | release snapshot |
| `predicates::PredicateOp` | `MsPredicateOp` | protocol document |
| `predicates::PredicateTerm` | `MsPredicateTerm` | protocol document |
| `predicates::ResponsePredicate` | `MsResponsePredicate` | protocol document |
| `predicates::ProtocolSchema` | `MsProtocolSchema` | protocol document |
| `predicates::ProtocolSchema::from_toml` | `ms_protocol_schema_from_toml` | protocol document |
| `predicates::ProtocolSchema::predicates_for` | `ms_protocol_schema_predicates_for` | protocol document |
| `predicates::ProtocolSchema::validate` | `ms_protocol_schema_validate` | protocol document |
| `predicates::evaluate_response_predicate` | `ms_evaluate_response_predicate` | protocol document |
| `support::DeclaredSupportStatus` | `MsDeclaredSupportStatus` | support table |
| `support::SupportRow` | `MsSupportRow` | support table |
| `support::HostSupportTable` | `MsHostSupportTable` | support table |
| `support::HostSupportTable::generate` | `ms_host_support_table_generate` | support table |
| `support::HostSupportTable::lookup` | `ms_host_support_table_lookup` | support table |
| `support::HostSupportTable::evaluate_declared_support` | `ms_host_support_table_evaluate_declared_support` | support table |

The root predicate re-exports and the local Apple and release re-exports use the same entries. SchemaError and ClosureError Display map to ms_schema_error_display and ms_closure_error_display. Derived traits use the row representation above.

The harness has 5,029 lines across check.sh and the top-level Rust,
include, Python, JavaScript and shell sources in oracle/. The adapter
has 1,083 lines including its overlay installer. Neither figure includes
data, K sources, generated bindings or the unmodified Rust test files.
