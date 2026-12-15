## Limits

Literal Limits constructors harvested from the Rust tests plus boundaries and a seeded sequence cover invalid speed, turn rate and tick rate, and bitwise tick duration. K widens the unsigned divisor to f64 before rounding to f32. The generated API feeds the original panic and delivery mechanisms in the scratch overlay. The 65 steering tests and 25 Lantern Field tests pass with two ignored in each package. The alternating combined check and duration benchmark includes both generated calls. See oracle/bench.txt for raw timings and joint RSS. The K math provider is vendored unchanged. The initial local interpolation helper was retired in the provider pass described below.

## Direct motion

K computes projection, facing, turning, finite pursuit and evasion, seeking, slowing, deterministic wandering, obstacle steering, first-contact limits and 25-step bisection. The host lends 22 input words, the two rolls and seven result slots. K selects validation order and requests rolls and path entries. Rust supplies the requested input and transports the refusal. A first integrated run failed the 600-tick digest (0xf8edc1df9a76dda2 versus 0x266073a91a09ee08). Shadowing calls in scratch isolated one ULP in avoid. Storing the angular factor as f32 gave the required intermediate rounding. The unmodified digest now passes alongside the boundary and seeded tests. See BLOCKERS.md for the emitted constant issue. Record-valued internals, nested records and floats require the fixed join in modules.

## School

The FilterSchool fixture is extracted from edges.rs. Both exclusion choices
and four weight combinations produce eight bitwise velocity/facing records.
The first narrow seed returned NaN instead of the expected wrong direction
because the nonfinite norm guard was missing. Restoring the guard passed the
original seeded law. The host owns the spatial view, pose storage and work counters. K selects scratch retention and checks projection generations. The last pass below also moves ordering into K. K streams
each neighbour into a fixed ten-word reduction and computes the movement.

## Blends and delivery

The accumulator is sixteen u64 words including seven saved candidate words
for bit-preserving fallback. K advances only through visited waypoints.
The caller supplies iterator elements in order and renders K refusal codes.
The finite, length, radius, plane, priority and weight decisions use the
Rust tests and 145 three-arm records, including pairs with f32::MAX
weights. Delivery builds use an additional package-specific cfg.
Typed argument conversion, token formatting, unwind and caller tracking remain
Rust. K has no panic or unwinding and the current data module exposes
only a limited set of typed diagnostic shapes.

## Provider and optional runs

Removed the initial interpolation stand-in. The build invokes the vendored
math expander for mix.def and pose.def with the data UTF-8 helper, then
joins its generated K definitions with the unchanged mix and vector files.
Both opt-in school measurements pass. The original native example printed
0x266073a91a09ee08. The example fixture still uses Rust Sim, registration, component derives, transforms and spatial queries. K now requests the simulation and hashes the steer words each tick on both native and Wasm.


## Final school path

The refreshed overlay removes the unused Rust motion algorithms. The
debug scan seed asks K for wide distances. The normal path selects and
orders through st_selection and the unchanged snapshot 002 base_sort64.
Keys, positions and selected rows use three additional warmed host vectors.
An extra private three-arm test checks stale generations, capping before
ordering and the index-order seed. The standalone Wasm runner executes the differential vectors. The separate opt-in measurements also pass with this scratch layout.

## Delivery bytes

The oracle extracts every literal Refusal fixture, the original encoder,
zeroing helper and wire verdict from delivery_refusals.rs. It flattens
typed argument records in preorder while preserving float bits. K writes
the wire representation with the game/data refusal and codec helpers.
The K vectors include expected receipts, absent and zeroed receipts, and the
narrowed speed variant. The host still raises and catches the actual Rust
panic. The oracle classifies Any in Rust and replays absent, shared and wrong-type tags with the receipt bytes in K.
The receipt writer itself has rung 2 evidence. The file's integrated
rung covers the K decisions reached by the four steering or five collision
delivery tests. There is no cross-language unwind claim.

## Final integration

The original private coincident direction, project and dir functions run together in the oracle for space, XY and XZ. Wrap boundaries, duration rounding and wander rolls guard typed binary32 arithmetic. The 600-tick, 300-mover driver returns `0x266073a91a09ee08` on native and Wasm. Rust opens the fixture and gives K the ordered velocity and facing words. K supplies the seed and count, streams the digest and writes the native line. The Wasm game links the verified ABI C compiled with freestanding clang because the direct Wasm target cannot emit an ABI object. The original tests keep their own unmodified script.

The mixed tests passed 65 local, 25 Lantern Field, two opt-in measurements and four delivery tests. Two Lantern Field tests remained ignored by default. Rust retains const builders, typed panics, View access and backing lists. Iterator and random requests, validation order, projection slots and neighbour ranking run in K.

The checks scan joined declarations and calls, literal byte comparisons, integer slices and fixed local arrays. Floating-point arithmetic was reviewed separately. Both K targets also built with the Rust source path absent. The shared input is provider revision ff3c572c6. The module list names the exact files used. Snapshot 002 and the provider files are copied unchanged where used. There is no local game engine substitute.

## Compiler and mutation audit

Binary32 literals used for arithmetic in motion are explicitly bound to typed locals, including the half-turn and full-turn wrap calculation. Tests include positive and negative three-pi wraps, projection singularities, zero turn and speed, swept contact rounding, tiny evasion distances, avoidance faults and blend selection. The argument tests cover simultaneous invalid fields. Replacing a nonzero-start test loop with three independent assertions resolved a Lean cutpoint failure without removing a coordinate. K now selects the 18 diagnostic templates, argument order and Debug mask. Rust formats each individual token and supplies the typed panic.

## Checkout audit

The check ran from a Git archive on macOS arm64 using Laser 378c10b8 and rustc 1.100.1 (20ddd0171 2026-11-25). Scratch contains the overlay and all generated outputs. The native and Wasm builds used the same joined K inputs with the Rust tree unset. Linux x86-64 was unavailable for execution. A separate native run with entry counters added to a scratch copy of the generated C reached all 88 package implementation functions through the vector and private test suite. Entry counts show reachability only.

The [sample log](oracle/kmutate.tsv) covers 40 seeded faults in each of 8 implementation files. Of 320 changes, the initial replay refused 293. Follow-up cases caught 22 more, including 2 with a runtime refusal or trap in the changed program. The other 5 have [equivalence arguments](mutation-survivors.tsv). For follow-up verification we ran separate Wasm entry points for the affected private tests with each changed function and its callers isolated by renaming. Each of the 22 changes was also rejected individually by the full Wasm replay in a fresh package copy. The fixed mutation suite runs independently in the ordinary check.

## Final measurements

All 229 Rust vectors and 21 private tests passed on optimized native, sanitizer, Pilot and Wasm. All 39 fixed mutations were detected. Lean approved 1176 of 1507 sites per target under entry assumptions. The other 331 sites retain runtime checks.

For dt_100000, 11 paired release samples had matching checksums. Rust took a median 184,792 ns and K including the ABI took 291,375 ns. Joint peak RSS was 2,146,304 bytes. These samples cannot isolate per-language memory or predict frame times. See [raw samples](oracle/bench.txt).
