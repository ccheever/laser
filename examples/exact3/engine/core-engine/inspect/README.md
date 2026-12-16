# Development inspection

The interface follows [PLAN](../PLAN.md). This table assigns ownership.
[Coverage](coverage.csv) records the implemented subset. All shared records
come from the lead's types.lsrk. Text crosses the interface as UTF-8 bytes.
A published engine lends one stable view for each synchronous read.

| Rust surface | K counterpart | State and release |
| --- | --- | --- |
| CanonicalCoreOptions, CanonicalCore, CoreEngine::canonical | CeCanonicalCoreOptions, CeCanonicalCore, ce_canonical | Inspect writes the EXC1 image and ordered diagnostic suffixes. The plan session contributes its own image and work. The recipient takes the result. |
| Place, Display::fmt, Declaration | CePlace, ce_place_fmt, CeDeclaration | Publication retains declaration names and places. Caller takes formatted text. |
| Compiled, new, with_refusal, with_session, for_verification, verification_with_refusal | CeCompiled, ce_compiled_new, ce_compiled_with_refusal, ce_compiled_with_session, ce_compiled_for_verification, ce_compiled_verification_with_refusal | Compiler owns the compile session. Inspect selects capture mode and retains accepted map handles. |
| Compiled::mapped, plan | ce_compiled_mapped, ce_compiled_plan | Compiled retains the directory, manifest, plan, locations and declarations through its last borrow. |
| CoreEngine::from_app, compiled, compiled_with_accounts, compiled_for_test | ce_from_app, ce_compiled, ce_compiled_with_accounts, ce_compiled_for_test | Inspect selects admission and fallback. Engine owns the resulting session and development state. |
| CoreEngine::read_development, walk, screen, state, state_schema | ce_read_development, ce_walk, ce_screen, ce_state, ce_state_schema | Inspect orders reads. Projection lends tables and plan observation supplies persisted values. Release the temporary number table after the read. |
| Detail, CoreEngine::detail | CeDetail, ce_detail | Development history retains each turn and old values until forget or engine drop. |
| CoreEngine::declared, source_place, located, enclosing_callers, development_locations, check_contract_revision | ce_declared, ce_source_place, ce_located, ce_enclosing_callers, ce_development_locations, ce_check_contract_revision | Inspect interns file names. Map owner retains extents. Host reads source bytes. |
| SelectionMount, CoreEngine::take_development_visits, scene, selection_scene, mounted, mounted_at, plain_mounts | CeSelectionMount, ce_take_development_visits, ce_scene, ce_selection_scene, ce_mounted, ce_mounted_at, ce_plain_mounts | Inspect owns the traversal stack, ancestry and work counter. Session lends child order and node data. |
| Exclusion, CoreEngine::excluded | CeExclusion, ce_excluded | Inspect selects the outermost missing arm, collects and orders reads. Snapshot lends active regions. |
| CoreEngine::replace_design_plan, replay_design_token | ce_replace_design_plan, ce_replay_design_token | Stage the replacement separately until session acceptance. The publisher keeps the old roots on refusal. |
| CoreEngine::pending_more, failure_read, forget_input_stamp_for_test | ce_pending_more, ce_failure_read, ce_forget_input_stamp_for_test | Session owns resources and failures. Scene owns the stamp. |

Run ./check.sh with the lane environment and RUST_TREE pointing at Exact3.
