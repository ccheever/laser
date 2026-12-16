# exact-game-foresight in Laser K

K owns the 14-word hitstop tracker, moment framing, PNG byte operations, schema checks, carry diagnostics and checkpoint index, rollout budgets, stable schedules, first-difference decisions and the ordered divergence index. The codec reports required capacity or refusal before the host publishes bytes. On small inputs K copies the validated save bytes into a borrowed destination. The windowed decoder returns a checked span for the host to copy. The tracker never retains a view.

Rust owns generic Data, typed message input, Sim, open checkpoints, worker threads, sampling and tuning closures, result allocation and output ribbons. The event, observation and checkpoint slices still have u32 lengths. The original game tests run end to end across that boundary. No simulation is approximated by the standalone vector suite.

## Shared records and host boundaries

K caps a 64-bit candidate count at the branch budget before narrowing. It assigns subsequent jobs using a wide stride. K checks the dense indices of FsBranch rows, orders the worker returns and computes sample totals, saturating page counts and truncation in one pass. The K ring replaces two shifting histories with one tick array, a head and a count. Overwriting the oldest handle is constant time. Reverse lookup respects duplicate and backward ticks.

Rust retains generic Data codecs, checkpoint leases and live Sim, Game and observation handles. Both affected files remain partial. Negative Wasm calls exercise zero capacity, invalid heads and excessive counts and check that both the loan and the output stay unchanged.

## Reproduction

Use the pinned Laser and Lean tools in `LASER` and `LASER_LEAN_CHECK`. Set `K_PIN` to the compiler revision, `RUSTUP_TOOLCHAIN=1.100.1` and `RUST_TREE` to the pinned checkout. An unpacked Rust tree needs `EXACT3_PIN` or the `exact3-pin` file under `KPORT`. Use absolute scratch directories for `CARGO_TARGET_DIR`, `LASER_CACHE_DIR` and optionally `PORT_WORK`. If omitted, the check uses the environment's `EXACT3_BASE` for the reference and creates a temporary output directory when needed. Python 3, Node, Clang, llvm-ar and the locked offline Cargo dependencies must be available. Select any required SDK in the environment.

Run `./check.sh` here. It verifies each vendor file against its manifest and the available base and game providers, queries Cargo for the actual reference libraries, compares regenerated vectors, verifies both targets with Lean and runs optimized native, sanitizer, Pilot and Wasm replays. Without `wasm-ld` it records the skipped Laser link and omits Wasm replay counts. It runs the fixed mutations, compares local counts with the original suite on this host and runs the dependent through the K overlay. On macOS without the Metal utility the dependent chronobounce step is recorded as skipped. Other failures propagate. A separate negative control bypasses an adapter entry. A compilation error cannot satisfy that control. A Rust test must fail.

Node must provide `node:zlib` CRC32 for the Wasm PNG tests. The ordinary check also runs the native seeded generator in `oracle/generated.rs`. It compares one million cases each for PNG decoding, injection and encoding, including all returned refusal fields. It also forces windowed decoding and injection on the same million inputs and compares 507 larger or boundary images byte for byte. A mismatch prints its seed and index and saves the input and save payload in scratch.

NaN results compare by class. Every other floating result compares by bits, including signed zero. Packed input words, hashes and diagnostic payloads retain their exact bytes. `env -u RUST_TREE ./check.sh build` needs no Exact3 sources. `./check.sh bench` records 11 paired samples with joint peak RSS. `./check.sh harvest` writes candidate Rust vectors. The scripts print the output directory, normally `${PORT_WORK:-$CARGO_TARGET_DIR/exact3}/foresight/`. Copy reviewed evidence, vectors or timings explicitly. The scripts never refresh tracked files in place.

The oracle and check driver contain 1418 physical lines and the adapter contains 583. These counts exclude generated vectors, bindings, measurements, mutation data and vendor files. No scaffolding counts as ported code. See [coverage](coverage.csv), [evidence](evidence.json), [audit response](AUDIT-RESPONSE.md) and [research](research.md).

## Adapter verification

Before compilation, `oracle/adapter/witness.py` checks the installed source hashes and ordered K call sites against [the reviewed manifest](oracle/adapter/entries.json). Any intentional change to an installed body requires review of its exact text, ordered calls and SHA-256. The check also tries restoring original files and deleting each call in memory. Only the integration library records entry flags, using atomic stores and writing a trace on process exit. Every direct K target in the manifest must run in the positive integration stage. The separate bypass test contributes no hits. Evidence lists the targets as `integration.bindings.entered`. A hit establishes entry, without proving every caller or branch executed.

The [substitution check](oracle/adapter/substitutions.py) builds candidates from the stock Rust files. Each discards one generated call and retains every name in order. The source gate must refuse each candidate before compilation. The [record](oracle/substitutions.json) counts rejected source variants separately from compiled tests. The ordinary check writes substitutions.json alongside evidence.json.

## Mutation replay

With the tool environment exported, a scratch TMPDIR and Wasm tools installed, run the following from this package.

    kmutate FILE.lsrk --root "$PWD" --max 40 --jobs 2 --fast './check.sh wasm-replay' --run './check.sh replay'

The fast path joins the copied files and compares the committed Rust vectors and private tests under Wasm. Only surviving edits need the full replay. The ordinary check verifies [current sample inputs](oracle/sweeps.json), the [results](oracle/kmutate.tsv) and the [equivalence explanations](mutation-survivors.tsv). Older samples retain their original pins as history. The separate fixed list runs on every full check. With Wasm available, the first failure is identified by its one-based case number or K trap status. A successful Wasm run falls through to the native, sanitizer and Pilot tests. Builder failures never qualify as fixed-mutation detections.

The host retains typed Sim handles and callbacks as detailed below.

The [per-file pins](oracle/kmutate-pins.tsv) identify the compiler and source for each sampled file. The public record declarations in rows.lsrk have no mutation sites. The check stages that import next to both programs and records its digest. The Laser v2 report must contain exactly the requested suite with a complete status and no entry errors.

## Interface

The last column describes the owner. An entry marked host remains in the original package. Re-exports share the defining row. The planned name is retained for each missing operation. Input loans end on return. A trap discards unpublished output and leaves the charge unknown.

| Rust item | K implementation or outstanding target | State and publication |
|---|---|---|
| carry · `CarryEnvelope` | `fs_carry_accept tag + host payload` | K indexes checkpoint leases, envelope owns canonical bytes |
| carry · `CarryEnvelope::pack` | `fs_carry_start + fs_carry_complete` | Host encodes the typed value |
| carry · `CarryEnvelope::unpack` | `fs_carry_start + fs_carry_complete + fs_reason` | K indexes checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow` | `fs_ring_write tick index` | K indexes checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::new` | `fs_window_capacity` | K indexes checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::capture` | `fs_ring_write` | K indexes checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::len` | `fs_window_len` | Host lends the circular tick index |
| carry · `ScrubWindow::is_empty` | `fs_window_empty` | Host lends the circular tick index |
| carry · `ScrubWindow::at_or_before` | `fs_ring_find` | K indexes checkpoint leases, envelope owns canonical bytes |
| carry · `ScrubWindow::land_with_carry` | `fs_ring_find + fs_carry_complete + fs_reason` and host open/send | K indexes checkpoint leases, envelope owns canonical bytes |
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
| lib · `rollout_branches_parallel` | `fs_plan + fs_next_job + fs_quota + fs_resume + fs_schedule + fs_collect` | K decides limits and order. Host owns simulation and traces |
| lib · `RetroactiveDiff` | `fs_diverges + host ribbons` | K decides limits and order. Host owns simulation and traces |
| lib · `retroactive_rerun` | `fs_schedule + fs_due + fs_diverges` | K decides limits and order. Host owns simulation and traces |
| lib · `EntityDivergence` | `fs_remember key/tick` | K decides limits and order. Host owns simulation and traces |
| lib · `butterfly_divergence` | `fs_index + fs_probe + fs_remember + fs_remaining` | K decides limits and order. Host owns simulation and traces |
| moment · `CHUNK_TYPE` | `FS_CHUNK` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `MAX_MOMENT_BYTES` | `FS_MAX` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `PlayableMoment` | `FsResult + destination` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `MomentRefusal` | `FsResult.code` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `encode_playable_png` | `fs_encode_playable_png or fs_png_plan + fs_prefix + fs_block + fs_trailer` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `inject_moment_into_png` | `fs_scan or fs_chunk + fs_crc_more + fs_prefix + fs_end` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| moment · `decode_playable_png` | `fs_decode or fs_chunk + fs_crc_more + fs_payload + fs_end` | Codec owns framing, byte counts and acceptance, caller retains published bytes |
| Default for ForesightBudget, HitstopPoseTracker | fs_budget_default, fs_hitstop_new | Fresh value per caller |
