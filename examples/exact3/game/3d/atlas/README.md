# Local shadow atlas

The solids producer owns a sorted table of marker, lamp and spot keys.
K compares the same eight key fields and borrowed owner bytes as the
cluster bank. A caller keeps opaque owner handles alive until K retires
their rows. Each view has separate pending and uploaded tile buffers.

| Rust | K | Publication |
|---|---|---|
| LampShadow, local_shadow_list | g3_local_shadow_list | Register the marker before taking changes. |
| LocalShadows, MAX_SPOT_OUTER | G3LocalShadows, g3_atlas_config, g3_atlas_validate | Validate tile and texture powers, capacity and biases before enabling the hook. |
| State and Hooks | g3_atlas_sync, g3_atlas_visit, g3_atlas_pose | A tick change rolls poses forward. A reset replaces both endpoints. A missing bound socket suppresses a candidate. |
| fit_local_shadows, LocalShadowWork | g3_local_shadows_fit, G3LocalShadowWork | Fit one spot or six cube faces atomically. Publish reverse Z matrices, rectangles, key assignments and the dropped-light count. |
| frame_local_shadows, forget | g3_atlas_frame, g3_atlas_sync | Write binding 16 on a fresh frame or changed bytes. Retire only rows and buffers owned by that view. |
| LocalShadowFault, receiver text | G3LocalShadowFault, g3_atlas_text | Keep the comparison sampler unique and select either diagnostic independently. |
