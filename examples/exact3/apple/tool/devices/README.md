# Apple tool devices

The table fixes the interface before implementation. Names without an
`at_` prefix in the K column take that prefix. Coverage records what runs.
The public fields and variant order follow ../types.lsrk. Rust test files
remain the reference. The host performs requested OS operations and owns
the physical child, channel and file handles until release.

| Rust public item | K target | State and release |
| --- | --- | --- |
| HumanSimulator {udid,name,runtime,state,device_type} | AtHumanSimulator | Inventory job retains text spans for the lifetime of the result |
| is_booted, is_iphone, os_label | is_booted, is_iphone, os_label | Borrow one row, caller takes label |
| Selection {Chosen,Ambiguous,NotFound} | AtSelection | Selection job returns one index and match flag, ordered indices or diagnostic |
| parse_ios_version | parse_ios_version | Borrow text, publish triple on success |
| sort_candidates, select_simulator | sort_candidates, select_simulator | Job owns stable index order, borrows installation and memory sets |
| parse_available_simulators | parse_available_simulators | Inventory job filters before publication, releases parser scratch |
| read_remembered, write_remembered | read_remembered, write_remembered | App owns memory after rename |
| parse_launch_pid, log_predicate | parse_launch_pid, log_predicate | Borrow output, publish positive PID or absent, caller owns predicate bytes |
| read_pool_udids, list_available, installed_on | read_pool_udids, list_available, installed_on | Discovery job owns deduplicated IDs and probes, pool retains devices |
| boot_and_raise, launch_interactive, spawn_log_stream | boot_and_raise, launch_interactive, spawn_log_stream | Human retains device and takes returned log child |
| Seen {App,Refusal,SystemAlert}, Events, next, Drop | AtSeen, AtEvents, events_next, events_close | Stream owns deadline, child and receive queue until kill and wait |
| simctl | simctl | Command owns captures and child through timeout and reap |
| INVENTORY_ARGS, pin, SimulatorPin {runtime,device_type}, validate | inventory_args, pin, AtSimulatorPin, simulator_pin_validate | Static pin, borrowed inventory, caller takes result |
| dispose | dispose | Device owner releases after delete |
| Simulator {id}, create, named, fresh_named, named_for_automation | AtSimulator, simulator_create, simulator_named, simulator_fresh_named, simulator_named_for_automation | Simulator owns only created device |
| delete, Drop, restart | simulator_delete, simulator_restart | Drain PIDs first, retain installed paths across recovery |
| install, start, adopt, stop | simulator_install, simulator_start, simulator_adopt, simulator_stop | Simulator owns unique paths and PID list, remove after successful termination |
| documents, launch, tree, tree_in, free_first | simulator_documents, simulator_launch, simulator_tree, simulator_tree_in, simulator_free_first | Launch owns stale removal and document deadline, evidence survives |
| content_size, events, open_url, screenshot | simulator_content_size, simulator_events, simulator_open_url, simulator_screenshot | Caller takes stream and evidence path |
| leases, leases_command, record_lease, claim_lease | leases, leases_command, record_lease, claim_lease | Lease owner takes exclusive file on publication, unlink on failed record |

## Running the group

Source the lane environment and set RUST_TREE to the pinned Rust checkout
if it is not the lane's rust directory. Run `./check.sh` from this directory.
The checker builds a Lean-checked archive, compares freshly harvested Rust
answers to committed vectors, runs the optimized, sanitizer and Pilot arms
and replays the same tests on Wasm. It seeds single faults, verifies the
recorded kmutate sweep or regenerates it on changed inputs, then runs
the native integration and stock controls. It writes evidence.json and
integration.json and exits unsuccessfully if the linked suites fail.
The scratch tree is CARGO_TARGET_DIR/devices. Set AT_SDKROOT to override
the macOS 26 SDK selection on a host with newer TAPI stubs.

| Command | Work |
| --- | --- |
| `./check.sh build` | Build the archive and bindings without Rust source |
| `./check.sh replay` | Use committed inputs without invoking Cargo |
| `./check.sh harvest` | Refresh vectors deliberately, then run three-arm parity |
| `./check.sh differential` | Run through explicit mutations, record rungs 1 and 2 only |
| `./check.sh survey` | Force kmutate sampling on every production file, seed 1, four changes per file |
| `./check.sh integration` | Link the two module filters, iOS pool and simulator binary |
| `./check.sh full` | Add both complete library suites to the focused integration run |
| `./check.sh bench` | Print optimized paired PID timings and peak RSS with a shared checksum |

The build joins the private functions listed in order. Import the unchanged
AtHumanSimulator declaration from the lead's types.lsrk. Seven modules
under vendor/base match snapshot 006. Nothing is generated from Rust for
the K build. The harness adds examples to a separate scratch copy. Linked
tests use another copy and Cargo target, with only production bodies
spliced. The original module tests and integration tests remain Rust.
The command fixture runs with a temporary HOME and a PATH containing
only its own xcrun. It never requests a real device.

## Call boundaries

Text windows use UTF-8. Caller-owned result buffers remain private until
the call succeeds. A length of 0xffffffff or an all-ones packed result
means no result can be published. Packed results have a tag in the high
word and a byte or element count in the low word. The interactive PID
parser uses zero for absence. The independent Simulator.start parser
takes a signed i32. A parsed interactive PID never transfers ownership
to the session pool.

Inventory parsing takes raw simctl bytes and a set of length-prefixed
UTF-8 IDs (little-endian u32 length). The returned JSON array contains
HumanSimulator fields in declaration order. Sorting and selection borrow
that array, a remembered ID with a separate presence bit, and, for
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

## Limits and size

Both source rows are partial. Rust still enumerates directories and merges
independent pool files, holds typed collections between calls and converts
paths, JSON values and errors for the original API. It looks up the
borrowed device, opens and captures OS processes, drives the log pipe,
and implements the actual filesystem, sleep, signal and wait operations.
The simulator and interactive methods still use the surrounding tool's
build products, command runner, root, SDK and diagnostic interfaces.
The host fixture exercises requested effects without proving any UIKit
behavior. See coverage.csv for each live test still outstanding.

The fourteen production K files total 1,412 lines excluding vendor.
Scaffolding under oracle includes 1,093 Rust adapter lines, 424 other
Rust lines, 709 Python lines, 11 JavaScript lines and 572 K fixture and
state-test lines. The shell launcher, generated bindings, vectors and
vendored dependencies are excluded. No scaffold earns source coverage.
