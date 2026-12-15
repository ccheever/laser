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

Run `./check.sh` with the sourced lane environment and RUST_TREE set to
the pinned checkout. `./check.sh bench` measures positive launch PID
extraction over the same corpus with paired optimized wall times and
process peak memory. Samples are descriptive only.

## Call boundaries

The shared declarations remain in the lead's types.lsrk. Device functions
use the scalar and slice ABI. Text windows are UTF-8, lengths and indices
are u32. Zero from at_parse_launch_pid means absent. The independent
Simulator.start parser takes an i32 and accepts either sign. No PID from
the interactive parser transfers ownership to the session pool.

The two modules contain nine unit tests. The eleven integration files
include ignored native product qualification and pure checks in test
helpers. Count their inputs separately from the module tests. Use
exact-session-ios as the dependent for the simulator pool.

The initial scaffold has 239 lines of Rust, Python and JavaScript under
oracle, with zero adapter lines. These lines earn no coverage.
