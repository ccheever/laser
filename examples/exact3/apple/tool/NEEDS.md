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
