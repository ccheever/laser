
## Baseline protocol

Run ./check.sh bench for seven alternating pairs, elapsed nanoseconds
for a whole loop and cumulative heap allocation bytes in its Rust
allocator. Keep all samples including the first and check equal sums.
The K calls use stack or caller buffers. This excludes stack high water,
libraries and host process RSS. Compare the optimized source body with the
optimized generated ABI, including the call cost. Contention makes this
a smoke measurement only.
Workload alternates missing first example and different first fence. Rust formats the diagnostic, K returns the section and status.

## Guide integration

The chapter checker validates UTF-8 using game/math's unchanged game-data
snapshot, scans the first opening and subsequent closing comment, and
checks for the exact fenced body. Status carries the first section and
failure kind. The Rust bridge formats the public error. It reads the
original Rust chapters for the source check and stages the forwarded
module separately. It does not change source-cap accounting.

The World supplies borrowed positions, raw input and the roll. K computes
dot positions, shifts, velocity, clock steps, batch count and the order of
tick and chime calls. K describes five shelf bodies, motion, the hop and
ray and decides touch updates and publication. The game engine still owns
access guards, borrowing, storage, typed components, physics, clips, view
objects, audio and rollback. The actor and shelf projections are local
interfaces. The guide still relies on Rust for typed setup, artwork and
bindings builders, steering calls, save and scenario orchestration, and the
host. No native World imitation is linked into K.

The first integrated run passed nine tests and failed
`physics::tests::the_physics_examples_run` at core/src/resources.rs:172
with "the resource `exact_game_guide::physics::Shelf` is borrowed, so it
cannot be written". Holding the old resource guard across publication
was incorrect. The bridge now copies the old value before calling the
K publication predicate and reacquires only on a change.

The mutation that made the renderer request loop unconditional passed the
initial suite. test_guide_order now checks the two requests and the final
zero explicitly. The original source budget tests read only the Rust tree.
They are host checks and carry no K behavior on their own.

## Extended adapter

The scenario sequence now drives the actual builder, including cue and
message assertions before release, and the rollback, replay and budget
checks. K schedules Actor, Dot, global counter and tile publication, and
provides camera, input binding and shape parameters. The staged guide
asserts equality of the original test module before compiling it. A
first link during another Cargo build reported that exact_gpu_metal
was unavailable in rlib format. Retrying with the completed file fixed it.
The presentation loop deletion survived a sampled mutation after these
additions. test_guide_present_order exercises every tag and the stop.

The seven-pair median for 20,000 checks was 410,813,666 ns and 2,720,000
allocated bytes in Rust, 21,193,792 ns and zero allocated bytes in K.
Formatting the diagnostic is additional Rust work. Treat this as a
baseline for returning a status, without a speedup claim.

The extended adapter passed ten unit cases, two content-save cases, two
source checks and 46 save-check cases. One timing case remains ignored by
the reference. Eight spatial doctests passed with the staged extern.
The first rustdoc invocation lacked CARGO_PKG_NAME. Two spatial examples
then gave E0432 on exact_game_physics_3d because the early artifact list
omitted the dev dependency. The completed Cargo list resolved it.
The section generator checked one million additional Rust strings and
diagnostics at the native boundary. Generated comparisons supplement the
three-build replay. They run on the native build only.
