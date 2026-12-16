# Draw validation, pass order and post processing

Run ./check.sh to compare the checked batches, lighting requests,
viewport and pass selection with the pinned code. The original
depth key expression is exercised with both signs of zero, motion,
perspective and points behind the eye. The grid comparison checks
both the refusal and the successful integer rectangle. The test
matrix also checks decisions around the extracted Rust expressions.

K owns both words of lighting state including the pending receipt.
For indexing K checks the span before the caller consults the reach
index. K then checks the signed base with unsigned magnitudes, so
i32::MIN has a representable absolute value. The host supplies typed
records and drives the callbacks in schedule order. The combined
adapter installs these changes on top of the existing device,
producer and schedule changes. See coverage.csv for residual work.

## Interface and ownership

The table covers the public surface of the five modules. Renderer frame calls borrow
the current seat. A slot id alone never authorizes a draw.

| Rust surface | K boundary | Owner and lifetime |
|---|---|---|
| Batch, new, counted, range, base_vertex, keys | RcBatch, rc_batch_new and rc_batch_edit | Producer owns the value, including pipeline, counted pair, geometry, range, base and key interval. The typed GeometryId retains its issuing renderer and producer. |
| Batch::eq, Eq | rc_batch_equal | Compare all value fields including provenance. Ignore the function pointer. |
| Pass, name, target, post, reads | RcPass.scheduled, RcScheduledPass, rc_pass_reads | Frame lends one scheduled row and its read names for the producer call. |
| Pass::records, view_id, view_pixels, view | RcPass.scope, view_id, width, height and store length | Store owns scoped counts. The drawing view can differ from the scope. |
| Pass::draw | rc_batch_admit, rc_batch_formats, rc_batch_bounds, rc_batch_extent, rc_batch_validate, rc_pass_draw | Geometry owns cached reaches. Store owns clip rows. Frame publishes only validated RcCheckedBatch rows. Counted draws require the producer hook. |
| Renderer::unlight, unlit | rc_lit operations 1 and 3, rc_lit_message | Renderer owns the mask and first pending refusal. Consumption clears only the receipt. |
| Renderer::frame_lit_scheduled | rc_phase_fit, rc_merge_depth, rc_phases_plan, rc_phase_partition, rc_order_matches | Frame lends producer-fitted cameras and tiles. It owns the schedule and GPU commands. |
| Renderer::view_matrix, pass_target_view | values view math and device texture lookup | Seat and GPU retain the validated camera and live named handles. Rust resolves both loans. |
| Renderer::check_view_pixels, pixel_view | rc_pixel_grid, rc_pixel_option, rc_pixel_prepare, rc_pixel_epoch | The pixel runtime owns one configuration per view. A refused update must leave the old grid and epoch intact. |
| Renderer::pixel_view_comparisons, pixel_view_probes | rc_pixel_lookup and host debug counters | Development counters belong to the pixel runtime. A view without a grid skips lookup. |
| Pixel clear and upload (crate-private) | rc_clear_request, rc_clear_commit, rc_pixel_uniform, rc_pixel_fill | The device retains the pipelines and typed commands. K reserves the prefixes and charges uploads. |
| post.rs (crate-private) | rc_post_bind, rc_post_pick, rc_post_phase, rc_post_inspect, rc_post_intern, rc_post_schedule, rc_post_finish, rc_post_sweep | Seat owns the installed schedule, renderer owns pending retirements. The host restores a borrowed schedule on unwind. |

## Reproduction

Source the lane environment, then run `./check.sh` here. The default
run checks the pinned base helpers, resolves the lead’s modules once,
verifies both targets, regenerates
the Rust answers in scratch and compares them to the committed vectors.
It compares a million generated inputs per family. It runs the native
and Wasm tests, seeds 35 faults and validates the
recorded sweep against the K source, compiler, tests and result files.
It then runs the unmodified package tests against stock Rust and the
joined K adapter. A matching missing-Bun failure is recorded under
`integration_attempt`. Only a clean integration can produce `rungs.3`.

| Command | Scope |
|---|---|
| `./check.sh build` | Build a native archive with ABI and a Wasm module without reading Rust. |
| `./check.sh smoke` | Regenerate and compare vectors, verify Lean and run all four test configurations. |
| `./check.sh sweep` | Validate receipts and refresh changed modules only. For one new module use e.g. `./check.sh sweep routes`. Limit the sample to 40 faults and two jobs. |
| `./check.sh bench` | Print paired depth-key timings and bootstrap intervals. |
| `./check.sh record` | Replace vectors deliberately after reviewing a change to the Rust oracle. |

`RC_JOIN_CHECK=1` is for the lead's combined runner. It leaves integration
to the parent. The local default validates the nine physical counts and
uses the lead's production join in GROUPS.tsv order. oracle/link.py
includes the imported shared contracts missing from shared/sources.order.
The original five files have a frozen sweep in oracle/sweep.json.
oracle/rows.py reconstructs that input using the identical lead provider.
See mutation-survivors.tsv and oracle/cases/mutation-survivors.tsv for
equivalence explanations. The suppression and changed-answer controls
exercise different paths. See REPORT.md for their scope.

## Accounting

The ledger uses the brief's 4,719 physical lines. The shared inventory
adds one empty terminal row per file. The eleven K implementation files
contain 700 lines. The count excludes providers and test scaffolding.

| Scaffolding | Lines |
|---|---:|
| Rust reference, extraction and generated comparisons | 424 + 128 + 285 |
| K replay, module tests and recorded vector rows | 400 + 268 + 1,835 |
| Rust adapter fragments and installation script | 359 + 205 |
| Integration runner and linker | 156 + 49 |
| Skip controls and answer probes including injection | 87 + 170 + 34 |
| Mutation runners, checks and hand-seeded faults | 79 + 111 + 34 + 24 + 35 |
| Timing harness | 76 |
