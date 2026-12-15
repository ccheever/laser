# Contract anatomy

The table is the interface plan. The ledger lists executable coverage.
The lowering job owns input generations, lends stable interned name and span
IDs and supplies disjoint work and output arrays. K controls scratch cursors,
deduplication, refusal order and publication. A failed call publishes no
prefix. The job discards scratch on return and retains successful rows until
the last diagnostic, plan or snapshot reader releases them.

| Rust in anatomy | K counterpart | State owner |
|---|---|---|
| GROUPS | CL_ANATOMY_GROUPS, cl_anatomy_group | immutable vocabulary |
| rows_of, surviving | cl_anatomy_rows_of, cl_anatomy_surviving | tags lends IDs, K selects class rows |
| check | cl_anatomy_check | K records declaration, mark and style violations |
| param_lines, unknown_params | cl_anatomy_param_lines, cl_anatomy_unknown_params | params lends resolution, K selects refusal and warning locations |
| platform, platform::check | cl_anatomy_platform, cl_anatomy_platform_check | K owns viewport flow summaries, bindings and read order |
| ControlPart {node, mark, part, component, control} | ClControlPart, same fields | job retains pending button decisions |
| Lowerer::check_anatomy, button_part | cl_check_anatomy, cl_button_part | job owns library node and part maps, K publishes and consumes decisions |
| Described {parts, variants, library, chain}, described | ClDescribed, same fields, cl_anatomy_described | K selects ordered parts, variants and exported chains |
| library::STATES, Controls {refused, buttons} | CL_ANATOMY_LIBRARY_STATES, ClControls, same fields | immutable state names, job owns both error lists |
| library::literal, rows_naming, control | cl_anatomy_library_literal, cl_anatomy_library_rows_naming, cl_anatomy_library_control | K owns knob, namespace and accessible control checks |
| slot::UNFOLDED, denied | CL_ANATOMY_SLOT_UNFOLDED, cl_anatomy_slot_denied | K owns classification and reason |
| slot::chain, check | cl_anatomy_slot_chain, cl_anatomy_slot_check | K walks placements and emits ordered rows and refusals |
| slot::SlotChain {component, nodes}, SlotChains {chains, by_token} | ClSlotChain, ClSlotChains, same fields | snapshot owns node, row and token indices |
| slot::SlotChains::from_ir | cl_anatomy_slot_slot_chains_from_ir | K builds snapshot indices |
| slot::check_slots, reach | cl_anatomy_slot_check_slots, cl_anatomy_slot_reach | K owns touched closure, LIFO work and first failure per row |

Run `bash check.sh` in the port environment with RUST_TREE pointing at
the pinned Exact3 tree. `bash check.sh bench` measures the same token graph
on both optimized builds, reporting individual paired samples and peak RSS.
No speed threshold applies to this experiment.
