# Element preparation

This group owns the single crate-private entry point and return type in
`contract/lower/src/nodes.rs`. There are no externally public items.
The table specifies the target interface. See coverage.csv for what runs.

| Rust | K | State and lifetime |
|---|---|---|
| `Lowerer::prepare_element(n, parent, arm, order, scope, locals, parent_tag)` | `cl_nodes` | One synchronous visit borrows the checked node, occurrence, parent path, scope and builder. K orders the requests to the groups in PLAN.md. A fatal refusal ends the visit before node publication. Recoverable errors stay ordered in the job. |
| `ElementStep<'n>` | `ClElementStep` from types.lsrk, returned by `cl_element_step` | The builder owns id. The generation owns tag, authored children and any replacement list. The step selects the list and carries enters, positioned, button_context, menu_parent, bounded, stacks, horizontal_flex, nav_place and rows until the caller restores its ancestors. |
| local `percent`, `run`, `has_image` | `cl_elements_percent`, `cl_elements_children` | Temporary expression and region walks borrow the generation. The first bad child belongs to the outer list. A column refusal precedes it. |
| binding and site assembly | `cl_elements_bindings`, `cl_elements_origin` | K selects winning row ordinals and corresponding origins in first-target order, recording competing styles. Sites and Plan retain published rows together. Scratch dies on return. |

The recursive caller and ancestor restoration in lib.rs belong to entry.
The job lends generation-local handles, with 0xffffffff for absence.
No pointer survives a call. A trap discards the private job.
The standalone check uses the lead's sibling record imports and joins
production files in sources.txt order. Run `./check.sh` with RUST_TREE,
LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR set.

The timing workload will compare optimized stable binding selection on
duplicate style and prop targets, using the same ordered inputs, checking
the output and alternating measurement order. Retain all raw pairs and
process peak memory. This isolates a single part of preparation.
