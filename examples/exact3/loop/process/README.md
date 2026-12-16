# exact-loop process group

This experimental group supplies K decision logic and a Unix driver in a disposable
Rust overlay. See [coverage](coverage.csv) for the evidence boundary and
[NOTES](NOTES.md) for request layouts. The pin has no dependent crate. The Darwin wide ps assertion currently fails on this host.
The stock and adapter runs both exercise seven process cases, four fixture
environment cases and two queue lease cases. A stock failure remains a failed check.
Use `bash check.sh build` to verify and compile native and Wasm K alone.
Use `bash check.sh fault` to run the committed replay with no Rust tree.
For the full check, run `bash check.sh` with RUST_TREE set to the pinned
checkout and K_PIN from the compiler environment. EXACT3_BASE is the
fallback for RUST_TREE. Supply EXACT3_PIN for a tree without git metadata.
If the environment omits either cache directory the script provides
temporary storage. The full check writes evidence.json in this directory.
`bash check.sh bench` compares filtering the ordered override list.
Use alternating paired wall times, check equal counts and report peak RSS separately.
No speed claim or shipping substitution follows from this microbenchmark.

| Rust item | K entry or row | State and release |
|---|---|---|
| Output, success, timed_out, code, log, elapsed_ms, cpu_ms | lo_process_run writes the shared LoOutput row (../shared/process_output.lsrk) into state words 36 to 41 | K decides success, timeout and the kept code. The adapter converts the six words; Rust keeps the log bytes it read |
| command_output, stopped, MACHINE_LIMIT | lo_process_command_output (lo_output_stopped row), lo_process_reason | Caller lends an error and keeps its bytes, K selects timeout conversion and stop class |
| Interrupts, new, check, Drop | lo_process_subscription and lo_process_step 2 | K orders registration and teardown. Rust owns the two signal_hook tokens and reads the atomic flag |
| HOURLY_ROW, HOURLY_CHILD_GROUPS | LO_PROCESS_ROW, LO_PROCESS_GROUPS | Static keys. Host lends values per spawn |
| run_until, run_unless, observed, program | lo_process_step 2 | Run owns command, watch and child until cleanup. Host supplies clock, stop and observation callbacks |
| shell_command, shell, shell_until | lo_process_shell, lo_process_step 2 | K selects shell argv, caller supplies cwd and script |
| capture, capture_lossy, capture_unless, capture_blocking | lo_process_step 1, lo_process_capture_text, lo_process_lossy | The driver uses the same run machine for split streams. K converts and formats the result |
| reap_child_groups | lo_process_step 3 | Reaper holds verified group identities and deadline until drained or refused |
| Lease, acquire, check, Drop | lo_process_step 4, lo_process_read_holder, lo_process_holder_error | K derives the holder path, computes saturated expiry and orders publication and release. Rust performs OS calls |
| Fixed lease, interruption, deadline and UTF-8 errors | lo_process_failure_text | K selects the public text. The host lends a buffer and handles OS-specific failures |
| BlockingEnvironment, resolve, shell | lo_process_pin_file, lo_process_tool, lo_process_channel, lo_process_resolve, lo_process_environment | K constructs the argument list and environment changes. Command borrows the published bytes |
| tail | lo_process_tail | K returns the start byte of the suffix. The caller retains UTF-8 text |
| scrubbed | lo_process_scrubbed | Borrows one environment name without retaining it |
| cargo_configuration, configuration_digest | lo_process_home, lo_process_step 5, lo_process_config_error | K owns search order, canonical seen set, digest material and refusal rendering |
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
arms and direct Wasm comparisons, rejects seeded faults, compares generated inputs,
checks per-entry bypasses and runs both test binaries. See [evidence](evidence.json) for commands, counts and failures.

Rust still provides OS handles and primitives, allocation of initialized
request buffers, process-global serialization, signal registrations, panic
guards, some error rendering and the outer Command and Output conversions.
The two production rows are partial. Holder files of 4 GiB or more,
configuration regions over 1 GiB, serde_json texts outside the generated
grammar, unusual include paths and full-crate integration remain open.
Command logs of any size pass through K in windows (NOTES.md, Protocol). The adapter is for testing only.
The high-level entries retain the original Rust calling conventions.

Run `bash check.sh joined` to stage the lead's schedule, process and
units graph and link its generated Rust ABI with the two auxiliary K
libraries. This probe covers the record layout and five configuration
traversals. It renames two staged unit fragments to keep their imports
distinct from base modules. The lead driver still encounters a name
collision. See [joined results](oracle/joined.json).

Use `bash check.sh generate` to repeat the differential on a scratch copy
with the original Rust implementations. `bash check.sh bypass` tests the
witness with each generated entry skipped in turn. `bash check.sh repro`
checks storage boundaries and the deep ignored-field diagnostic. The repro fragments and generated
bindings never enter production order. See research.md for the sample scope,
benchmarks and remaining failures.

The oracle harness has 1,490 lines of Python, JavaScript and Rust,
including the table generator and mutation recheck. The adapter has
775 lines in adapter.py, commands.py and adapter/*.rs. The K tests
have 1,268 lines. There are 67 in the K fixture module, 22 in check.sh
and 68 source lines in repro/. These counts exclude generated bindings
and do not enter production coverage.

The standalone build stages the lead's unchanged ../types.lsrk.
The current check verifies the ten vendored 007 files against the
numbered snapshot and the additional TOML diagnostic module against
the base TOML port. The generated debug_table.lsrk is regenerated with
the pinned compiler for the full check. There are no floating-point
parameters on the process or lease interface.

See [the audit response](AUDIT-RESPONSE.md) for both audits and
[the Update 7 sweep](oracle/update7/README.md) for the current mutation
commands, results and input hashes.
