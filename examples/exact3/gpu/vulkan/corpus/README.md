# Vulkan corpus replay

This group supplies test inputs and adapters under the [Vulkan plan](../PLAN.md).
The production manifest is empty. The six assigned paths define no public
production API. Rust owns test generation, expectations and the build hook.
The table includes test-visible items and planned integrations. Only measured
calls in [evidence.json](evidence.json) count.

| Rust item | K consumer or remaining boundary | State owner |
|---|---|---|
| build.rs main (both configurations), bake_corpus::main, emitted baked and baked_compute | Cargo and the pinned SPIR-V validator, then queue registration pending | Cargo owns output files. Rust owns shader sources, layouts and baked artifacts. |
| fixtures::Case (name, frames, capabilities, bytes, direct), cases, blend_constant, copy_texture | gv_commands_classify and device frame input, gv_queue_submit pending | Rust owns named frames, fallback commands and expected pixels. |
| generated_frames::SHADER, sequence, command_kind | gv_commands_classify and device frame input | Rust owns shader text, seeds, handles, bytes, frame cuts and kind names. |
| corpus::reseal, installed, pinned_fixture, rewrite | Pending queue manifest registration and verification | Rust test code owns artifacts and rewrites. |
| corpus::oracle, native | Host device opens, gv_queue_open pending | Host owns both physical devices. |
| corpus::Order and Order::check, replay, withheld | gv_queue_reap and gv_queue_faults for completion prefixes, gv_queue_submit and gv_queue_poll pending | Queue decides completed and publishable prefixes. The test owns ordering assertions, deadlines and readbacks. |
| generated::Output, collect, compare | Full reply, trace and validation comparison pending live queue | Rust owns both result maps, messages and discrepancy counts. |

The caller lends a complete command projection for one synchronous call.
K returns work kind, native tail, recording decision and borrowed-target
refusal. Rust retains the frame and verifies the complete returned loan.
No driver result can be inferred from a classification.

Run `./check.sh` with the lane environment or set RUST_TREE to the pinned
Exact3 checkout and supply the compiler, pins, caches and target directory
from PORTING.md. The starting harness has 42 Rust and 40 Python lines.
