# Dependencies for contract-lower

Each request covers the missing end-to-end operation. Keep the owner’s K
declarations and reuse its published parts unchanged. No foreign record is
defined in lower. Paths below are relative to `contract/lower/src/`.
Counts use the group ledgers and overlap across requests.

| Type or operation | Owner | K needed | Waiting rows (lines) | Total |
|---|---|---|---|---:|
| `Expanded, Instance and Thunk` | contract-syntax | Complete lifted declarations including persistence, action injects and lifted actions, and the remaining binder and control paths. Preserve the lease and ordered errors. Publish checked formal bindings and call occurrences with the scoped body. | `anatomy.rs` (796), `anatomy/library.rs` (1141), `anatomy/platform.rs` (597), `anatomy/slot.rs` (663), `components.rs` (1455), `components_frames.rs` (772), `entry.rs` (617), `lib.rs` (1273), `nodes.rs` (1498), `params/rewrite.rs` (950), `sharing.rs` (806), `theme/retained.rs` (67), `theme/scan.rs` (1303), `var_tokens.rs` (1013) | 12,951 |
| `Materialized parameter probes and DesignSource metadata` | exact-forma | Provide the parsed name, kind, default, written range, metadata, spans and package home by original source handle. Feed selected dial readers and profile substitutions to the checked tuple, token, scale, unit and icon store. Retain the source spans for each failed override. | `params.rs` (1043), `params/rewrite.rs` (950), `var_tokens.rs` (1013) | 3,006 |
| `Wide original and expanded visits` | contract-syntax | Supply the inlined file, repeated original sites and pending children with u64 logical text and visit positions. Keep the active lease through each page. | `bundled.rs` (290), `fonts.rs` (526), `icon_svg.rs` (838), `icons.rs` (513), `sounds.rs` (228) | 2,395 |
| `Paged Plan string identity` | exact-plan | Intern one spelling across multiple byte windows and compare by range. Preserve the resulting string ID across writer calls. | `bundled.rs` (290), `fonts.rs` (526), `icons.rs` (513), `sounds.rs` (228) | 1,557 |
| `Streaming SVG and XML` | exact-svg-file | Resume a source and decoded event stream with u64 offsets, an element stack and paged text, path and error sinks. | `bundled.rs` (290), `icon_svg.rs` (838) | 1,128 |

## What is already available

The [guard reader](shared/guard_names.lsrk) now translates original
document IDs into one syntax normalizer workspace and calls the
owner's guard_root_resources. The attributes group can pass its result
directly to cl_routes_guard_row. No normalizer offset leaves the call.
The [checked expander](vendor/contract/syntax/shared/expand_views.lsrk)
now publishes instance and argument thunk tables, slot children,
value injection, ordinary lifted states and scoped loop variables.
Use cs_prepare_derives with cs_expand_prepared_tables and then
cs_expand_action_roots for checked and hygienic local actions. A
status of 4 still requires a supported producer. Discard that draft.

The vocabulary group uses the motion and paint providers for
transition properties, gestures and shadow parsing. Graphics uses
the animation and keyframe parser. The joined driver shares the
common definitions, qualifies the two differing private helpers
and exports the dataset calls. Color acceptance still requires the
actual color and profile context.

The [Plan builder](../../plan/EXPORTS.md) now publishes assembly,
code interning, string and type reservations, binding ranges and
finalized plan admission and encoding. Lower consumes code and binding
admission in [shared/admission.lsrk](shared/admission.lsrk). The
[CLI result](shared/cli_result.lsrk) admits and encodes the builder and
publishes the [mapped sites](shared/cli_sites.lsrk) for an accepted job.
The entry and elements groups still need the live declaration and view
writers. The collection encoders in [plan.lsrk](vendor/plan/shared/plan.lsrk)
now cover ordinary, paged and account declarations. See EXPORTS.md
for the caller loans and origin ordering.

[Forma](../../forma/EXPORTS.md) publishes parsing, package merge, aliases,
override selection and materialization. Lower exercises these in the
[design consumer](shared/design_test.lsrk). The
[probe checker](vendor/forma/shared/probe.lsrk) now populates the
fold result store from materialization. Check the error count before
reading the fold index.

[Component lookup](vendor/contract/types/shared/component_lookup.lsrk)
resolves component and child lexical frames. Use ct_infer_occurrence
with the actual occurrence, not a byte offset. A computed expression
without a check in that scope still needs the type checker.

[Kernel style](../../kernel/style/EXPORTS.md) publishes property
validation and CSS rendering, the scale evaluator, and both shadow
readers. The
`resolve` entry covers scoped theme colors, role names and first
diagnostics. The existing [collection bundle](collections/vendor/kernel/style/api.lsrk)
contains its complete implementation. Keep numeric and motion helpers
private to that sibling. The caller supplies the live profile table.

The lower checkout already vendors the syntax document, member lookups
and walk, the contract-types shared IDs, the Plan reader and opcode layout,
Forma name and measure helpers, and the kernel schema. These requests
concern their producers and consumers in the same live job. A projected
fixture cannot supply the checked generation to an unrelated builder.

The termination group now uses cl_emit_warnings. For a future direct
consumer, contract-syntax should expose the expression ID of a mapped
Span or populate that column in the mapped site table. The Rust caller
currently keeps the original span by handle. There are no remaining
partial termination rows charged to this request.
