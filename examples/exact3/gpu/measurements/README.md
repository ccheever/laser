# GPU measurements in Laser K

The eleven reference files are path modules shared by several GPU packages.
There is no measurements Cargo package. The test clients are the Metal and
Vulkan admission targets. The table describes the ownership boundary. See
[coverage.csv](coverage.csv) for the implemented subset and evidence level.

| Rust item | K counterpart | State and publication |
|---|---|---|
| admission::frame_bar, re-export Work | frame_bar.lsrk, GmWork | K holds the cycle pair or the first unread reason |
| Bars, BARS, VULKAN_BARS, VULKAN_FRAMES | gm_bar, gm_label | K holds the ratios and names in bar order |
| Reading, Finding::{Miss,Unread}, judge, judge_by | GmPair, gm_judge_batch, gm_judge | K classifies optional pairs and computes limits in order |
| Launch::{submission,whole}, launches | gm_admit, gm_launch | K owns the three launch slots per process and rejects duplicates |
| readings, vulkan_readings | gm_admit, gm_readings | K pairs frames and launches and preserves unread load order |
| work, frame_bar::Evidence::{default,row,work} | gm_ingest, gm_decide, gm_message, gm_work | K owns row classification, process and set evidence, precedence and block joins |
| medians | gm_medians | K sorts each side independently, preserving absence |
| findings, vulkan, Judged::{findings,frames,readings} | gm_admit, gm_report | K selects and formats ordered output into loans |
| frame_bar::{WORK_OF,BLOCKS,FRAMES,EXECUTORS} | GM_SHARE, GM_TOTAL, GM_BLOCKS, GM_FRAMES, gm_executor | K constants |
| Work::{Counted,Unread,met,ratio,medians,said} | GmWork, gm_met, gm_ratio, gm_halved, gm_wide_half, gm_said | K owns exact half cycles, verdict and text |
| frame_bar::verdict | gm_verdict | K orders the three states by count then precedence |
| frame_bar::tests::{block,complete} | oracle fixtures | Rust test inputs remain Rust |
| canvas::{canvas,read} | gm_canvas, gm_read | K publishes device recordings |
| pipelines::pipelines | gm_pipelines | K owns the WGSL bytes, offsets and 24 descriptors |
| quad_recording::quad_frame | gm_quad_frame | K builds scene 1 and excludes presentation |
| painter::manifest::variant, quads::manifest::variant | gm_variant | K supplies the descriptor and digest. The binding moves the untouched caller fields into their slots |
| frame_blocks::{block,drain,spread,first} | gm_block_policy, gm_drain_policy, gm_clock, gm_spread, gm_select_page, gm_first | K tracks serial, totals, ready set, completion and deadlines |
| readback::run | gm_run, gm_more | K counts reads, tracks replies and selects the final pixels |
| quads::check | gm_wire_start, gm_wire_page, gm_wire_finish, gm_wire_reason, gm_pixel_result | K checks the recorded frame and exact pixel populations |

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
keeps only the backing lines K selects for ranks and diagnostics.
It uses Rust arrays to marshal the public return values. gm_wide_met,
gm_wide_ratio, gm_wide_half and gm_wide_said handle public u128 values
as low and high words. The record path uses the smaller GmWork. On an
invalid admission K formats the first error, including Rust parse errors,
bounds diagnostics, and the Debug representation of a wrong-sized triple.
The binding raises the returned UTF-8 payload. For small records gm_admit
selects the public result and fills its buffers. The Vulkan result carries
two offsets into one loan. gm_judge_batch returns compact findings and
name indices, preserving the caller's borrowed labels.

The build driver pairs `--cfg gm_checked` with `-C overflow-checks=yes`.
The unchecked build omits that cfg and sets `-C overflow-checks=no`.
Both the clock and judge oracles invert debug assertions independently.
Float comparisons use bits, including signed zeros. For arithmetic NaNs
only the class is portable. Selection of stored bit patterns is exact.

For larger records gm_break scans 64 KiB windows and returns line
boundaries, including split CRLF. gm_ingest updates shared process, set
and block state on each evidence row. Evidence::row treats a line with
an embedded newline as one argument. gm_time_row and gm_time_pairs
build readings. gm_decide identifies the issue and its backing slot,
gm_message formats it, and gm_publish projects the requested result.
A single oversized comment, a free block's unused tail and runs of
leading decimal zeros can be reduced in K. One irreducible row or
combined output still has to fit the ABI. See [BLOCKERS.md](BLOCKERS.md).

The device adapter lends at most 4096 sample words or command tags at
once. For longer spreads K finds the middle two ranks by refining eight
successive bytes of the total-order keys. It tracks the extrema in the
same passes. K accumulates command counts in u64. The wire validator
carries its schema stack, checksum, UTF-8 state, scalar and vector lengths
across pages. It requests a submission only after the final footer matches.
The original tree decoder remains an independent differential control.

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
Metal and its shader compiler. Missing SDK tools produce named skips.
See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the checks by finding.

- `./check.sh build` builds both K archives with Lean without RUST_TREE.
- `./check.sh` regenerates the Rust vectors, verifies both libraries,
  compares tests and clients, runs mutation controls and writes evidence.json
  only under CARGO_TARGET_DIR/gpu-measurements. Publishing the reviewed
  snapshot to this directory is a separate step. Successful replay
  results are cached by compiler pin, runner bytes, ordered command
  arguments and joined source. A fresh target gives a cold run.
- `./check.sh sweep` runs kmutate for stale input sets only, with seed 17,
  up to 40 faults, two jobs and a fast replay first. The ordinary gate
  validates the checksums and provenance of archived samples and reruns
  the fixed controls. See oracle/sweep.json and oracle/kmutate-response.tsv.
  A stale sample loses its evidence status and cannot reject a mutant.
- For each public entry, oracle/controls.py first compares the normal call
  with pristine Rust. It changes the K response in a scratch binding and
  requires the observed value or device trace to change. Each separate
  Rust substitution build must lose that signal while matching stock.
  Compilation failures never count as a rejected substitution.
- `./check.sh bench` prints nine pairs and saves bench.csv in the build
  directory. The recorded baseline is in oracle/bench.csv.

The additional bake example has a known failure in both implementations.
The driver records its exit and checks that both encounter the same Painter
binding discrepancy. It still runs the two live quad examples. See
[research.md](research.md) for details and the coverage rationale.

The 2415 local implementation lines exclude vendored code. Scaffolding
has 678 Rust adapter lines under oracle/adapter, 2538 harness lines
(Rust, Python and JavaScript under oracle), and 1684 K replay, fixture
and test lines under oracle. These counts exclude the shell launcher,
compressed records, logs, evidence and generated bindings.

## Optional full-size comparison

The ordinary check crosses the aggregate limit with reusable pages.
On a 64-bit host with at least 4 GiB available for one input allocation,
the following additional probe sends identical strings to both public
implementations. Run it here after the ordinary check, using the same
explicit CARGO_TARGET_DIR.

```sh
w="$CARGO_TARGET_DIR/gpu-measurements"
cp oracle/large.rs "$w/large.rs"
GM_ABI="$w/abi/measure.rs" rustc -Awarnings --edition=2024 -O \
  -Coverflow-checks=yes --cfg gm_checked "$w/large.rs" \
  -Lnative="$w/abi" -lstatic=measure -o "$w/large"
"$w/large"
```
