# Joining delivery

Start with base/join, including GDSip, text and types exactly once.
The manifest here excludes tests, harness code and the base.
History owns the lifetime check, tick policy and fork fault switches.
Saves retains pending streams separately from the emitted digest.

## For the lead

The data dependencies now include game/data/{codec,shape}.lsrk unchanged
and the GDReader declaration projected into reader.lsrk (GDSip is already
in the base digest). If another group also needs these, please move those
three join entries into base once. No changes requested to types.lsrk.

The integrated prelude now uses base/data.join. Keep the three paths in
the standalone join as requested. The scratch adapter calls the lead's
standalone overlay without --joined. The lane's six-row coverage.csv
includes the base entries as directed by PLAN.md. Please count each once
when merging the root ledger.

Delivery now also joins sequence.lsrk (the GDSeq projection) and
vendor/game/data/fixed.lsrk for fixed sequence counts. These are only
in the delivery join. The value calls take caps after payload. Pass
an empty slice for a wire-only shape or supply every Str and Seq cap
as an LE32 word in declaration preorder, including u32::MAX for
uncapped declarations. No change requested to types.lsrk.

At integration d45a2a5d3 the 113-source root build stopped with LSR0105
at joined.lsrk:11357 (tree/batch.lsrk:114). It assigns the result of
gc_pose_compositions to r.compositions, a u64. pose/frame.lsrk:43
returns GcPoseCount. Tree needs to consume the count and handle overflow
before publishing the frame. This falls outside delivery. No shared
declaration change requested.

## Audit handoff at aa1a78cb3

R6 requires a single CSV row per Rust file. Keep the six authoritative
rows under delivery, as oracle/ledger.py requires. Please publish the
combined inventory under a name other than coverage.csv and remove
the six repeated paths from the lead ledger. Only the lead may change
that file. The previous Tree and Pose build issue is resolved upstream.

The shared oracle/adapter/lz.rs makes a four-byte header allocate up
to 256 MiB. Delivery will override that file in the scratch integration.
Please adopt the same capped first allocation and retry in the base
adapter and restore pub(crate) const MIN_BYTES.
