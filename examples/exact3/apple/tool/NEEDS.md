# Apple tool dependencies

After the compiler input audit, 15 partial rows total 8,022 Rust lines.
[SEAMS.tsv](SEAMS.tsv) tracks the 12 source rows. The three test rows
await device products, simulator service or app launch. Counts overlap.
Paths start under `apple/tool/src/build/` unless otherwise shown.

## Exact3 providers

| Type | Owning crate | K needed | Rows waiting | Lines |
| --- | --- | --- | --- | ---: |
| Plan | exact-plan | Borrow validated module package names and plan string rows for local selection. Use the provider under vendor/plan. Confirm the package iteration interface | native_views.rs, native_views/local.rs | 1,343 |
| Target | exact-module-schema | Target and local package resolution, including bundle contribution, framework aliases and selection. Use modules/schema and its local provider | native_views.rs, native_views/local.rs | 1,343 |
| ModuleSchema | exact-module-schema | A typed schema loan with module, operation and view lookup. The schema wire and row readers are under packages/vendor/modules/schema. Need complete local provider discovery for the build | native_views/local.rs | 1,017 |
| BundleContribution | exact-module-schema | Local provider contribution and receipt traversal | native_views/local.rs | 1,017 |

The packages writer now consumes the FieldDecl, TypeRef and StreamContract
loans for calls.rs (269 lines). No additional request remains for that row.
The packages writer keeps the existing provider projections. Do not fork
any of these layouts. The catalogue, snapshot, store, recipe, publication,
building, simulator and world job records belong to exact-apple-tool.

## Library and host boundaries

| Type or operation | Owner | K needed and availability | Rows waiting | Lines |
| --- | --- | --- | --- | ---: |
| Table, Value | toml | Manifest parse, edit, diagnostics and serialization. Use the identical 16-word reader in catalogue_inputs and world | catalogue.rs, catalogue_inputs.rs | 2,926 |
| Value, Deserialize | serde_json, serde | Compiler messages, metadata and simulator inventory. Use the base pull, fields and json providers for the Apple-owned schemas | catalogue.rs, catalogue_audit.rs, catalogue_inputs.rs, ../interactive.rs, ../simulator.rs | 4,529 |
| Sha256 | sha2 | Reuse the vendored digest provider and stream compression | catalogue.rs, catalogue_inputs.rs | 2,926 |
| File, Command, clonefile | std, libc | Opaque host handles and system calls. Apple tool owns request order, flags, fallback, lifetime and errors | catalogue.rs, catalogue_audit.rs | 1,667 |

## Requests after integration of 2eb275736a

The earlier row count is historical. See aggregate.csv for current
coverage. These requests describe ownership outside the Apple tool.

| Provider | Required loan or operation | Apple side |
| --- | --- | --- |
| contract | CompileSession, PortCompiled, SourceMap, manifest, declaration and ordered handler tags, retained through link | AtCompiledOrigin binds handles to one generation and preserves account and declaration refusal order |
| exact-diag | Materialize a located compiler or account failure with the original range | The session retains the first failure handle and source map |
| exact-delivery | DeliveryBootstrap validation with clock, trust floors, presence bits, grants, linked capabilities and exact refusal bytes | AtSignedBootstrap projects the validated fields. The Apple writer still needs the provider's complete parse and validation call |
| exact-loader and exact-plan | Decode Plan, derive LaunchSet, check guard_safe_pre_url and resolve | Distribution keeps the digest and encoded request table |
| exact-plan and exact-module-schema | Ordered live extension IDs, module and view bindings, Target, provider schema, grants and release receipt | AtProviderSelection references the retained tables and AtProviderSession checks receipt publication |
| exact-filesystem | Canonicalization, component traversal, file type, copy, unlink and directory handle ownership | AtResidentTree checks containment and orders the operations. The publication writer supplies the recursive traversal |
| base | Streaming JSON token and UTF-8 continuity across page boundaries | AtBytePage provides the logical byte offsets. Parsing across pages remains a separate provider task |
