# GPU measurements in Laser K

The eleven reference files are path modules shared by several GPU packages.
There is no measurements Cargo package. The test clients are the Metal and
Vulkan admission targets. The table describes the ownership boundary. See
[coverage.csv](coverage.csv) for the implemented subset and evidence level.

| Rust item | K counterpart | State and publication |
|---|---|---|
| admission::frame_bar, re-export Work | frame_bar.lsrk, GmWork | K holds the cycle pair or the first unread reason |
| Bars, BARS, VULKAN_BARS, VULKAN_FRAMES | gm_bar, gm_label | K holds the ratios and names in bar order |
| Reading, Finding::{Miss,Unread}, judge, judge_by | GmPair, gm_judge | K classifies optional pairs and computes limits in order |
| Launch::{submission,whole}, launches | gm_launch | K owns the three launch slots per process and rejects duplicates |
| readings, vulkan_readings | gm_readings | K pairs frames and launches and preserves unread load order |
| work, frame_bar::Evidence::{default,row,work} | gm_row, gm_work | K owns row classification, process and set evidence, precedence and block joins |
| medians | gm_medians | K sorts each side independently, preserving absence |
| findings, vulkan, Judged::{findings,frames,readings} | gm_report | K selects and formats ordered output into loans |
| frame_bar::{WORK_OF,BLOCKS,FRAMES,EXECUTORS} | GM_SHARE, GM_TOTAL, GM_BLOCKS, GM_FRAMES, gm_executor | K constants |
| Work::{Counted,Unread,met,ratio,medians,said} | GmWork, gm_met, gm_ratio, gm_halved, gm_said | K owns exact half cycles, verdict and text |
| frame_bar::verdict | gm_verdict | K orders the three states by count then precedence |
| frame_bar::tests::{block,complete} | oracle fixtures | Rust test inputs remain Rust |
| canvas::{canvas,read} | gm_canvas, gm_read | K publishes device recordings |
| pipelines::pipelines | gm_pipelines | K owns the WGSL bytes, offsets and 24 descriptors |
| quad_recording::quad_frame | gm_quad_frame | K builds scene 1 and excludes presentation |
| painter::manifest::variant, quads::manifest::variant | gm_variant | K supplies invariant fields and places caller libraries, compiler and digest |
| frame_blocks::{block,drain,spread,first} | gm_block, gm_drain, gm_spread, gm_first | K tracks serial, totals, ready set, completion and deadlines |
| readback::run | gm_run | K counts reads, tracks replies and selects the final pixels |
| quads::check | gm_check | K checks the recorded frame and exact pixel populations |

The host supplies immutable input, output loans, clocks, sleeps, thread
yields and the device. It translates Rust values at the boundary. K decides
what to publish and when to stop. Discard unpublished storage on a trap.
No shipping implementation changes.

## Reproduction

With the pinned tool environment, set RUST_TREE to the Exact3 export.
Run `./check.sh` for evidence and `./check.sh bench` for alternating
optimized threshold batches with the same pairs. Compare raw elapsed
nanoseconds and process peak memory. These samples establish a baseline only.

## Implemented boundary

The judge keeps parsed launches, counters, core membership, block slots,
medians, refusal precedence and formatted results in K. The adapter
retains incoming Evidence lines as input bytes until work is requested.
It uses Rust arrays to marshal the public return values. gm_wide_met,
gm_wide_ratio, gm_wide_half and gm_wide_said handle public u128 values
as low and high words. The record path uses the smaller GmWork. On an
invalid admission the adapter raises a Rust panic using the failed span.
Some diagnostics differ from the standard library's assertion text.

The fixture library owns frame generation and validation, manifest fields,
polling order, timings, read selection and pixel counts. GmSession is an
opaque continuation to the caller. Submit, poll, yield, sleep and done
are actions 1 through 5. Codes from 10 are terminal refusals, except 110
which requests a larger decode loan before any submission. Rust translates
device values, retains the selected pixel buffer and performs host calls.
It reconstructs Rust frames from encoded bytes and variants via structural
deserialization. K handles the wire decision first. All output loans
remain the caller's. Publish only a successful prefix. Retry a short
loan with fresh space. The portable slice limit is u32.

## Commands and evidence

Use LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE
and the reference RUSTUP_TOOLCHAIN. A source export without Git metadata
also needs EXACT3_PIN. Use the GPU workspace's locked offline dependencies,
Python 3, Node and the host SDK. Full hardware evidence needs macOS,
Metal and its shader compiler.

- `./check.sh build` builds both K archives with Lean without RUST_TREE.
- `./check.sh` regenerates the Rust vectors, verifies both libraries,
  compares tests and clients, runs mutation controls and writes evidence.json
  here and under CARGO_TARGET_DIR/gpu-measurements. Successful replay
  results are cached there by compiler pin and the entire joined test source.
  A new CARGO_TARGET_DIR gives a cold run.
- `./check.sh sweep` independently resamples three faults per executable
  file with kmutate. The initial sweep and text rerun are in oracle/kmutate.tsv
  and oracle/kmutate-text.tsv. The ordinary gate rechecks the targeted faults.
- `./check.sh bench` prints nine pairs and saves bench.csv in the build
  directory. The recorded baseline is in oracle/bench.csv.

The additional bake example has a known failure in both implementations.
The driver records its exit and checks that both encounter the same Painter
binding discrepancy. It still runs the two live quad examples. See
[research.md](research.md) for details and the coverage rationale.

The 1750 local implementation lines exclude vendored code. Scaffolding
has 444 Rust adapter lines under oracle/adapter, 1367 harness lines
(Rust, Python and JavaScript under oracle), and 1029 K replay, fixture
and test lines under oracle. These counts exclude the shell launcher,
compressed records, logs, evidence and generated bindings.
