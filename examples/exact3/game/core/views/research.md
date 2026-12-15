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

Audit reads the unchanged game/store statistics helpers from the
World join. An isolated copy of the exact Rust method, taking a
synthetic column from the original store, tests 80 edges including
saturation. Three mutants in gc_camera_new survived a status-only
comparison. A destination sentinel now checks assignment and refusal.

The rig trial uses inline motion words for closed games, with typed
calls for the step and reframe projections. The camera trace compares
current, visible predecessor, motion and refusal at every command.
The replay keeps distinct attachment and presentation stamps and
checks the step clock across restore. Native record imports cannot
carry the nested floats, flags or tags, so the join is still required.

The immutable overlay path stages ordered declarations then departures
through the shared Looks provider. It reserves release capacity before
publishing. The K retry path drains rejected claims and then clears
prior rows. A failed Rust comparison can expose a partial overlay
until retry. The portable specialization instead keeps the last
committed rows until retry and never rolls back the camera that
finished before apply. Tests check the completed camera, one step,
post-retry rows and the report, not arbitrary mid-comparison visibility.
