# Apple tool dependencies

The 18 partial rows in [SEAMS.tsv](SEAMS.tsv) cover 9,703 distinct
Rust lines at 549c1a092f. Counts below overlap. Paths start under
`apple/tool/src/build/` unless otherwise shown.

## Exact3 providers

| Type | Owning crate | K needed | Rows waiting | Lines |
| --- | --- | --- | --- | ---: |
| Plan | exact-plan | Borrow validated module package names and plan string rows for local selection. Use the provider under vendor/plan. Confirm the package iteration interface | native_views.rs, native_views/local.rs | 1,343 |
| Target | exact-module-schema | Target and local package resolution, including bundle contribution, framework aliases and selection. Use modules/schema and its local provider | native_views.rs, native_views/local.rs | 1,343 |
| ModuleSchema | exact-module-schema | A typed schema loan with module, operation and view lookup. The schema wire and row readers are under packages/vendor/modules/schema. Need complete local provider discovery for the build | native_views/local.rs, native_views/calls.rs, native_views/views.rs | 1,425 |
| FieldDecl, TypeRef | exact-module-schema | Recursive child traversal, typed Swift input, encoding and view layout on provider rows | native_views/calls.rs, native_views/views.rs | 408 |
| StreamContract | exact-module-schema | Stream binding and pump contract on a validated operation | native_views/calls.rs | 269 |
| BundleContribution | exact-module-schema | Local provider contribution and receipt traversal | native_views/local.rs | 1,017 |

The packages writer keeps the existing provider projections. Do not fork
any of these layouts. The catalogue, snapshot, store, recipe, publication,
building, simulator and world job records belong to exact-apple-tool.

## Library and host boundaries

| Type or operation | Owner | K needed and availability | Rows waiting | Lines |
| --- | --- | --- | --- | ---: |
| Table, Value | toml | Manifest parse, edit, diagnostics and serialization. Keep the 13-word base 006 input reader separate from the world's 16-word reader | catalogue.rs, catalogue_inputs.rs, world.rs, world_audit.rs | 4,376 |
| Value, Deserialize | serde_json, serde | Compiler messages, metadata and simulator inventory. Use the base pull, fields and json providers for the Apple-owned schemas | catalogue.rs, catalogue_inputs.rs, ../interactive.rs, ../simulator.rs | 4,301 |
| Sha256 | sha2 | Reuse the vendored digest provider and stream compression | catalogue.rs, catalogue_inputs.rs, catalogue_store.rs | 3,237 |
| File, Command, clonefile | std, libc | Opaque host handles and system calls. Apple tool owns request order, flags, fallback, lifetime and errors | catalogue.rs, catalogue_store.rs | 1,750 |
