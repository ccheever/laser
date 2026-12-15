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
