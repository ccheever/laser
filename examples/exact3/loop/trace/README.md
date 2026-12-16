# Apple trace

Experimental port of the observation owner in exact-loop. The four rows
in coverage.csv delimit this group. The original Rust tests remain the
oracle. The lead's PLAN and frozen types define the cross-group interface.

## Interface and lifetime

| Rust in hourly/apple_trace.rs | K counterpart | Owner |
|---|---|---|
| FILE, REFRESH | LO_TRACE_FILE, LO_TRACE_REFRESH | Immutable bytes in the module |
| Observation (id, command, build_prepare, recording, provisional, writes, simctl, slots) | LoObservation in types.lsrk | K builds checked rows. The receiver retains the text, list and option tables until release. |
| Observation::recording, identity, recorded_for | lo_trace_recording, lo_trace_identity, lo_trace_recorded_for | K serializes the identity tuple and hashes its length and bytes. The digest excludes the id and provisional flag. |
| parse | lo_trace_parse | K owns field presence, ordering, defaults, errors and the set of ids. Publish only after the final delimiter. |
| refresh_command, orphan, stale | lo_trace_message | K quotes ids and writes diagnostic bytes. Caller supplies the output window. |
| macos_hourly_units, macos_identities | lo_trace_mac, lo_trace_identities | Units lends catalog data. K selects and orders identities. |
| coverage | lo_trace_coverage | K collects included provisional indices and counts untraced simulator rows. Caller supplies the predicate. |
| refusals | lo_trace_refusals | K owns change detection, the rename index, sorted unique findings and work counters. Caller supplies the previous revision on demand. |
| Snapshot, snapshot | lo_trace_snapshot | K controls traversal, filtering and naming. Host opens directories and returns metadata. |
| Capture, Capture::begin, Capture::finish | LoTraceCapture, lo_trace_step operations 3 and 4 | Capture retains the before image and event path through finish. K computes the ordered delta, verb set and peak. The guard retains its scratch directory. |
| request | lo_trace_request | K marks the command chosen for each id, preserving partial edits on failure. |
| refresh_apple_trace | lo_trace_step operation 5 | K orders load, dependency closure, dispatch, reporting, reread and replacement. Lock and temporary handles retire on failure or completion. |

The table describes the target interface. See coverage.csv for implemented
work. One request consumes one attempt. Keep the first failure during
cleanup. Ignore stale replies and discard unpublished work on a trap.
The host performs OS calls and supplies other groups' results.

## Evidence plan

Run `bash check.sh` with RUST_TREE set to the pinned checkout, the Laser
compiler and checker selected, and both build directories set. For a
baseline run `bash check.sh bench`. Compare optimized calls to construct
refresh commands on identical fixture ids, alternating order and recording
raw times and peak resident memory. These samples establish no parity claim.

The pinned workspace has no dependent of exact-loop. The binary integration
test exercises the public entry but cannot establish rung 3.
