# exact-loop process group

The interface below is the target. See coverage.csv and NOTES.md for implemented scope.
Build from this directory with `bash check.sh` in the port environment with RUST_TREE
set to the pin. `bash check.sh bench` compares filtering the ordered override list.
Use alternating paired wall times, check equal counts and report peak RSS separately.
No speed claim or shipping substitution follows from this microbenchmark.

| Rust item | K entry or row | State and release |
|---|---|---|
| Output, success, timed_out, code, log, elapsed_ms, cpu_ms | LoOutput | Job publishes the log span, optional code index and accounting to the caller after wait |
| command_output, stopped, MACHINE_LIMIT | lo_process_reason | Caller lends an error and keeps its bytes, K selects timeout conversion and stop class |
| Interrupts, new, check, Drop | lo_process_step 2 | Job orders registration, pending checks and unregister. Host holds OS tokens |
| HOURLY_ROW, HOURLY_CHILD_GROUPS | LO_PROCESS_ROW, LO_PROCESS_GROUPS | Static keys. Host lends values per spawn |
| run_until, run_unless, observed, program | lo_process_step 2 | Run owns command, watch and child until cleanup. Host supplies clock, stop and observation callbacks |
| shell_command, shell, shell_until | lo_process_shell, lo_process_step 2 | K selects shell argv, caller supplies cwd and script |
| capture, capture_lossy, capture_unless, capture_blocking | lo_process_step 1 | Capture owns split streams, conversion and diagnostics until transfer |
| reap_child_groups | lo_process_step 3 | Reaper holds verified group identities and deadline until drained or refused |
| Lease, acquire, check, Drop | LoLease, lo_process_step 4 | Lease owns open file, holder and expiry through unlink, unlock and close |
| BlockingEnvironment, resolve, shell | LoBlockingEnvironment, lo_process_step 5 and 2 | Invocation owns toolchain and PATH while commands borrow them |
| scrubbed | lo_process_scrubbed | Borrows one environment name without retaining it |
| cargo_configuration, configuration_digest | lo_process_configuration | Invocation owns search order, canonical seen set and digest material |
| tests/support cargo_home, isolate_cargo, link_registry, prepare, command, command_in | Rust test fixtures | Tests keep their isolated roots and declared overrides, never linked into production K |

Shared rows and operation numbers follow ../PLAN.md. Native calls use fixed-width scalars and slices.
The host must never signal an arbitrary ID supplied by an untrusted caller. Only children of the job
or recorded groups in its private directory are eligible. A running job has exactly one driver.
