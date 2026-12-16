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
| macos_hourly_units, macos_identities | lo_trace_members, lo_trace_identities, lo_trace_lookup | K selects typed catalog rows and indexes identities in sorted order. Tests borrow the original Rust payloads. |
| coverage | lo_trace_coverage | K collects included provisional indices and counts untraced simulator rows. Caller supplies the predicate. |
| refusals | lo_trace_audit_read, lo_trace_project, lo_trace_refusals | K owns change detection, the rename index, sorted unique findings and work counters. Caller supplies the previous revision on demand. |
| Snapshot, snapshot | lo_trace_directory, lo_trace_snapshot, lo_trace_delta | K controls traversal, filtering and naming. Host opens directories and returns metadata. |
| Capture, Capture::begin, Capture::finish | TraceStore, lo_trace_step operations 3 and 4, lo_trace_seal | K owns command identity, paths and metadata across dispatch. K seals the delta, verb set, peak and digest. The host retains the scratch directory path and session handle. |
| request | lo_trace_request | K marks the command chosen for each id, preserving partial edits on failure. |
| refresh_apple_trace | lo_trace_step operation 5, lo_trace_publish_table | K orders effects, selects jobs, replaces or appends observations and produces the report and file bytes. Lock and temporary handles retire on failure or completion. |

## Boundary of the port

The nine joined fragments and separate native owner total 1,539 lines of K. They import the
frozen shared records, the unit catalog and three pure functions from
the units group. The eight base modules in vendor/base are byte copies
of snapshot 007. Together they add 1,869 lines. The K library builds
from these files without reading the Rust tree. See NOTES.md for the
projection, read plan, directory handles, request sequence and staging
in the combined graph.

The observation file stays partial. The K visitor decodes rows and
constructs the audit flags. The shared tree digest hashes the compact
identity tuple. TraceStore retains typed metadata until the second
snapshot is complete. A host transfer is still needed between that
owner and the ordinary K graph. The public report is a K token stream.
Rust maps tokens to Value constructors and supplies the final clock
reading. Test fixtures alone need the named fields and serde traits
to exercise the unchanged callers. Their bridge converts a generic
Value to and from bytes and calls the K parser and pretty writer.

Rust owns the transport buffers, borrowed OS paths, and calls into
fs, tempfile, Instant, Inputs, Work, Units, Guard, storage, timings
and dispatch. It invokes the caller's include and previous-revision
closures. The dispatch group owns the tier predicate and command
objects. A session accepts chunks of up to one MiB of bytes or one
million words per call, but a finished table still needs contiguous
u32 windows. Inputs and outputs beyond those windows remain unproved.

The checks tests all run through the K overlay and their captured audits
run independently under laser test. The macOS binary case exercises
the native overlay, including interruption. In hourly/apple_trace_tests.rs
the reservation fixture calls the lead's scheduler on both sides of
the exclusive resource guard. The check verifies those calls and runs
the same test with the reservation entry bypassed. The two Guard tests
still call the Rust artifacts owner directly. The provisional table
case and the two table helper callers use K. See coverage.csv for conservative row claims.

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
logs. Another 4,096 generated command sequences compare file bytes,
errors and every report field, checking finite timing values by bits.
The driver exercises each generated operation normally, then probes a
skipped call and an operation returning the oracle scalar even after a
successful K call. The latter must fail a challenge that changes the
binding's returned scalar. The overlay independently checks successful
return markers for its direct calls. Five public helpers used within K
or by contracts have standalone controls.

The sweep manifest keeps six historical results under their recorded
compiler pin. Four files use focused Wasm checks and three-arm fallback.
The check verifies the input hashes and per-change results. See
mutation-survivors.tsv for the equivalence arguments.

Run `bash check.sh bench` for raw paired refresh-command measurements.
See research.md for the measurement method, failures and limitations.
The workspace has no dependent of exact-loop, so no rung 3 claim is
possible at this pin.

## Scaffolding

The Rust oracle and fixture sources have 691 lines. The two adapter
files add 784 handwritten Rust lines. The runner has 866 lines of Python,
14 of JavaScript and 14 of shell. The test fragments add 673 K lines.
These counts exclude vectors, generated bindings and temporary code
assembled in the build directory. None count as ported Rust.
