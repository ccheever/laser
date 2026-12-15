# Dependencies for contract-lower

Each request covers the missing end-to-end operation. Keep the owner’s K
declarations and reuse its published parts unchanged. No foreign record is
defined in lower. Paths below are relative to `contract/lower/src/`.
Counts use the group ledgers and overlap across requests.

| Type or operation | Owner | K needed | Waiting rows (lines) | Total |
|---|---|---|---|---:|
| `Expr` | contract-syntax | Read a node by ID with its children in authored order, literal bytes, operator, and span. Accept staged replacements, retaining the original occurrence through expansion. | `atoms.rs` (265), `atoms/style.rs` (346), `class.rs` (437), `collection.rs` (912), `decorations.rs` (161), `expr.rs` (1352), `motion.rs` (506), `origin.rs` (781), `params/rewrite.rs` (950), `shorthands.rs` (1190), `states.rs` (807), `svg.rs` (1490), `type_tokens.rs` (322), `var_tokens.rs` (1013) | 10,532 |
| `Attr` | contract-syntax | Read the name, value node, written flag and span of each ordered row, then apply edits by node ID. | `atoms.rs` (265), `atoms/style.rs` (346), `class.rs` (437), `collection.rs` (912), `decorations.rs` (161), `motion.rs` (506), `origin.rs` (781), `params/rewrite.rs` (950), `shorthands.rs` (1190), `states.rs` (807), `svg.rs` (1490), `type_tokens.rs` (322), `var_tokens.rs` (1013) | 9,180 |
| `File` | contract-syntax | Project declarations, views, function bodies, components and source spans by ID. Expose a checked visitor and apply staged edits without losing source identity. | `atoms.rs` (265), `class.rs` (437), `collection.rs` (912), `decorations.rs` (161), `expr.rs` (1352), `motion.rs` (506), `origin.rs` (781), `params.rs` (1043), `params/rewrite.rs` (950), `svg.rs` (1490), `var_tokens.rs` (1013) | 8,910 |
| `Asm and Code` | exact-plan | Assemble and intern code in the active builder. Return the resulting code ID, string and type reservations and first refusal. | `atoms.rs` (265), `collection.rs` (912), `decorations.rs` (161), `expr.rs` (1352), `origin.rs` (781), `shorthands.rs` (1190), `states.rs` (807), `type_tokens.rs` (322) | 5,790 |
| `Scope` | contract-types | Resolve a checked name in a lexical scope to its reference kind, ID and type. Support child scopes for locals and calls. | `atoms.rs` (265), `collection.rs` (912), `decorations.rs` (161), `expr.rs` (1352), `origin.rs` (781), `shorthands.rs` (1190), `states.rs` (807), `type_tokens.rs` (322) | 5,790 |
| `Ty` | contract-types | Return stable inferred type IDs and coercion information, including entity identity and carrier. Preserve failed inference separately from absence. | `atoms.rs` (265), `collection.rs` (912), `decorations.rs` (161), `expr.rs` (1352), `origin.rs` (781), `shorthands.rs` (1190), `states.rs` (807), `type_tokens.rs` (322) | 5,790 |
| `StyleValue` | exact-kernel-style | Validate linked style, color, animation and length values by property with error details. Expose CSS rendering for accepted values. | `atoms/style.rs` (346), `collection.rs` (912), `decorations.rs` (161), `shorthands.rs` (1190), `svg.rs` (1490) | 4,099 |
| `Checked` | contract-types | Expose checked shapes, ordered fields, references and the file before expansion in the same generation. | `expr.rs` (1352), `origin.rs` (781), `var_tokens.rs` (1013) | 3,146 |
| `BindingsRow` | exact-plan | Attach the ordered Plan cells to the active builder and return its admitted row range. Lower now uses the vendored plan_bindings_append and plan_bindings_read for staging. | `atoms.rs` (265), `collection.rs` (912), `decorations.rs` (161), `shorthands.rs` (1190), `type_tokens.rs` (322) | 2,850 |
| `Design` | exact-forma | Parse merged package and application text with component aliases, retaining original locations and override probes. | `motion.rs` (506), `params.rs` (1043), `var_tokens.rs` (1013) | 2,562 |
| `Folding` | exact-forma | Expose admitted tuple values, kinds, timing and icon results and the error for each override in that design. | `motion.rs` (506), `params.rs` (1043), `var_tokens.rs` (1013) | 2,562 |
| `infer_recording_ternaries` | contract-types | Enumerate nested occurrence, scope and optional Ty IDs at outer inference. Report failed inferences as entries. Rust pointers cannot identify nodes across the boundary. | `expr.rs` (1352) | 1,352 |
| `Column and scale::evaluate` | exact-kernel-style | Enumerate the kernel columns and evaluate calc products and length expressions in column order with the first failure. | `collection.rs` (912), `scale.rs` (209) | 1,121 |
| `CollectionPlan` | exact-plan | Check the ordinary, paged or account declaration and return the first refusal or encoded table after the account callback. | `origin.rs` (781) | 781 |
| `Plan` | exact-plan | Admit and encode ordinary, paged and account plans after finalization. Preserve the refusal and the encoded byte range. | `origin.rs` (781) | 781 |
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
