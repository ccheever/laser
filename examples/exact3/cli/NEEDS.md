# CLI requests to dependency owners

Rows below are relative to `cli/src/ops/` except paths beginning with
`cli/`. Counts are Rust source lines. Dependencies overlap. A request
for a callable surface does not imply that none of its implementation
has landed. Continue using the owners' unchanged K where available.

| Owner | Type or service needed in K | Waiting rows | Lines |
| --- | --- | --- | ---: |
| contract | SourceMap and contract-syntax Span loans for compiled source paths and bytes, app root, tools, translations, node starts and authored handler, command, binding and resource locations | check_admit.rs, check.rs, release.rs | 1,999 |
| exact-plan | Plan loans for node types and parents, regions, arms, locale names and handler identities alongside the core-plan bytecode tables | check_admit.rs, check.rs, release.rs | 1,999 |
| exact-core-plan | AdmissionSite variants with stable IDs and iteration over refusals including empty sets. The bytecode group already supplies instruction decoding and native clipboard entry selection. | check_admit.rs, check.rs, release.rs | 1,999 |
| contract | CompileSession graph driver for mapped compilation, policy, migration, diagnostic projection and release. CLI uses the published key and overlay stores and target and editor request protocol from contract/cli/session. | check.rs, check_overlays.rs, release.rs | 1,610 |
| exact-module-schema | local Release and inspection result including structured manifest errors, alongside the vendored validator and printer | module.rs, release.rs | 1,379 |
| exact-apple-stamp | HostPackManifest, HostPartPin, SdkTarget and StampRequest object loans and stamp errors. CLI consumes the published event, label and signer-step decisions. | release.rs | 1,156 |
| exact-delivery | FaultRecord, SymbolArchive and EvolutionManifest decoded rows and failed lookups alongside vendored fault and evolution decisions | release.rs | 1,156 |
| exact-static-web | Settled compiler plan, prepared pages, asset cache transfer, output receipt and observed paths. The dev peer test uses web/publication with test handles. | release.rs, dev/server.rs | 2,047 |
| exact-macos, exact-js-ts-build | The complete app.ts and hoisted package probe set including missing candidates and the TypeScript visitor | dev/watch.rs | 332 |
| exact-macos, exact-apple-tool | Resident preflight and publication plus observed Mac generation builds, signed product and paths | dev.rs | 1,227 |
| exact-macos | MacosBuildOptions, package ReleaseOptions and typed BuildError completions | release.rs | 1,156 |
| exact-toolchain-api | Android SDK installation and staging result fields | release.rs | 1,156 |
| contract | WorkspacePolicy and Manifest authored diagnostics | release.rs | 1,156 |
| exact-core-link | Refusal and platform guidance requests with named targets and source identities | check.rs | 417 |
| contract | DiagnosticFix and edit rows for checked reports | check.rs | 417 |
| exact-diag | Diagnostic, Fix, Range and related-location transfer, including optional fields and lists alongside the vendored range helpers | check.rs, check_admit.rs | 843 |
| contract | format_source_at success including formatted bytes and refusal including diagnostic | fmt.rs | 168 |
| exact-session, exact-op | Session replay owner and Outcome projection for a CLI request | verify.rs, cli/src/build_why.rs | 143 |
| exact-toolchain | Update and catalog VerifiedCatalog successful replies, installed selection and provider errors | update.rs | 130 |
| exact-session-api, exact-session-web | BuildRecord lookup plus build_record::why result | cli/src/build_why.rs | 52 |

External serde_json failures in `cli/build.rs` (343) and
`cli/src/schema.rs` (123) remain CLI work. No dependency lane owns that
conversion. CLI does not publish substitutes for any type above.

## Owner references for the release history

* The operation owner defines outcome fields and replay commands in
  [op](op/README.md). [Session](../session/EXPORTS.md) owns the active
  replay state. CLI's session rows own their order through publication.
* [Contract](../contract/cli/shared.lsrk) owns CliCompileSession and
  CliCompletion. Its [session](../contract/cli/session/README.md) retains
  overlays and compiled results. [Plan](../plan/EXPORTS.md) owns the
  settled plan. CLI [admission](shared/admission_context.lsrk) borrows
  the map and plan through the final platform callback.
* [Delivery](../delivery/README.md) owns the fault and symbol archive
  decoders. [Module schema](../modules/schema/README.md) owns typed
  Release data, grants and protocol routes. Full decoding and exact
  errors remain open where only a handle is available.
* [Apple](../apple/EXPORTS.md) owns stamp and tool callbacks.
  [macOS](../host/macos/README.md) owns packaging. CLI orders host
  requests and retains the original admission context for rendering.
