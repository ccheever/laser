# Vulkan corpus replay

The [Vulkan plan](../PLAN.md) keeps the test generators and build hook
in Rust. This directory supplies their inputs to the published K owners.
There is no production API in these six files. The empty join.txt is
intentional. [Coverage](coverage.csv) credits only input replay in
fixtures.rs and generated_frames.rs. The renderer tests remain outstanding.

## Reproduce

Set RUST_TREE to the pinned Exact3 root and provide LASER,
LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, LASER_CACHE_DIR, CARGO_TARGET_DIR
and the pinned Rust toolchain in the environment. Keep both output
directories outside the checkout. Use Python 3, Node, offline locked
Cargo and the sibling Vulkan checker modules from the same commit.
Run from this directory or invoke the script by path.

```sh
./check.sh
./check.sh bench
unset RUST_TREE
./check.sh replay
```

The default compares the regenerated vectors to the committed files.
It writes `$CARGO_TARGET_DIR/vulkan_corpus/evidence.json`. The benchmark
writes `$CARGO_TARGET_DIR/vulkan_corpus_bench/bench.json`. The committed
[evidence](evidence.json) and [measurement](bench.json) are snapshots.
Replay builds the K owners and tests the saved projections without
opening Exact3. Full Rust device validation requires the default run.
For a deliberate fixture update, `./check.sh record` stages candidate
archives under `$CARGO_TARGET_DIR/vulkan_corpus_record`. Review the
differences before replacing any snapshot.

The default run can report a blocked shader bake. The check accepts
only the precise missing-validator diagnostic or a successful bake. Other
build failures fail the check. See [the handoff](REPORT.md) for test
counts and remaining work.

## Public and test-visible interfaces

| Rust item | K consumer or outstanding operation | State owner |
|---|---|---|
| build.rs main (both configurations), bake_corpus::main, emitted baked and baked_compute | Cargo invokes the pinned validator. Queue registration pending. | Cargo owns files. Rust owns sources, layouts and artifacts. |
| fixtures::Case (name, frames, capabilities, bytes, direct), cases, blend_constant, copy_texture | gd_init, gd_validate, gd_commit, gv_commands_classify | Rust owns frames, names, expected bytes, fallback draws and expected pixels. K owns validation tables and work decisions. |
| generated_frames::SHADER, sequence, command_kind | gm_sha_chunk, gd_validate, gv_commands_classify | Rust owns the seed stream, handle namespaces, bytes, frame cuts and names. K computes the shader key and consumes the command stream. |
| corpus::reseal, installed, pinned_fixture, rewrite | gm_sha_chunk covers source identity. Manifest registration and verification pending. | Rust owns the test artifacts and substitutes the verified key into the test frame. |
| corpus::oracle, native | gv_queue_open pending | Host owns both physical devices. |
| corpus::Order and Order::check, replay, withheld | gv_queue_reap and gv_queue_faults decide prefixes. Submit and poll pending. | Rust owns deadlines, order assertions and readbacks. K decides which rows are eligible. |
| generated::Output, collect, compare | Live reply and validation comparison pending | Rust owns the reference maps, discrepancy counts and diagnostics. |

## Evidence boundaries

- The pinned generators supply every fixture, both direct fallbacks and
  seeds 0 through 4095 plus the largest safe handle namespace. Both source
  and keyed frames enter the native K device validator. Rust checks each
  acceptance, first failing command and reason, and commits only accepted
  deltas. K allocates by index within one resizable loan per campaign.
  A failed frame must restore its cursor. Device validation has no
  Vulkan-specific preflight callback in this harness.
- The classifier sees the tag, relevant payload and native bit per
  command, including all 64,000 individual writes. It publishes kind,
  tail, recording and borrowed-target refusal. The queue probes use
  accepted frame order and destroy counts, injecting pending, held,
  failed and successful observations. The stock Rust reap and fault
  routines supply the answers. The stock Order checker sees the fault
  prefixes selected by K. Flights and faults are synthetic. Painter
  acknowledgements advance only the test input generator.
- frames.xz records the ordered work and queue vectors. inputs.xz records
  the shader sources and Rust keys, then device wire checksums, byte
  lengths, command counts, capabilities and refusal results. The pinned
  generators recreate the full frame bytes. Each distinct work, queue
  and shader loan runs on optimized native, ASan/UBSan, Pilot and wasm32.
  Full device transactions run only in the native differential. The test
  adapter neither opens a device nor reports rendered bytes.
- Each used ABI entry has an independent bypass check. Fixed-vector
  mutations change the actual owner sources in scratch. The production
  files and their broad kmutate sweeps belong to the respective owners.
  The [local sweep](oracle/sweep.json) covers the K test helper. It runs
  a fixed subset of the committed vectors and deliberately bad answers
  through development wasm32, then checks survivors on all native arms.
  The checker verifies input hashes and stages refreshed mutation records
  alongside the run outputs when the inputs change.
- The separate limit tests challenge truncated and malformed loans,
  counts above u32, and arena growth up to the ABI limit. They insert
  a pass-order error before and after each capability failure and check
  which reason and command index win. These challenges stay out of the
  original ordered input streams.

Before expansion the harness had 42 Rust and 40 Python lines. There are
now 571 Rust oracle and measurement lines, 161 Rust adapter lines, 512
Python lines and 64 K test lines. Counts exclude the shared checker,
pinned Rust excerpts, generated bindings and vectors. No scaffolding
counts as ported source.
