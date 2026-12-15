# Convex contact

The first slice calls the pinned private rounded functions through an
observer appended to a scratch copy. There are 30 clipped spans, 60
segment pairs, four face-tilt checks and 44 capsule contacts. A previous
normal breaks coincident-core ties. Parallel cores keep two separate
feature IDs only when the overlap and tilt checks both pass. Native,
sanitized, Pilot and Wasm agree with Rust on these cases. The first
observer build used debug-only counters with release dependencies and
failed with missing QueryWork and Work.counts. The observer now matches
the release dependency configuration.

The expanded sample includes 36 hull inputs, 48 box feature checks,
44 plane clips and 44 witness reductions. The hull build checks each
oriented plane against every submitted vertex. It sorts directed edges
in place by endpoints, direction and face using a binary heap. Invalid
topology returns the first error in Rust's order. The test probes read
the normals through an identity-frame geometry, which may normalize
signed zero. The vector comparisons themselves keep both signs distinct.
