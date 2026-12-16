# Resident host preparation

This group covers the eight paths in coverage.csv. These are the intended
interfaces. The evidence and notes distinguish implemented calls from
pending providers. Production joins follow order after selection, seeds
and catalogue. Handles refer to the caller's job stores in ../types.lsrk.
The all-ones u32 is absent. A borrowed byte window expires on return.

| Rust item | K counterpart | Ownership |
| --- | --- | --- |
| prebuilt::links, registry | at_prebuilt_links, at_prebuilt_registry | K emits adjacent list rows, router and publisher into a private split frame. Selection lends the grid or handles the ordinary image. |
| digest | at_prebuilt_digest | K SHA-256 state and lowercase output |
| key, input_key, Identity, Identity.key | at_prebuilt_key, AtIdentity | The preparation owns the dependency closure, sorted identities, file and configuration frames and final key and SDK spans. Host supplies observations. |
| TRIPLE | AT_PREBUILT_TRIPLE | immutable deployment bytes |
| authored_inert | at_prebuilt_inert | K scans borrowed binding rows |
| status_observation | at_prebuilt_observation | K chooses extra definitions and accessibility sources |
| ResidentKind, Core, Calls, Canvas, CanvasCalls | AtResidentKind tags 0, 1, 2, 3 | value owned by preparation, absent payload |
| ResidentKind::for_plan, draws, calls | at_prebuilt_kind, at_prebuilt_draws, at_prebuilt_calls | selection borrows the image and returns its names or the first error |
| Recipe, Recipe::new, archive, rust_flags, swift_defines, ordinary_swift_flags | AtRecipe, at_prebuilt_recipe, at_prebuilt_archive, at_prebuilt_rust_flags, at_prebuilt_defines, at_prebuilt_ordinary | K chooses ordered bytes per kind. The consumer owns the published argument list. |
| swift_flag_selection | at_prebuilt_swift | K selects overlapping argument pairs |
| Building, Building.0, Drop | AtBuilding, at_prebuilt_release | one guard per private workspace, best effort removal once |
| prepare, prepare_for (Unix and fallback), Prepared, Prepared.host | at_prebuilt_prepare, AtPrepared | K preparation owns pending path, work, holder and lock. Catalogue retains input lock through verification. Publish after final rename. |
| stamp, stamp_with, stamp_with_session | at_prebuilt_stamp | K orders checks, compilation, assembly and signing. The publication owner takes the output claim only on success. |
| compile_clock_object | at_prebuilt_clock | K selects compile or reuse and whether the link receives the object |
| dev_host::pack_dev_sim, pack_dev_device | at_pack_dev_sim, at_pack_dev_device | K pack job borrows the prepared or built host, strips placeholders, publishes ledger before manifest and leaves earlier writes visible on failure |
| resident/stages::warm_failures (test only) | oracle warm stage probe | Rust keeps the assertions and failure list oracle |

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE set. Run ./check.sh bench for the timing control. The initial
interface has zero harness and adapter lines. Shipping Rust stays in place.
