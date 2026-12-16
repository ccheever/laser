# Core product and Tier-2 check

This group owns the five paths in coverage.csv. The table fixes the interface
before implementation. Coverage and NOTES.md distinguish implemented calls
from planned calls. Use ./check.sh for the oracle, Lean, replay and integration.
Use ./check.sh bench for the paired no-std workload.

| Rust item | K call or row | Owner |
|---|---|---|
| Own::{Core, Seed, Tier2, DynamicCore}, suffix | AtOwn, at_core_suffix | The job uses an immutable four-row table in tag order. Missing is 0xffffffff. |
| Selected::{of, for_build}, packages, clipboard_writer, bar_menus, date_picker | AtSelected, at_core_selected | One build owns the selection and optional links. Packages lends its handle. |
| is_core, is_tier2, is_dynamic_core, observed, is_some, has_tier2_stress_lab, suffix | at_core_traits, at_core_suffix | Read the same selection. Explicit and promoted Tier-2 differ. |
| promote_tier2, set_worlds, set_gestures, set_ibex_carrier | at_core_change | Mutate only that build. |
| select_app_providers, select_haptic_commands | at_core_providers, at_core_haptics | Borrow plan and package answers. Preserve earlier writes on refusal. |
| mark, link_frameworks, named | at_core_mark, at_core_frameworks, at_core_named | Job owns ordered appended paths, arguments and plist bytes. |
| register, emit_image_sizes | at_core_register, at_core_image_sizes | Borrow link emitter result and hook headers. Selection owns generated links and publishes registry and header together. |
| build_core, build_core_seed, build_tier2, build_app_core, build_app_core_from, build_app_core_seed, build_dev_device, build_observed_pair | at_core_product | Core selects options, source and action. Products owns app_product_at. Request second observed product only after first succeeds. |
| CoreArchivePlan (all fields), Selected::ios_plan, CoreArchivePlan::uses_no_std | AtCoreArchivePlan, at_core_ios_plan, at_core_no_std | Job retains original strings and ordered Mac sources. Packages lends calls and local views. |
| admit, core_archive_recipe, dynamic_recipe | at_core_admit, at_core_archive_recipe, at_core_dynamic_recipe | K owns admission, flags, feature order, exact argument lengths and failure. |
| Selected::archive, command (test only), build_target_core_archive, build_target_dynamic_core_archive | at_core_path, at_build_target_core_archive, at_build_target_dynamic_core_archive | Core owns routing, directories, source freshness and environment. Catalogue owns command, execution and release. |
| artifact_archive | at_core_artifact | K reads Cargo bytes and publishes the last matching path. |
| core_product_tier2_plan_check | at_core_tier2_check | Core owns promotion, header ranking and sources. Selection, stamp, scene and Swift providers lend decisions and emitted bytes. |

All paths remain bytes until Rust requires UTF-8. All writers publish only
on success. A negative required length leaves the caller's scratch unpublished.
Shared definitions come only from the lead's types.lsrk. No generated
binding counts as implementation. Scaffolding starts at zero lines.
