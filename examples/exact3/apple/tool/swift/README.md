# Apple tool Swift generation

Experimental Swift group under [the build plan](../PLAN.md). The table
defines the interface before implementation. See coverage.csv for the
implemented subset. The shipping Rust build remains the reference.

| Rust in src/build | K | Ownership |
| --- | --- | --- |
| swift_hooks::scene_catalogue | at_scene_catalogue | Select the complete name into a caller loan. |
| optional_feature_archive_args | at_optional_feature_archive_args | K owns feature priority, spelling and ordered argument spans. |
| optional_feature_session_archive | at_swift_archive_result | The build owns the command and core artifact provider. Swift owns the missing artifact diagnostic. |
| DeliveryHooks, SwiftHooks and all fields | AtDeliveryHooks, AtSwiftHooks in types.lsrk | Build job holds the ordered child stores and lends one resolved record, image events and owner policy. |
| SwiftHooks::configure_window_hosts | at_swift_configure_window_hosts | Build lends plan presentations and keyboard decision. Windows owns ordered splits and detents. |
| SwiftHooks::has_acceptance, emit | at_swift_has_acceptance, at_swift_hooks_emit | K selects and orders fragments and owns the cursor through publication. |
| create_app_session, launch_hooks | at_create_app_session, at_launch_hooks | Build lends UTF-8 symbols and launch flags. |
| emit_image_loader_hooks, account_delivery_hooks | at_emit_image_loader_hooks, at_account_delivery_hooks | Build lends account policy text from origin. |
| IBEX_CARRIER_C_HEADER, TIER2_TEXT_C_HEADER, TIER2_STRESS_LAB_C_HEADER | at_swift_header | Immutable source bytes in K. |
| Reexports from window_hooks, gesture_hooks and stamp | Windows, controls and stamp providers | Providers retain their own selection logic and borrowed plan. |
| row_raster::WORKER_ENGINE_C_HEADER, WORKER_ENGINE_HOOKS, ROW_RASTER_HOOKS | at_swift_header, at_emit_row_raster_hooks | K owns static fragments. |
| row_raster_enabled, worker_engine_enabled | at_row_raster_enabled, at_worker_engine_enabled | K owns eligibility and override precedence, host supplies raw environment and file replies. |
| attach_row_raster_sources, attach_optional_bridges | at_attach_optional_bridges | Build lends the root and file observations. K orders the header and paths. |
| emit_row_raster_hooks, emit_row_raster_list_links | at_emit_row_raster_hooks, at_emit_row_raster_list_links | K owns raster selection and assembly. |
| sdui::bridge_include, swift_source, tree_view_swift_source, attach | at_sdui_attach | K joins paths and emits a bridge and ordered source names. |
| build_archive, link_if_selected | at_sdui_command, at_sdui_result | K selects the target, argv, first matching archive, diagnostic and link tail. Host performs process I/O. |

The caller provides private candidate storage. A negative writer result
requests more capacity. Discard the candidate on any refusal. On success
take exactly the returned prefix. Reclaim loans after the call. Offsets
and lengths use u32 and arithmetic on totals widens before publication.

Run ./check.sh in a sourced environment with RUST_TREE pointing to the
pinned tree. Run ./check.sh bench for matched scene catalogue selection.
