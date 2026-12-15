# Frame implementation order

The lead reserved frame in 039a9db75 after checking the coordinator's
tree. The job owns one solver instance. A child question suspends it.
The API keeps the typed tree view, spaces and fragment lists. The frame
keeps only the suspended question, owned handles and numeric progress.

| Rust surface | K operation | Responsibility |
|---|---|---|
| position_next, ask_positioned | gd_frame_next, gd_frame_contain, gd_frame_ask | Choose direct or forwarded entries, establish the containing block, request intrinsic or final child answers. |
| place_child, publish | gd_frame_flow, gd_frame_publish | Choose the shared first or last baseline, compute offsets and the scroll span, transfer the root to the release phase. |
| GridFrame construction and registry | gd_frame_new, gd_register_grid, gd_register_measured_grid | Choose child walk and initialize a fresh phase. |
| advance and step | gd_frame_step | Resume the outstanding operation, charge before work, delegate to the active group and select yield, question, refusal or answer. |
| collect and record_contribution | gd_frame_collect, gd_frame_contribution | Retain measurements and inline revisions until their consumer accepts them. |
| record_layout, place_fragment_with | gd_frame_record, gd_frame_forward | Queue an owned child, project overflow, process forwarded descendants and transfer each hold once. |
| Drop and pool hooks | gd_frame_drop, gd_prepare_grid_frame_for_pool | Retire only untransferred holds. Allow reuse only after the frame is empty. |
