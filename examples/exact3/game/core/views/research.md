# View port observations

The initial pixel trial uses the render fixtures plus saturation cases
and a seeded sample. Keep the product and half in f32, then widen to use
the available signed saturating conversion. The three arms agreed.
For the baseline compare the same pixel inputs in alternating paired
release runs, check equal sums and report process peak RSS. Timing
includes the generated binding. No shipping decision follows.

The baseline in bench.csv alternates two million conversions per
sample. Extract the exact closure in view.rs, substitute its scale
parameter and time with black_box. An earlier trial charged Rust
for a fresh View on each call and is excluded. The isolated formula
was faster in Rust. Peak RSS includes the process launcher and runtime.

The around cursor records an effect before yielding. Original Rust
Clock runs provide complete event traces, including refusal on either
hook, initial and mid-batch pause, and rollback inside the after hook.
The first replay failed 9 of 14 tests because the driver counted a
second same-tick rig request as a second step. It now distinguishes
request from effect. History supplies the pause-adjusted count.
