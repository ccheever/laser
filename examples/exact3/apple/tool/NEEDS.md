# Apple tool dependencies

At e8e8008207 the 15 partial rows cover 8,051 distinct Rust lines.
[SEAMS.tsv](SEAMS.tsv) tracks the 12 source rows with Rust-held boundaries.
The other three are integration tests awaiting fixture coverage, an
isolated simulator or the pinned Bun version. Counts below overlap. Paths start under
`apple/tool/src/build/` unless otherwise shown.

## Exact3 providers

| Type | Owning crate | K needed | Rows waiting | Lines |
| --- | --- | --- | --- | ---: |
| Plan | exact-plan | Borrow validated module package names and plan string rows for local selection. Use the provider under vendor/plan. Confirm the package iteration interface | native_views.rs, native_views/local.rs | 1,343 |
| Target | exact-module-schema | Target and local package resolution, including bundle contribution, framework aliases and selection. Use modules/schema and its local provider | native_views.rs, native_views/local.rs | 1,343 |
| ModuleSchema | exact-module-schema | A typed schema loan with module, operation and view lookup. The schema wire and row readers are under packages/vendor/modules/schema. Need complete local provider discovery for the build | native_views/local.rs, native_views/calls.rs | 1,286 |
| FieldDecl, TypeRef | exact-module-schema | Recursive child traversal, typed Swift input, encoding and view layout on provider rows | native_views/calls.rs | 269 |
| StreamContract | exact-module-schema | Stream binding and pump contract on a validated operation | native_views/calls.rs | 269 |
| BundleContribution | exact-module-schema | Local provider contribution and receipt traversal | native_views/local.rs | 1,017 |

The packages writer keeps the existing provider projections. Do not fork
any of these layouts. The catalogue, snapshot, store, recipe, publication,
building, simulator and world job records belong to exact-apple-tool.

## Library and host boundaries

| Type or operation | Owner | K needed and availability | Rows waiting | Lines |
| --- | --- | --- | --- | ---: |
| Table, Value | toml | Manifest parse, edit, diagnostics and serialization. Use the identical 16-word reader in catalogue_inputs and world | catalogue.rs, catalogue_inputs.rs | 2,926 |
| Value, Deserialize | serde_json, serde | Compiler messages, metadata and simulator inventory. Use the base pull, fields and json providers for the Apple-owned schemas | catalogue.rs, catalogue_inputs.rs, ../interactive.rs, ../simulator.rs | 4,301 |
| Sha256 | sha2 | Reuse the vendored digest provider and stream compression | catalogue.rs, catalogue_inputs.rs | 2,926 |
| File, Command, clonefile | std, libc | Opaque host handles and system calls. Apple tool owns request order, flags, fallback, lifetime and errors | catalogue.rs | 1,439 |
