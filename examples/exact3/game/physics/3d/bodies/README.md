# Rigid body motion and authoring

`p3_body_read` takes a value assembled from borrowed rows and validates it
in source order. A missing transform, a parented root, invalid inertia
and a bad target have distinct statuses. The caller publishes the body
only on success. Sync clears momentum, projects singular spin and
recomputes the world inverse inertia. Drift can take a previously
computed turn. The binary64 momentum stays in P3Spin between turns.

`p3_body_apply` is the native projection of those operations. The wire
record has an integer axis tag. Within K, P3Body contains the frozen
P3Spin and its P3Axes sum. The operation numbers are 0 for read, 1 for
sync, 2 for acceleration, 3 for drift, 4 for drift with a supplied turn
and 5 for inspection. The reply includes the motion predicates and
centre offset. The adapter loans the World columns and parent link. `p3_body_load`
resolves the five presence bits using the public `P3BodyRow`, the
physics-core gravity default and K defaults for the remaining fields.
The generic `read<C>` projects an opaque candidate selected by
`p3_component_slot`. The client supplies that type's Default value.
The simulation still owns the longer-lived World outside this file.

Automatic mass borrows thirty words per part. These contain a 17-word
geometry frame, ten pose components, a sensor flag and a range into the
sealed geometry store. Ten words per part suffice for intermediate
volume, centre and inertia. K selects the power-of-two scale, accumulates
and translates moments in order, then restores the units in binary64.
A failed assembly publishes no mass. Authored mass properties can
preserve a negative zero even where pose canonicalization removes it.

Run `./bodies/check.sh integrated` from the crate directory. The observer
builds actual worlds, records all fields of accepted bodies and records
the first error of each refusal. Replays also check spin projection,
inverse blocks, dense and tiny parts, prescriptions, joints and shape
references. The adapter installs the geometry projection in the same
copy of the game workspace. Its observation pass bypasses each selected
entry in turn and requires a difference. The original tests run in
another copy without the observer.

The command `./bodies/check.sh verify` records only the K replay and
Lean site counts. This is the intermediate source checkpoint. Full
checks also re-harvest the Rust results, compile the generated bindings,
compare native output and reject the edits in oracle/mutations.tsv.
