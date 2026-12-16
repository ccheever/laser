# Snapshot handoff

The ten rows use the physical sizes in the brief. The inventory in PLAN.md
counts one more line per file. The two ledgers describe the same 4,818
physical lines. No shared schema changes are required for these operations.

## For the lead

The snapshot check uses the group runner and its four-slot scheduler. It
stages the current shared/shared.lsrk and imports CliEntry, CliEntryDeclaration
and CliResult. The plan transport and JSON row writer come from agent.
The build uses the lead's unchanged base files. The aggregate check discovers
this group as a standalone check. To join the aggregate adapter, include the
snapshot install steps from oracle/adapter/integrate.py and register the
exports in the aggregate cli_k library. Keep the probe wrapper test-only.

Please publish the following operations on the same source generation as
the map. No column change is proposed.

* Manifest should supply ordered widgets, activities and optional watch,
  the lexical rank of each kind, a pinned declaration ID and the source
  path. Keep the manifest rejection and standalone member errors intact.
* Driver should return the loaded application or watch source, root, sites,
  compiled and decoded entry plan, target refusal and saved admission as
  one completion. An admission has to refer to the very source bytes used
  for that compilation. The publication test replaces the files in between.
* Bake should supply the bound refresh signature, typed immediate value or
  pending token and actual evaluated preview roots for requested dimensions.
  Drop refresh data before baking the application with a different instance.

Until those calls join, pipeline.lsrk takes completed rows and indices.
Its private-state tests use synthetic IDs and lexical ranks. It does not
load a manifest, dispatch the driver or retain a real graph lease. There
is no Rust adapter for this state machine or the declaration writer.

## What still prevents full rows

| Rust file | Remaining work and provider |
|---|---|
| snapshot.rs | Rust traverses File and Attr, resolves referenced styles, checks expression purity and emits source diagnostics. Needs parsed and checked files, tag lowering and manifest-admitted styles. |
| activities.rs | Rust still synthesizes and compiles the activity wrapper, locates the state slot, validates previews, serializes the pretty schema and registry and writes the output tree. Needs the manifest activity and driver plan with decoded slots. |
| entry.rs | Rust owns Declaration kind and source, parsing, file selection and loading, viewport, configuration, typed preview and wrapper construction, target checks, maps, warnings and plan publication. Needs manifest, driver, mapped sites and the same loaded sources through publication. |
| inline.rs | Rust filters families, boots BakedSession with NoData, supplies roots and children, owns the stack and formats the final rejection. Bake still needs the VM and data bindings to supply the evaluated tree. |
| paragraphs.rs | Rust expands components and checks caller retention, sibling context, live formats, background styles and error order. Needs expanded syntax with resolved style variants and diagnostic spans. |
| refresh.rs | Rust loads entries, binds and executes DataSource, inspects typed values, diagnoses nested mismatches and merges signatures and types into a copied app plan. The plan builder is available. The driver has to provide app and entry roots on compatible leases and bake has to supply typed completions. |
| values.rs | Rust evaluates literals and paint, colors, radii, gradients, class variants, overflow and family constraints. Needs checked style expressions and the lowered kernel rows for all alternatives. |
| activity_tests.rs | The standalone activity member and invalid manifest cases finish before any installed K operation. They require the source loader and manifest validator. |
| tests.rs | The standalone widget member, empty or invalid manifest, and watch recommendation limit cases need the corresponding loader and manifest paths. |
| publication_tests.rs | The one case reaches the K closure. Both skips and result substitutions for that operation cause it to fail. Rust still stages and changes the files and produces the final map. |

See evidence.json for the individual stock failures, adapter differences,
tests with no observed call and negative controls. No production test
source is edited. Unavailable producers and retained Rust logic are reasons
to keep the seven source rows partial.
