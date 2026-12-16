# Scroll and regression cases

Run `./check.sh` with the lane environment. Cargo enables development
for all five targets. Portable selects three targets. Standard adds
exact_native, exact_typography and exact_canvas_images and runs all
five. Native also sets exact_host_appkit to select the two padded
row tests and the alternate list reserve rules. The latter is a
configuration of the engine on Linux, without an AppKit runtime.

First run all original Rust tests. Then observe the branches reached
in post and take_revision, together with actual motion operands,
result bits and quiet window requests. The final run substitutes
ce_post_step, ce_engine_revision, ce_input_motion and
ce_scroll_quiet_interval from the engine and input groups. Cargo
compiles the same tests and fixtures. Projection, measurement,
report parsing, handlers, list positioning and the allocations
counted in these tests still use the Rust providers.

Two cases in scroll_allocation.rs exercise exact_scene directly.
The separate producer comparison feeds their tables to K and compares
child and text packing against their own Rust revisions. See
[research.md](research.md) for what the allocation probes establish.
