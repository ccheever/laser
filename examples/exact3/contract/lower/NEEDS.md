# Dependencies for contract-lower

Each request covers the missing end-to-end operation. Keep the owner’s K
declarations and reuse its published parts unchanged. No foreign record is
defined in lower. Paths below are relative to `contract/lower/src/`.
Counts use the group ledgers and overlap across requests.

| Type or operation | Owner | K needed | Waiting rows (lines) | Total |
|---|---|---|---|---:|
| `Expanded, Instance and Thunk` | contract-syntax | Extend cs_expand_checked_regions to slot children, lifted declarations, injections and use under local binders. Preserve the active lease, thunk captures, caller and ordered errors on the expanded path. | `anatomy.rs` (796), `anatomy/library.rs` (1141), `anatomy/platform.rs` (597), `anatomy/slot.rs` (663), `components.rs` (1455), `components_frames.rs` (772), `params/rewrite.rs` (950), `sharing.rs` (806), `theme/retained.rs` (67), `theme/scan.rs` (1303), `var_tokens.rs` (1013) | 9,563 |
| `Route guard root resources` | contract-syntax | Expose cs_guard_root_resources on the original file and predicate IDs in the shared document. Inline operation 6 accepts only normalizer workspace IDs. Return names from the original generation. | `routes.rs` (1327) | 1327 |

## What is already available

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

The two partial rows `termination/code.rs` (813) and
`termination/values.rs` (493) have no outstanding Rust type or callback
in the group notes. The NativeProps multiplication, empty callback count,
numeric edge cases, private math, join guards and mutation coverage are
local work in term. The remaining 1,106-line `termination.rs` row also
needs skip probes at the iteration and warning entry points.
