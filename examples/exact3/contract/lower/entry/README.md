# Contract lowering entry

The table describes the interface, including pending work. See
[coverage.csv](coverage.csv) for implemented paths and [NOTES.md](NOTES.md)
for producer requirements. Build with `./check.sh` from this directory
in the port environment, with RUST_TREE pointing at the pinned checkout.

| Rust item | K counterpart | Owner |
|---|---|---|
| cx, StopMode (RetentionOnly, BeforeView, FirstRefusal) | ClStopMode, cl_cx_stops_at_retention, cl_cx_stops_before_view, cl_cx_stops_at_refusal | Job, optional tag or CL_NONE |
| LowerOptions (declared_views, stop, keep_design_scan, offered_design_scan, observe_icon_paths) | ClLowerOptions, cl_cx_from_options | Caller transfers views and scan to the fresh context |
| LowerCapture (icon_paths, retention, synthetic_candidates, rows, left, design_scan) | ClLowerCapture, cl_cx_take_capture | Receiver takes six handles after the body, even on refusal |
| LowerCx | ClLowerCx | Job lends to lowerer, restores before final diagnostics, drops uncaptured state |
| ComponentTier (Inline, Defs, Frames), default Defs | ClComponentTier, cl_component_tier_default | Caller, tags 0 through 2 |
| ComponentTier::compiles_defs, compiles_frames | cl_component_tier_compiles_defs, cl_component_tier_compiles_frames | Pure tier queries |
| LoweredPlan (Ordinary, Collection) | ClLoweredPlan | Recipient releases plan, optional encoded bytes and mapped sites together |
| lower, lower_inline, lower_at_tier | cl_lower, cl_lower_inline, cl_lower_at_tier | Job selects first refusal and Web |
| lower_all, lower_all_inline, lower_all_with_options | cl_lower_all, cl_lower_all_inline, cl_lower_all_with_options | Job selects capture, profile and tier. Warning recipient retains independent output |
| lower_admitted, lower_admitted_with_options | cl_lower_admitted, cl_lower_admitted_with_options | Caller lends manifest and root. Job may acquire an origin |
| lower_with_collection_port, lower_with_collection_port_mapped | cl_lower_with_collection_port, cl_lower_with_collection_port_mapped | Job selects unmapped or mapped with omissions |
| lower_with_collection_port_captured, lower_with_collection_port_finalizing_account | cl_lower_with_collection_port_captured, cl_lower_with_collection_port_finalizing_account | Origin owns finalization and encoding. Caller supplies account operation |
| lower_for_port_tier, lower_with_sites, lower_body, finish_lower_result | cl_lower_for_port_tier, cl_lower_with_sites, cl_lower_body, cl_finish_lower_result | One checked generation lends input, owns pending builder, releases on rejection or cancellation |
| Lowerer, DeclaredFont, FontUse, IMPLIED, style_row, prop_row | ClLowerer, ClDeclaredFont, ClFontUse, CL_IMPLIED, cl_style_row, cl_prop_row | Job owns indices, assembly, scope and element work frames. Builder owns committed rows |
| BASE_SCALE, MAX_REFUSALS, Vec<LowerError>::from | CL_BASE_SCALE, CL_MAX_REFUSALS, cl_err_one | Program tables and job diagnostic storage |
| package_line | cl_package_line | Pure band lookup |
| with_package_designs, join_package_designs | cl_with_package_designs, cl_join_package_designs | Design owner merges into application store and transfers result |
| package_references | cl_package_references | Design owner borrows folding and parameter identities, returns ordered errors |

The public modules and re-exports from other files keep the K names and
owners in the [crate table](../README.md). All records use the frozen
[declarations](../types.lsrk). A suspended job holds IDs into its generation.
No borrow across a call is stored in the job. Traps discard private state
and lose the exact charge. No adapter or oracle counts toward the port.
