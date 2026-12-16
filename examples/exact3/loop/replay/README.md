# Hourly replay

This experimental interface follows [PLAN](../PLAN.md). Each name in
the K column has the prefix `lo_replay_` unless it begins with Lo or
LO_REPLAY_. The table is the intended interface. [Coverage](coverage.csv)
tracks delivery. Rust remains the reference. The caller lends validated
UTF-8, catalog rows and initialized storage. Replay owns the contents
until it publishes a result. The caller keeps the backing storage alive
until the last reader releases it. Missing IDs use 0xffffffff.

| Rust | K | Owner and lifetime |
|---|---|---|
| layout::row_directory, early_target | directory, early_target | Replay frames the digest parts and publishes the hex bytes. |
| jobs_for, jobs_with_timings | jobs | Replay assembles LoJob rows and names from the catalog, commands and readings. Schedule resolves publisher edges. |
| product_phase, artifact_key, early_row, early_rows | product, artifact, early, layout | Replay filters the artifacts group's keys, then assigns early pool resources. |
| compilation_job | compilation | Replay gathers shared writers in job order. |
| Dispatch, new, with_timings | LoDispatch, layout | Layout keeps jobs, early flags, private targets, limits, recorded index and label until dispatch releases it. Dispatch supplies limits. |
| Dispatch::early_targets, first_target, live_targets | targets | Replay publishes target indices in retention order. |
| replay::Run, WORKERS | LoRun, LO_REPLAY_WORKERS | Caller receives ordered start events. |
| estimate, simulate | estimate, simulate | Replay owns fallbacks, pending, active, completions, charges and committed runs. Schedule selects the next eligible job. |
| Projection, from_record, durations, shared_writers, overrun | LoProjection, project_rows, durations, writers, overrun | Replay retains separate full and measured jobs, run times and compilation totals through both temperatures. |
| timings::FILE, RECORD_PATHS, AUDIT_SOURCE, MAX_PHASE_SECONDS, DATA, HOSTS | LO_REPLAY_FILE, paths, LO_REPLAY_AUDIT, LO_REPLAY_PHASE, data, host | Immutable paths and host order belong to replay. |
| Locations, read, in_revision, checkout | LoLocations, step, resolve | Replay chooses the location. Host performs stat, read and process requests. |
| Evidence, Timing, Timings, load, checkout, parse, parse_at, get, values | LoEvidence, LoTiming, index, parse, lookup, values | Replay keeps the last row per identity and evidence kind and publishes effective readings in key order. |
| identity, collisions, unit_file, is_data | identity, collisions, unit_file, data | Replay selects identities and audit triggers over borrowed declarations. |
| Refusal, refusals | LoRefusal, audit | Replay orders diagnostics, suggested appends and per-host ceiling checks. Policy supplies bounds. |
| appended, concurrent_conflicts | appended, conflicts | Replay checks the base prefix and the evidence keys in each suffix. |
| replay_tests::acceptance | Rust test oracle | Test fixtures and assertions remain in Rust. |

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. Use `bash check.sh bench` to compare
optimized implementations. Tests, adapters and generated bindings earn
no port credit.

The first slice uses 34 Rust lines in the location oracle and 32 in
the timing harness. No adapter is installed in this slice.
