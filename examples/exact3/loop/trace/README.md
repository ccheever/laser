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
| macos_hourly_units, macos_identities | lo_trace_mac, lo_trace_identities | Units lends catalog data. K selects units and constructs identity bytes. Rust collects the public BTreeMap. |
| coverage | lo_trace_coverage | K collects included provisional indices and counts untraced simulator rows. Caller supplies the predicate. |
| refusals | lo_trace_audit_read, lo_trace_refusals | K owns change detection, the rename index, sorted unique findings and work counters. Caller supplies the previous revision on demand. |
| Snapshot, snapshot | lo_trace_directory, lo_trace_snapshot, lo_trace_delta | K controls traversal, filtering and naming. Host opens directories and returns metadata. |
| Capture, Capture::begin, Capture::finish | lo_trace_step operations 3 and 4, lo_trace_events | The Rust handle retains both projections and the event path. K computes the ordered delta, verb set and peak. The guard retains its scratch directory. |
| request | lo_trace_request | K marks the command chosen for each id, preserving partial edits on failure. |
| refresh_apple_trace | lo_trace_step operation 5 | K orders effects, selects needed jobs and decides whether to replace a row or persist the file. Lock and temporary handles retire on failure or completion. |

## Boundary of the port

The seven production fragments total 1,087 lines of K. They import the
frozen shared records, the unit catalog and three pure functions from
the units group. The eight base modules in vendor/base are byte copies
of snapshot 007. Together they add 1,869 lines. The K library builds
from these files without reading the Rust tree. See NOTES.md for the
projection, read plan, directory handles, request sequence and staging
in the combined graph.

The observation file stays partial. K owns the typed JSON visitor,
recording hash, row formatting, command quoting, ordered audit indices,
deltas, simulator events, dependency closure, outcome classification,
stale-read check and refresh sequencing. Rust converts host rows to and
from word projections, allocates output buffers, retains the live Capture
and Observation objects, iterates OS directory entries, reports OS
errors, and applies the K decisions to Rust commands, Work and results.
The test build retains serde derives on Observation for fixtures. Rust
still assembles the public serde_json::Value, including elapsed seconds.
The adapter calls the original units loader, Inputs, Guard, storage lock,
timings, dispatch, filesystem, tempfile and clock interfaces. The K
step drives these coarse operations. A complete port requires the other
owners' native interfaces and a shared lifecycle for those handles.

The checks tests all run through the K overlay and their captured audits
run independently under laser test. The macOS binary case exercises
the native overlay, including interruption. In hourly/apple_trace_tests.rs
the two Guard tests and the undersized reservation fixture exercise
other owners directly. The provisional table case and the two table
helper callers use K. See coverage.csv for conservative row claims.

## Reproduction

Use the pinned environment with LASER, LASER_LEAN_CHECK, K_PIN,
EXACT3_PIN, RUST_TREE, CARGO_TARGET_DIR and LASER_CACHE_DIR set. Run
`bash check.sh` from this group. All Cargo calls are offline and locked.
The macOS integration tests require Xcode with simctl. On Linux the
platform exclusions are recorded by name. The driver creates isolated
indexed scratch workspaces. It checks byte equality of all three test
sources, the stock and overlay result sets, and binding witnesses. It
runs the staged record probe when the other three groups are present.
The probe is also available as `python3 -B oracle/join.py`.

The differential check regenerates the Rust vectors, runs the portable
suite on all three laser test arms and executes the same tests in Wasm.
Native generators compare a million observations and a million event
logs. The control driver substitutes the expected scalar at each ABI
entry individually and requires detection of the missing K call. The
mutation check validates the saved sweep against compiler and content
hashes. It reruns missing or stale sweeps with kmutate. Remove the
generated oracle/sweep directory in a disposable copy to force a full
rerun. See mutation-survivors.tsv for equivalence arguments.

Run `bash check.sh bench` for raw paired refresh-command measurements.
See research.md for the measurement method, failures and limitations.
The workspace has no dependent of exact-loop, so no rung 3 claim is
possible at this pin.

## Scaffolding

The Rust oracle has 453 lines including the generated-input drivers
and bypass controls. The two adapter files add 740 handwritten Rust
lines. The runner has 610 lines of Python, 14 of JavaScript and 14 of
shell. The two test fragments add 415 K lines. These physical counts
exclude vectors, generated bindings and the temporary code assembled
in the build directory. None count as ported Rust.
