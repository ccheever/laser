# exact-loop process group

This experimental group supplies K decision logic and a Unix driver in a disposable
Rust overlay. See [coverage](coverage.csv) for the evidence boundary and
[NOTES](NOTES.md) for request layouts. The pin has no dependent crate. The process check exits nonzero on this host.
The stock and adapter runs both exercise seven process cases, four fixture
environment cases and two queue lease cases. A stock failure remains a failed check.
Build from this directory with `bash check.sh` in the port environment with RUST_TREE
set to the pin and K_PIN set by the tool environment. Supply EXACT3_PIN for a Rust tree without git metadata. `bash check.sh bench` compares filtering the ordered override list.
Use alternating paired wall times, check equal counts and report peak RSS separately.
No speed claim or shipping substitution follows from this microbenchmark.

| Rust item | K entry or row | State and release |
|---|---|---|
| Output, success, timed_out, code, log, elapsed_ms, cpu_ms | lo_process_run, projected to Output in the adapter | K publishes raw bytes, exit code or sentinel and accounting after wait. A shared LoOutput table is still pending |
| command_output, stopped, MACHINE_LIMIT | lo_process_reason | Caller lends an error and keeps its bytes, K selects timeout conversion and stop class |
| Interrupts, new, check, Drop | lo_process_step 2 | Job orders registration, pending checks and unregister. Host holds OS tokens |
| HOURLY_ROW, HOURLY_CHILD_GROUPS | LO_PROCESS_ROW, LO_PROCESS_GROUPS | Static keys. Host lends values per spawn |
| run_until, run_unless, observed, program | lo_process_step 2 | Run owns command, watch and child until cleanup. Host supplies clock, stop and observation callbacks |
| shell_command, shell, shell_until | lo_process_shell, lo_process_step 2 | K selects shell argv, caller supplies cwd and script |
| capture, capture_lossy, capture_unless, capture_blocking | lo_process_step 1, lo_process_capture_text, lo_process_lossy | The driver uses the same run machine for split streams. K converts and formats the result |
| reap_child_groups | lo_process_step 3 | Reaper holds verified group identities and deadline until drained or refused |
| Lease, acquire, check, Drop | lo_process_step 4 | Lease owns open file, holder and expiry through unlink, unlock and close |
| BlockingEnvironment, resolve, shell | lo_process_channel, lo_process_resolve, lo_process_step 2 | Invocation owns toolchain and PATH while commands borrow them |
| scrubbed | lo_process_scrubbed | Borrows one environment name without retaining it |
| cargo_configuration, configuration_digest | lo_process_step 5, lo_process_configuration | Invocation owns search order, canonical seen set and digest material |
| tests/support cargo_home, isolate_cargo, link_registry, prepare, command, command_in | oracle/fixture.lsrk and Rust setup | K plans fixture assignments and charges visits. Rust lends inherited values and sets up the private directories and links |

Shared rows and operation numbers follow ../PLAN.md. Native calls use fixed-width scalars and slices.
The host must never signal an arbitrary ID supplied by an untrusted caller. Only children of the job
or recorded groups in its private directory are eligible. A running job has exactly one driver.


## Evidence and boundaries

The stock run uses the pinned Cargo workspace. To expose private functions the
oracle appends tests to a scratch copy. The original bodies and tests stay
unchanged there. The adapter installs generated bindings in a second copy
with a different target directory. It preserves the three test files byte
for byte. `bash check.sh fault` only replays committed answers.
`bash check.sh harvest` refreshes them from Rust for inspection.
`bash check.sh` compares them again, builds with Lean, runs all three test
arms and direct Wasm comparisons, rejects seeded faults and runs both test
binaries. See [evidence](evidence.json) for commands, counts and failures.

Rust still provides OS handles and primitives, allocation of initialized
request buffers, process-global serialization, signal registrations, panic
guards, some error rendering and the outer Command and Output conversions.
The two production rows are partial. Exact serde error positions, arbitrary
file sizes, full tool lookup and installation diagnostics, unusual paths
and full-crate integration remain open. The adapter is for testing only.
The high-level entries retain the original Rust calling conventions.

Run `bash check.sh joined` to stage the lead's schedule, process and
units graph and link its generated Rust ABI with the two auxiliary K
libraries. This probe covers the record layout and three configuration
traversals. See [joined results](oracle/joined.json).

The test harness comprises capture.rs, bench.rs, check.py, joined_probe.rs and wasm.js.
Adapter scaffolding comprises adapter.py, commands.py and adapter/*.rs.
Generated bindings live only under CARGO_TARGET_DIR. See research.md for
line counts and measurements.

Excluding generated files, the oracle and check harness have 574 source
lines, plus 616 lines of adapter scaffolding. None count toward the port.
