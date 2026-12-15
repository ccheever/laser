# exact-game-foresight in Laser K

K owns the 14-word hitstop tracker, moment framing, PNG byte operations, schema checks, carry diagnostics and checkpoint index, rollout budgets, stable schedules, first-difference decisions and the ordered divergence index. The codec reports required capacity or refusal before the host publishes bytes. K copies the validated save bytes into a caller-provided destination after a capacity check. The tracker never retains a view.

Rust owns generic Data, typed message input, Sim, open checkpoints, worker threads, sampling and tuning closures, result allocation and output ribbons. The original game tests run end to end across that boundary. No simulation is approximated by the standalone vector suite.

## Reproduction

Set `LASER` and `LASER_LEAN_CHECK` to the pinned compiler and verifier. Export writable absolute scratch directories for `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`. Set `RUSTUP_TOOLCHAIN=1.100.1` and point `RUST_TREE` to the pinned Exact3 checkout. For unpacked sources supply `EXACT3_PIN` and for a standalone compiler supply `K_PIN`, or use the corresponding pin files under `KPORT`. The check uses Python 3, Node, Clang, llvm-ar and offline locked Cargo dependencies. Node must provide node:zlib crc32. Select an SDK through the environment if your toolchain requires one.

Run `./check.sh` here. It compares freshly harvested Rust vectors with the committed corpus, verifies native64 and wasm32 with Lean, runs optimized native, sanitizer, Pilot and Wasm replays, rejects the fixed mutations and checks the local and dependent Rust suites in a scratch overlay. `./check.sh bench` measures 11 paired samples and joint peak RSS. `./check.sh harvest` writes candidate vectors for review. Outputs including `evidence.json`, `bench.txt` and `vectors.txt` go under `${PORT_WORK:-$CARGO_TARGET_DIR/exact3}/foresight/`. Review and copy published results explicitly. `env -u RUST_TREE ./check.sh build` builds both K targets without a Rust checkout.

The oracle and check driver contain 732 physical lines and the adapter contains 285. These counts exclude generated vectors, bindings, mutation data, measurements and vendor files. No scaffolding counts as ported code. See [coverage](coverage.csv), [evidence](evidence.json) and [research](research.md).

## Mutation replay

With the tool environment exported and `TMPDIR` in scratch, run `kmutate FILE.lsrk --root "$PWD" --run './check.sh wasm-replay'` here. Each copy joins its own modules and executes the committed corpus and private cases under Node. Its output stays in `.replay` under the copy. Sampled files were `carry.lsrk`, `hitstop.lsrk`, `lib.lsrk`, `moment.lsrk`. The [sample log](oracle/kmutate.tsv) gives the original line, change, outcome and follow-up test or [equivalence argument](mutation-survivors.tsv). Lines refer to the sampled revision. The equivalence file also retains earlier findings.

The Sim and callback operations listed below stay with the host.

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
