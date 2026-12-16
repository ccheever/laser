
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

## Scene graph and error comparisons

scene.lsrk imports fields.lsrk. Numeric flags replace bool fields which
the slice ABI rejects. Each call returns the actor and writes exactly
the requested number of DotPlacement rows. GuideClock advances before
steering. The adapter lends the input topic and the decode result to
guide_lift. K chooses which values contribute. K also emits the bytes
of tile_level and check_examples errors. The million-case comparison
checks those bytes against the original linked crate. The sound and
scene builders still require the World and the named 2D library types.

The new sweep used kmutate scene.lsrk with seed 709, max 40, jobs 2,
fast command python3 oracle/fast.py scene and full command python3
oracle/fast.py scene full. The lane pin, digests and original TSV are
under oracle. Thirty edits failed fixed vectors immediately. Five more
failed exact lengths on wasm (python3 oracle/edges.py). The five
remaining changes have the following domains.

* Line 19 admits zero dots into a helper. The caller refuses zero
  through guide_valid before reaching that helper. This does change
  the precondition for a direct out-of-contract call.
* Lines 44 and 45 constrain private writes. The three sequences end at
  most at byte 81 of a buffer of at least 96 bytes, even with a 32-byte
  label. The offset and its sum never reach capacity. Replacing the
  subtraction by addition cannot overflow for a real 96-byte buffer.
* Line 57 writes the shortest missing-section prefix unconditionally.
  For issue 1 the next write replaces it with a longer prefix. For
  issue 2 the combined prefix, label and suffix are longer than that
  write. No extra byte remains in the buffer or the returned string.

The old timestamped benchmark still measures only the section status.
It predates the K error writer. It is not a timing for the full check.

## Shelf

shelf_layout writes the five body requests in order. Rust binds each
returned handle to the slot selected by K. shelf_contacts consumes phase
observations and stops at the first began event. On checked overflow
the caller panics before the ray or a resource write. With wrapping
enabled the count becomes zero. The four independent rustc profiles
exercise both the value and caller-visible state after a caught panic.
shelf_sleep distinguishes an absent velocity from a present awake row.
It ignores later missing rows once an awake row determines the answer.
All 40 sampled shelf edits were refused by the fast replay.

## Source ceiling

The Rust test file remains unchanged. The extra comparison appends a
separate test to a scratch copy so that it can call the original private
walker and predicate. The K walk consumes all three counts, excluding the
specified chapter or none, and checks both bounds. The harness compares
the four totals, then ten thousand generated strings against str::lines.
All 40 possible mutations were rejected by the fast vectors. The source
row stays at differential rung 2 because the original filesystem test
does not call a library adapter.


## Floating inputs

python3 oracle/extra.py compiled a separate optimized caller after
the full run. It covers 40 tuples, varying signs of zero, infinities,
NaN, a subnormal and extremes one operand at a time. It compares pose
coordinates against the linked physics::at. The other scalar checks
use the original arithmetic expressions, including the pointer divisor.
The normal harness runs the same supplemental stage with its artifact list.

The final source-ceiling run used a separate output folder and the
same offline locked Cargo artifacts as the other Guide runs.
$CARGO_ARTIFACT_ROOT in its log identifies the original Cargo target
folder. The ordinary run builds these under $CARGO_TARGET_DIR.
