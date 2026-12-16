# GPU measurements in Laser K

The eleven reference files are path modules shared by several GPU packages.
There is no measurements Cargo package. The test clients are the Metal and
Vulkan admission targets. The table describes the intended boundary. See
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
