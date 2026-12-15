# Motion in exact-game-core

The public names follow the [core interface](../README.md). The lead supplies
the base join. Append the files in [join](join) once, before looks and frames.

| Rust in sampling | K | Storage |
|---|---|---|
| sampling::TEXT | GC_SAMPLING_TEXT | Constant UTF-8 bytes from the same typed tokens as CPU sampling |
| exact_track_started | gc_sampling_exact_track_started | Tick and start as low and high u32 words |
| exact_track_past | gc_sampling_exact_track_past | Call after started |
| exact_track_ticks | gc_sampling_exact_track_ticks | Low words within the window |
| exact_track_units | gc_sampling_exact_track_units | Whole and fractional units |
| exact_track_fraction | gc_sampling_exact_track_fraction | Words, caller phase, start phase, duration, curve tag and precision flag |
| exact_track_ease | gc_sampling_exact_track_ease | Curve tag and f32 parameter |
| exact_track_f32 | gc_sampling_exact_track_f32 | Scalar endpoints and fraction |
| exact_track_colour | gc_sampling_exact_track_colour | Packed RGBA endpoints and fraction |

The sampling functions retain no state. Looks owns Track, Phase and Curve,
including retarget validation and the conversion from a track to a deadline.
Motion supplies the fraction used by those operations. Integration owns the
combined TRACK_WGSL.

| Rust in deadlines | K | Publisher |
|---|---|---|
| Keep, Keep::DEADLINES | GcKeep, GC_KEEP_DEADLINES | Schema selects the static stage, publish and moving operations |
| DeadlineFault | GcDeadlineFault | Development seed, in Rust order from OneTickEarly through IgnoresOverlay |
| Registration::seed_deadlines | gc_registration_seed_deadlines | Registration supplies a checked seed |
| Sim::looks_until | gc_sim_looks_until | Keeper returns a serial-matched optional tick |
| Sim::tracks_moving | gc_sim_tracks_moving | Keeper combines world, pause, clock and borrowed overlay |
| Sim::deadline_work | gc_sim_deadline_work | Keeper counts reads, sets and contraction copies |
| Sim::deadline_storage | gc_sim_deadline_storage | Keeper tracks peak rows and staging capacity |

A frame owns a keeper root. Looks lends row keys and optional ends to staging.
The keeper owns admission, pending edits, index links, latest end, ordered
running rows and reclamation. Stage before changing the published serial.
A failed read discards pending edits and leaves the published index available.
Detach a shared root before writing. The host supplies storage for K loans
and owns the lifecycle of the enclosing simulation.

## Running

Run `./check.sh build` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set. It needs no Rust source. It rebuilds the math
expander and checks the committed sampling.lsrk before building native
and Wasm libraries with Lean. Edit sampling.def to change sampling.
Use the expander in the build output directory to regenerate the checked
source. Node runs the Wasm tools. Set COMPILER_PIN outside a coordinated
checkout to record the compiler revision instead of a binary hash.

Set RUST_TREE to the Exact3 checkout and run `./check.sh` to recreate
[evidence](evidence.json). The check uses the workspace Bun pin when
available. Allow several minutes for Pilot and the full Cargo suites.
The printed scratch directory holds generated vectors, ABI bindings,
mutant outputs and the isolated integration copy. Run `./check.sh bench`
for ten pairs of 1,817,856 fraction calls. Times are ns. Linux peak RSS
includes harness and launcher costs.

## Boundaries

K owns the deadline store and all decisions about rows, serials, work and
capacity. [The call sequence](NOTES.md) specifies how to preserve an
unpublished transaction across a larger storage loan. A trap invalidates
the job. Only trusted, initialized root and batch buffers are inputs.
A caller can retain no row cursor across mutation. There is no global
registry or persistent host address.

The adapter supplies backing storage, Rc uniqueness, registration and
look traversal in Rust. It turns K offsets into owned diagnostic values.
The tests that compile the original shader source independently can still
read that source. The integrated library resolves the sampling module to
ABI calls and takes its text constant from the K expander. The rest of
core and the dependent are ordinary Rust. Test-only projections of Looks
do not count as a port of that group.

## Scaffolding

The differential harness, benchmark, generators, receipts and K tests
directly under oracle/ contain 1,568 source lines. The forwarding adapter
under oracle/adapter/ contains 298 lines. The check driver adds 45 lines.
These counts exclude generated build output, pinned data and production K.
The [frame vectors](oracle/frames.csv) include a digest of every staged and
running row. [Phase ranges](oracle/ranges.txt) list duration, curve tag and
the four Rust answer words at the end, start, prior phase and Step boundary.
For unqueried positions the record uses zero padding.
