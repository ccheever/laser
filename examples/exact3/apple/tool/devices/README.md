# Apple tool devices

The table fixes the interface before implementation. Names without an
`at_` prefix in the K column take that prefix. Coverage records what runs.
The public fields and variant order follow ../types.lsrk. Rust test files
remain the reference. The host performs requested OS operations and owns
the physical child, channel and file handles until release.

| Rust public item | K target | State and release |
| --- | --- | --- |
| HumanSimulator {udid,name,runtime,state,device_type} | AtHumanSimulator, AtDiscoveryBytes | Inventory job retains text spans for the lifetime of the result |
| is_booted, is_iphone, os_label | is_booted, is_iphone, os_label | Borrow one row, caller takes label |
| Selection {Chosen,Ambiguous,NotFound} | AtSelection, AtHumanChoice | Selection job returns one index and match flag, ordered indices or diagnostic |
| parse_ios_version | parse_ios_version | Borrow text, publish triple on success |
| sort_candidates, select_simulator | rank_rows, sort_candidates, select_simulator | Job owns stable index order, borrows installation and memory sets |
| parse_available_simulators | available_rows, parse_available_simulators | Inventory job filters before publication, releases parser scratch |
| read_remembered, write_remembered | read_remembered, write_remembered | App owns memory after rename |
| parse_launch_pid, log_predicate | parse_launch_pid, log_predicate | Borrow output, publish positive PID or absent, caller owns predicate bytes |
| read_pool_udids, list_available, installed_on | read_pool_udids, pool_merge, list_available, installed_on, devices_installed_set | Discovery job owns deduplicated IDs and probes, pool retains devices |
| boot_and_raise, launch_interactive, spawn_log_stream | boot_and_raise, human_args, human_launch, spawn_log_stream | Human retains device and takes returned log child |
| Seen {App,Refusal,SystemAlert}, Events, next, Drop | AtObservedEvent, AtEventStream, events_next, devices_stream_close | Stream owns deadline, child and receive queue until kill and wait |
| simctl | AtDeviceCommand, devices_spawn, simctl_wait, devices_capture, simctl_output, devices_message | Command owns captures and child through timeout and reap |
| INVENTORY_ARGS, pin, SimulatorPin {runtime,device_type}, validate | inventory_args, pin, AtSimulatorPin, simulator_pin_validate | Static pin, borrowed inventory, caller takes result |
| dispose | dispose | Device owner releases after delete |
| Simulator {id}, create, named, fresh_named, named_for_automation | AtSimulator, devices_lend, devices_commit, simulator_create, simulator_named, simulator_fresh_named, simulator_named_for_automation | Simulator owns only created device |
| delete, Drop, restart | simulator_delete, simulator_restart | Drain PIDs first, retain installed paths across recovery |
| install, start, adopt, stop | simulator_install, simulator_remember, simulator_stored, simulator_start, simulator_adopt, simulator_stop | Simulator owns unique paths and PID list, remove after successful termination |
| documents, launch, tree, tree_in, free_first | simulator_documents, simulator_launch, simulator_tree, simulator_tree_in, simulator_free_first | Launch owns stale removal and document deadline, evidence survives |
| content_size, events, open_url, screenshot | simulator_content_size, simulator_events, simulator_open_url, simulator_screenshot | Caller takes stream and evidence path |
| leases, leases_command, record_lease, claim_lease | leases, leases_command, devices_lease_list, record_lease, claim_lease | Lease owner takes exclusive file on publication, unlink on failed record |

## Running the group

Set LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, LASER_CACHE_DIR and
CARGO_TARGET_DIR in the environment. Set RUST_TREE to the pinned Exact3
checkout. The default is EXACT3_BASE. Run ./check.sh from this directory.
The checker builds a Lean-checked archive, compares freshly harvested Rust
answers to committed vectors, runs the optimized, sanitizer and Pilot arms
and replays the same tests on Wasm. It seeds single faults, verifies the
recorded kmutate sweep, exercises the seeded generator, then runs
the native integration and stock controls. It writes evidence.json and
integration.json. The gate requires the same test names to fail on both
full library builds, with identical totals for passes, failures, ignored
and filtered tests. It rejects a missing test summary, an unexpected
exit code or a failed focused suite. A matching upstream failure still
prevents a rung 3 claim.
The scratch tree is CARGO_TARGET_DIR/devices. Set AT_SDKROOT to override
the macOS 26 SDK selection on a host with newer TAPI stubs.

| Command | Work |
| --- | --- |
| `./check.sh build` | Build the archive and bindings without Rust source |
| `./check.sh replay` | Use committed inputs without invoking Cargo |
| `./check.sh harvest` | Refresh vectors deliberately, then run three-arm parity |
| `./check.sh differential` | Run through explicit mutations, record rungs 1 and 2 only |
| `./check.sh survey` | Resample the 20 production and three fixture files with seed 1. Pass filenames to limit a refresh |
| `./check.sh integration` | Link the two module filters, iOS pool and simulator binary |
| `./check.sh full` | Compare both full libraries to stock with the process exclusion below |
| `./check.sh generated` | Run the deterministic million-input stream per entry against stock Rust |
| `python3 -B oracle/repros.py` | Verify the ABI probes and the eight pending or missing native inputs in lane scratch |
| `./check.sh bench` | Print optimized paired PID timings and peak RSS with a shared checksum |

The build joins the private functions listed in order. Import the unchanged
records from the lead's types.lsrk and shared/ modules. Seven modules
under vendor/base match snapshot 007. Nothing is generated from Rust for
the K build. The harness adds examples to a separate scratch copy. Linked
tests use another copy and Cargo target, with only production bodies
spliced. The original module tests and integration tests remain Rust.
The command fixture runs with a temporary HOME and a PATH containing
only its own xcrun. It never requests a real device.

The candidate index checks each complete five-field frame. Discovery
appends strings to one byte table. A five-slot span window feeds the
shared HumanSimulator constructor. K keeps permanent token ranges for
every row until ranking ends. The choice record retains the returned
count, variant and substring bit against the capacity of the matching
output loan. Sorting bypasses choice publication.

## Call boundaries

Text windows use UTF-8. Caller-owned result buffers remain private until
the call succeeds. A length of 0xffffffff or an all-ones packed result
means no result can be published. Packed results have a tag in the high
word and a byte or element count in the low word. The interactive PID
parser uses zero for absence. The independent Simulator.start parser
takes a signed i32. A parsed interactive PID never transfers ownership
to the session pool.

Inventory parsing takes raw simctl bytes and a set of length-prefixed
UTF-8 IDs (little-endian u32 length). Native rows carry five such
fields in declaration order. K reads and writes them without serde.
For at_available_rows, tag 3 reports the exact required byte count.
Only a larger size can trigger the single retry. All ones is a terminal
failure. The original JSON endpoints stay covered by the same vectors. Sorting
and selection take a remembered ID with a separate presence bit and, for
selection, a UTF-8 query and installed set. K allocates token, decoded text
and candidate arenas. All are released at return. Results index the
original candidates. Tag 0 chooses one, 256 marks a substring choice,
1 reports the ordered ambiguous set and 2 carries a diagnostic.
Command buffers contain individual NUL-terminated arguments.

Jobs start zeroed. Cells 0 through 8 follow AtJob and 9 through 16 follow
AtRequest. A completion echoes the first four request cells, then result,
error, acquired handle and byte count. An unmatched completion cannot
advance progress. Cell 5 is cancellation, 6 counts acknowledged effects,
7 is reserved credit and 8 marks completion. There is no byte-credit
accounting for these discrete effects. The caller retains buffers and
handles between requests. See lifecycle.lsrk for the extra ten ownership,
retry and cleanup cells, and tree.lsrk for checkpoint retention.

## Storage and verification

The retained bundle allocation is a locked byte vector. K compares Unix
path components and preserves the first spelling for each reinstall.
K emits the index and length of a loan into this vector. The caller
keeps it alive through the copy. Pool files and successful installation
probes use the lead's ordered AtInputName arenas. K emits sorted unique
IDs. Rust materializes the public BTreeSet only on return. Lease JSON is emitted by K.
A stable merge sort keeps the last value of duplicate object keys.

The native API still returns serde_json::Value. The K parser publishes
a preorder tape of two u64 cells per token. The first cell contains an
exclusive subtree end and a tag. The second carries raw numeric bits or
two decoded text offsets. Rust converts this tape to the public type.
The pin test bridge serializes its existing Value under cfg(test). The
runtime passes raw inventory directly to K. Pin constants in static
storage are checked against K output on each call.

The full check compares public outcomes and ordered xcrun calls to the
stock example. A probe copy of the generated bindings records successful
native calls. A committed set of required calls for each scenario makes
a skipped call fail even when the returned bytes match. Each exercised
entry is then bypassed separately. The probe saves its first return
value and writes to mutable arguments during a stock-matching run.
One replay substitutes them without making that call. Another makes
the call and replaces its answer from the same tape. The probe counts
completed calls and returned K answers separately.
The check requires identical public results and command traces and
exactly one unmatched request for that entry. Normal Rust test binaries
use the original bindings. The separate generator counts successful
native rank calls for both sort and selection on every input.

The mutation cache includes the compiler pin, production join, individual
sources, shared types, vendor bytes, replay text, vectors and survey
runner. Each implementation retains its original sweep identity. A changed
implementation or imported module refreshes the affected sample. A
compiler, shared type or vendor change invalidates all samples. The checker verifies
the latest numeric base snapshot by file content and prints each match.

Generation uses seed 0xf14dd38a. See evidence.json for entry names,
input counts and refusal categories. A second stream with seed 5512
checks 100,000 nested lease objects with repeated keys and generated
binary64 values. Values passed to a Rust str API
must be valid UTF-8. Invalid bytes additionally exercise rejection and
lossy conversion. The launch fixture rotates signed zeros, infinities,
NaN, the smallest positive subnormal and finite extremes through both
arms. Comparisons preserve every non-NaN bit. NaN results compare by
class under R4. The fixture captures arithmetic before JSON serialization
would replace nonfinite values with null.

The two K fixture readers consume canonical serde_json Value encodings.
Rust serializes each input once and calls the original helper on the
same values. K compares preorder subtree boundaries and number variants,
treats missing indexed fields as null and checks the exact receipt keys.
A malformed submitted name or a matched awaited entry with a non-string
diagnostic triggers Rust unwrap. The fixture returns 0xfffffffe for that
panic class. Two caught Rust panics verify the distinction from ordinary
diagnostics and from short output.

## Limits and size

The stable insertion sort in at_devices_sort is a performance debt.
Reversed inventories require quadratic moves. Stock sort_by scales as
O(n log n). A future stable merge should preserve ties and the original
ordinal. No large-inventory performance parity is claimed.

The API uses u32 slice lengths. The inventory adapter handles any
reported native output width up to u32::MAX subject to allocation.
Single fields outside that width still need a streaming ABI. The lease
adapter clamps growth at u32::MAX and uses fallible reservations.

Both sources are partial. Rust issues OS calls, enumerates directories,
captures processes, owns channel lifetimes, constructs native paths and
materializes the public types. Host-specific Debug text such as ThreadId
and Duration crosses the ABI as text. The public tool APIs also require
the build product, SDK runner and diagnostic types. The ignored device
tests require external platform observations. See coverage.csv.

The Apple library run excludes one test that sends a signal to PID 1.
The brief permits signals only to processes started by this lane.
This leaves rung 3 unclaimed independently of the two stock failures.
The scripted commands run only against the local xcrun fixture.

The 20 production K sources total 2,136 lines excluding vendor. Under
oracle there are 1,353 Rust adapter lines, 1,277 other Rust lines, 1,298
Python lines, 11 JavaScript lines and 1,258 K test lines. Ten minimal
probes under repro add 49 K lines. The launcher, generated bindings,
vectors and vendor copies are excluded. Scaffolding earns no credit.
