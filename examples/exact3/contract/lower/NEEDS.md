# Dependencies for contract-lower

Each request covers the missing end-to-end operation. Keep the owner’s K
declarations and reuse its published parts unchanged. No foreign record is
defined in lower. Paths below are relative to `contract/lower/src/`.
Counts use the group ledgers and overlap across requests.

| Type or operation | Owner | K needed | Waiting rows (lines) | Total |
|---|---|---|---|---:|
| `Asm and Code` | exact-plan | Assemble and intern code in the active builder. Return the resulting code ID, string and type reservations and first refusal. | `atoms.rs` (265), `attrs.rs` (690), `collection.rs` (912), `dataset.rs` (761), `decorations.rs` (161), `expr.rs` (1352), `handlers.rs` (172), `match_view.rs` (831), `origin.rs` (781), `routes.rs` (1327), `sharing.rs` (806), `shorthands.rs` (1190), `states.rs` (807), `type_tokens.rs` (322) | 10,377 |
| `Design` | exact-forma | Parse merged package and application text with component aliases, retaining original locations and override probes. | `anatomy.rs` (796), `components.rs` (1455), `motion.rs` (506), `params.rs` (1043), `theme.rs` (1227), `theme/bind.rs` (459), `theme/packages.rs` (492), `theme/retained.rs` (67), `theme/rows.rs` (1211), `theme/scan.rs` (1303), `var_tokens.rs` (1013) | 9,572 |
| `Expanded, Instance and Thunk` | contract-syntax | Expose the expansion and parent instance handles, original and expanded visits, thunk owner identity and structural expression equality within a generation. Lower keeps its own index over these IDs. | `anatomy.rs` (796), `anatomy/library.rs` (1141), `anatomy/platform.rs` (597), `anatomy/slot.rs` (663), `components.rs` (1455), `components_frames.rs` (772), `params/rewrite.rs` (950), `sharing.rs` (806), `theme/retained.rs` (67), `theme/scan.rs` (1303), `var_tokens.rs` (1013) | 9,563 |
| `Folding` | exact-forma | Expose admitted tuple values, kinds, timing and icon results and the error for each override in that design. | `anatomy/slot.rs` (663), `components.rs` (1455), `motion.rs` (506), `params.rs` (1043), `theme.rs` (1227), `theme/bind.rs` (459), `theme/packages.rs` (492), `theme/rows.rs` (1211), `theme/scheme.rs` (91), `var_tokens.rs` (1013) | 8,160 |
| `Plan` | exact-plan | Admit and encode ordinary, paged and account plans after finalization. Preserve the refusal and the encoded byte range. | `attrs.rs` (690), `color_profile.rs` (54), `components.rs` (1455), `dataset.rs` (761), `fonts.rs` (526), `handlers.rs` (172), `match_view.rs` (831), `origin.rs` (781), `routes.rs` (1327), `sharing.rs` (806), `sounds.rs` (228), `theme/bind.rs` (459) | 8,090 |
| `StyleValue` | exact-kernel-style | Validate linked style, color, animation and length values by property with error details. Expose CSS rendering for accepted values. | `anatomy/library.rs` (1141), `anatomy/slot.rs` (663), `atoms/style.rs` (346), `collection.rs` (912), `dataset.rs` (761), `decorations.rs` (161), `part_colors.rs` (80), `shorthands.rs` (1190) | 5,254 |
| `BindingsRow` | exact-plan | Attach the ordered Plan cells to the active builder and return its admitted row range. Lower now uses the vendored plan_bindings_append and plan_bindings_read for staging. | `atoms.rs` (265), `attrs.rs` (690), `collection.rs` (912), `dataset.rs` (761), `decorations.rs` (161), `handlers.rs` (172), `shorthands.rs` (1190), `type_tokens.rs` (322) | 4,473 |
| `Scope component lookup and inference` | contract-types | Resolve component scopes and perform checked inference for an occurrence under the active lexical bindings. | `components.rs` (1455), `handlers.rs` (172), `match_view.rs` (831), `theme/scan.rs` (1303), `warnings/counts.rs` (481) | 4,242 |
| `Theme role or color conversion` | exact-kernel-style | Enter a scoped theme, resolve a color or role and return its admitted value and first diagnostic. | `theme.rs` (1227), `theme/bind.rs` (459), `theme/scan.rs` (1303) | 2,989 |
| `Design package and override materialization` | exact-forma | Produce parsed tables, apply the requested package bands and parameter replacements, and fold each probe while retaining original locations. | `params.rs` (1043), `theme/bind.rs` (459), `theme/packages.rs` (492) | 1,994 |
| `Column and scale::evaluate` | exact-kernel-style | Enumerate the kernel columns and evaluate calc products and length expressions in column order with the first failure. | `collection.rs` (912), `scale.rs` (209) | 1,121 |
| `CollectionPlan` | exact-plan | Check the ordinary, paged or account declaration and return the first refusal or encoded table after the account callback. | `origin.rs` (781) | 781 |
| `Style property and motion parser` | exact-motion | Parse a requested animation, transition or timing value and return its property IDs and diagnostic position. | `dataset.rs` (761) | 761 |
| `BoxShadows and TextShadow` | exact-kernel-style | Validate and link shadow values after substitution, including colors and serialization. | `scale.rs` (209) | 209 |

## What is already available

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
