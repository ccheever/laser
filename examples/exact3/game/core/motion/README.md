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
