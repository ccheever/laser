# exact-game-foresight in Laser K

K owns the 14-word hitstop tracker, moment framing, PNG byte operations, schema checks, carry diagnostics and checkpoint index, rollout budgets, stable schedules, first-difference decisions and the ordered divergence index. The codec reports required capacity or refusal before the host publishes bytes. K copies the validated save bytes into a caller-provided destination after a capacity check. The tracker never retains a view.

Rust owns generic Data, typed message input, Sim, open checkpoints, worker threads, sampling and tuning closures, result allocation and output ribbons. The original game tests run end to end across that boundary. No simulation is approximated by the standalone vector suite.

## Reproduction

Run `./check.sh` here after sourcing the lane environment. It builds the pinned original Cargo package offline, compares regenerated Rust vectors to the committed corpus, verifies the joined K modules with Lean for native64 and wasm32, runs three-arm replay, checks Wasm in Node, tests every change in `oracle/mutations.tsv` and installs a fresh source overlay in scratch. The Rust test files are compared to the pin. Run `./check.sh bench` for 11 paired optimized samples and combined process RSS. Use RUST_TREE for the pinned checkout, CARGO_TARGET_DIR and LASER_CACHE_DIR for scratch output, and LASER and LASER_LEAN_CHECK for the tools. The overlay copies the source into scratch. On this Mac the linker uses the 26.5 SDK. Run `./check.sh build` with RUST_TREE unset to check the two K library builds in isolation.

The oracle and check driver contain 649 physical lines and the adapter contains 284. These counts exclude generated vectors, bindings, mutation data, measurements and vendor files. No scaffolding counts as ported code. See [coverage](coverage.csv), [evidence](evidence.json) and [research](research.md).

## Mutation replay

Use `./check.sh harvest` to deliberately refresh the Rust corpus. The ordinary check refuses drift. For a sampled run set TMPDIR to scratch and use `kmutate FILE.lsrk --root "$PWD" --run './check.sh replay'` from this directory with the tool environment exported. Replay writes to `.replay` in the temporary copy and needs no Rust source. The sampled files were `hitstop.lsrk`, `moment.lsrk`. The [sample log](oracle/kmutate.tsv) retains the original line, program fragment and outcome. The last column names the follow-up test or [equivalence argument](mutation-survivors.tsv). Line numbers refer to the sampled revision.

## Interface

The last column describes the owner. An entry marked host remains in the original package. Re-exports share the defining row. The planned name is retained for each missing operation. Input loans end on return. A trap discards unpublished output and leaves the charge unknown.

| Rust item | K implementation or outstanding target | State and publication |
|---|---|---|
| carry · `CarryEnvelope` | `fs_carry_accept tag + host payload` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `CarryEnvelope::pack` | `fs_carry_start + fs_carry_complete` | Host encodes the typed value |
| carry · `CarryEnvelope::unpack` | `fs_carry_start + fs_carry_complete + fs_reason` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow` | `fs_capture tick index` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::new` | `fs_window_capacity` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::capture` | `fs_capture` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::len` | `fs_window_len` | Host lends the ordered tick index |
| carry · `ScrubWindow::is_empty` | `fs_window_empty` | Host lends the ordered tick index |
| carry · `ScrubWindow::at_or_before` | `fs_at_or_before` | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::land_with_carry` | `fs_carry_start + fs_carry_complete + fs_reason` and host open/send | Window owns ordered checkpoint leases, envelope owns canonical bytes |
| hitstop · `HitstopPoseTracker` | `fs_hitstop_new state` | Presentation tracker owns frozen pose and countdown |
| hitstop · `HitstopPoseTracker::new` | `fs_hitstop_new` | Presentation tracker owns frozen pose and countdown |
| hitstop · `HitstopPoseTracker::trigger` | `fs_trigger` | Presentation tracker owns frozen pose and countdown |
| hitstop · `HitstopPoseTracker::is_active` | `fs_active` | Presentation tracker owns frozen pose and countdown |
| hitstop · `HitstopPoseTracker::sample_frame` | `fs_sample_frame` | Presentation tracker owns frozen pose and countdown |
| lib · `carry` | `carry.lsrk` | K decides limits and order. Host owns simulation and traces |
| lib · `hitstop` | `hitstop.lsrk` | K decides limits and order. Host owns simulation and traces |
| lib · `moment` | `moment.lsrk` | K decides limits and order. Host owns simulation and traces |
| lib · `ForesightBudget` | `FsBudget` | K decides limits and order. Host owns simulation and traces |
| lib · `BranchInput` | `fs_schedule offsets + host events` | K decides limits and order. Host owns simulation and traces |
| lib · `BranchTrace` | `fs_admit + host samples` | K decides limits and order. Host owns simulation and traces |
| lib · `PrecognitionReport` | `fs_charge + host traces` | K decides limits and order. Host owns simulation and traces |
| lib · `rollout_branches` | `fs_plan + fs_schedule + fs_resume` | K decides limits and order. Host owns simulation and traces |
| lib · `rollout_branches_parallel` | `fs_plan + fs_quota + fs_resume + fs_schedule` | K decides limits and order. Host owns simulation and traces |
| lib · `RetroactiveDiff` | `fs_diverges + host ribbons` | K decides limits and order. Host owns simulation and traces |
| lib · `retroactive_rerun` | `fs_schedule + fs_due + fs_diverges` | K decides limits and order. Host owns simulation and traces |
| lib · `EntityDivergence` | `fs_remember key/tick` | K decides limits and order. Host owns simulation and traces |
| lib · `butterfly_divergence` | `fs_match + fs_known + fs_remember` | K decides limits and order. Host owns simulation and traces |
| moment · `CHUNK_TYPE` | `FS_CHUNK` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `MAX_MOMENT_BYTES` | `FS_MAX` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `PlayableMoment` | `FsResult + destination` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `MomentRefusal` | `FsResult.code` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `encode_playable_png` | `fs_encode_playable_png` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `inject_moment_into_png` | `fs_scan with inject` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `decode_playable_png` | `fs_decode` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| Default for ForesightBudget, HitstopPoseTracker | fs_budget_default, fs_hitstop_new | Fresh value per caller |
