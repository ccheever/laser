# Dependencies for contract-lower

Each request covers the missing end-to-end operation. Keep the owner’s K
declarations and reuse its published parts unchanged. No foreign record is
defined in lower. Paths below are relative to `contract/lower/src/`.
Counts use the group ledgers and overlap across requests.

| Type or operation | Owner | K needed | Waiting rows (lines) | Total |
|---|---|---|---|---:|
| `Expanded, Instance and Thunk` | contract-syntax | Populate the published expansion, caller and thunk tables for general uses, including arguments, slots, substitutions, lifted declarations and ordered errors. Lower consumes the published owners and structural expression equality. | `anatomy.rs` (796), `anatomy/library.rs` (1141), `anatomy/platform.rs` (597), `anatomy/slot.rs` (663), `components.rs` (1455), `components_frames.rs` (772), `params/rewrite.rs` (950), `sharing.rs` (806), `theme/retained.rs` (67), `theme/scan.rs` (1303), `var_tokens.rs` (1013) | 9,563 |
| `Folding` | exact-forma | Run the checker from materialized design and probe IDs and populate the published fold tables for each override, including diagnostics. | `anatomy/slot.rs` (663), `components.rs` (1455), `motion.rs` (506), `params.rs` (1043), `theme.rs` (1227), `theme/bind.rs` (459), `theme/packages.rs` (492), `theme/rows.rs` (1211), `theme/scheme.rs` (91), `var_tokens.rs` (1013) | 8,160 |
| `Scope component lookup and inference` | contract-types | Resolve component scopes and perform checked inference for an occurrence under the active lexical bindings. | `components.rs` (1455), `handlers.rs` (172), `match_view.rs` (831), `theme/scan.rs` (1303), `warnings/counts.rs` (481) | 4,242 |
| `Theme role or color conversion` | exact-kernel-style | Enter a scoped theme, resolve a color or role and return its admitted value and first diagnostic. | `theme.rs` (1227), `theme/bind.rs` (459), `theme/scan.rs` (1303) | 2,989 |
| `Route guard root resources` | contract-syntax | Expose cs_guard_root_resources on the original guard condition and file. Return the referenced names for one interned predicate, preserving the file generation. | `routes.rs` (1327) | 1327 |
| `CollectionPlan` | exact-plan | Check the ordinary, paged or account declaration and return the first refusal or encoded table after the account callback. | `origin.rs` (781) | 781 |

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
writers. The collection-specific operation remains with Plan.

[Forma](../../forma/EXPORTS.md) publishes parsing, package merge, aliases,
override selection and materialization. Lower exercises these in the
[design consumer](shared/design_test.lsrk). Forma also supplies the
fold result store and the checking stages. The remaining request is
for the connection from a materialized design to checked rows.

[Kernel style](../../kernel/style/EXPORTS.md) publishes property
validation and CSS rendering, the scale evaluator, and both shadow
readers. Use the linked bundle with `value scale shadows`. Lower
still needs to route effective values and handle unsupported codecs,
profile references and diagnostics. Keep the bundle separate from the
flat build, which already embeds numeric and motion helpers.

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
