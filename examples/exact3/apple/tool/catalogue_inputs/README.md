# Apple catalogue inputs

This group owns the seven paths in coverage.csv. The interface below describes
the intended split. Coverage and research record which parts have landed.
Use the frozen records from ../types.lsrk. Join sources in order with
one copy of each dependency. Paths are OS bytes. Text comes from UTF-8
strings or is checked at entry. Lengths and handles use u32. Budgets use u64.

| Rust item | K counterpart | State owner |
| --- | --- | --- |
| RELEASE_CONFIG, REMAP_WRAPPER, LOADER | at_catalogue_literal | K supplies the constant bytes. |
| target, declared_build_environment | at_catalogue_target, at_catalogue_declared | Pure K selection. The job owns the output window. |
| HostInputs and check, session, development | AtHostInputs | The host preparation job owns the three path handles. |
| run_recipe_command, run_recipe_output | at_catalogue_output, at_catalogue_command | K selects the result and publishes text. A host process supplies status and captured bytes. |
| cargo, job_limit, jobs_for | at_catalogue_cargo, at_catalogue_limit, at_catalogue_jobs | K chooses and encodes a share. A worker lends its command for execution. |
| run | at_catalogue_schedule, at_catalogue_next | K owns directory queues, worker budgets, cancellation and order. Host threads execute callbacks and hold opaque results until join. |
| archive_recipes, rust_archive_args, rust_archive_in | at_catalogue_recipe, at_catalogue_archive | K orders arguments and chooses targets, packages and paths. The build adopts completed rows. |
| catalogue_flags, push_rustflags | at_catalogue_flags, at_catalogue_rustflags | K orders cfg pairs and quotes arguments into the job buffer. |
| Snapshot, watch, verify, first_changed, present, watched | AtSnapshot, at_catalogue_snapshot | The preparation owns the first observations, library listings and manifest rows until verification ends. |
| Settings and hash, bypass, settings | AtSettings, at_catalogue_settings | The settings job retains the wrapper, tool identities and first bypass. |
| Inputs and bypass, snapshot, loader, wrapper, load, fixture | AtInputs, at_catalogue_load | The build owns the resolved graph, package scopes and file watches. |
| key, frame, archive_key | at_catalogue_key, at_catalogue_frame, at_catalogue_archive_key | One hash stream owns its partial block and final digest. |
| covers, verify_archive | at_catalogue_covers, at_catalogue_verify | Borrow the prepared scope and compare fresh observations in order. |
| recipe_bypass, environment_bypass | at_catalogue_recipe_bypass, at_catalogue_environment | K returns a reason code. The preparation retains the first refusal. |
| compiler_loader | at_catalogue_loader | K filters the environment snapshot in order. |
| target_libraries | at_catalogue_libraries | The snapshot adopts the listing after all entries were watched. |

Run ./check.sh with the lane environment and RUST_TREE set to the Exact3
reference. Use ./check.sh bench for the paired jobs_for workload. Compare
elapsed time on identical cyclic input and peak process RSS. Treat these
samples as a baseline only.
