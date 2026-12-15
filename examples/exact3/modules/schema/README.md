# exact-module-schema in Laser K

This is an experimental implementation at Exact3 fa6a2bcc. The table is the
interface plan. See coverage.csv and evidence.json for implemented scope.
Run `./check.sh` in this directory with the lane checkout, or add `bench`
for alternating release samples of the same Pascal slug inputs, elapsed
nanoseconds and peak process RSS. Compare medians after warmup. This is
a baseline only.

## Interface and ownership

The caller lends disjoint buffers for one call. K checks UTF-8 and allocates
within the loan, owns scratch, ordering, validation and diagnostic selection,
and publishes only a completed result. A negative capacity status permits
retry with a larger buffer. Discard unpublished work on a trap. Indices
are u32 and byte totals are u64. No slice escapes. No global mutable state.

Record names below identify logical rows. Public fields and enum variants
retain their Rust names and declaration order. Text uses byte ranges,
collections use ordered child ranges and references use document-local IDs.
A reader borrows rows from the named owner. Return values belong to the caller
after publication. Only the host performs filesystem operations. The local
workspace owns traversal, request order, completion checks and cache lifetime.
Until each row is implemented Rust retains the unported responsibilities.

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
| `ModuleSchema` | `MsModuleSchema` | schema document |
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

The differential and benchmark harness has 872 source lines. The adapter has 544 lines including its overlay installer. Data, generated bindings and K sources are excluded.
