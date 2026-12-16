# Hostless test driver

This group covers session/src/test_driver.rs and its Rust tests. The table
defines the target interface. See coverage.csv for the implemented subset.

| Rust surface | K call or descriptor | State owner |
|---|---|---|
| CompileMode, Development, Authored, Verification | ses_driver_mode, tags 0, 1, 2 | Driver selects records and caller mode. Core owns compiled applications. |
| CompileMode::compiled, compiled_with_refusal, engine, start, entry | ses_driver_mode, ses_driver_entry | Driver selects the file and compile/start operation. Contract and Core perform it. The caller owns the refusal callback. |
| standalone | ses_driver_standalone | Driver checks the engine source list before launch. |
| start_replay | ses_driver_start | Driver selects options. Launch owns Started, the socket and the thread. |
| parse | ses_test_parse | Contract owns TestDecl and syntax errors. Driver validates fail-call names in source order, requesting an engine only when needed. |
| TestResult, assertions, failures, hits, carrier_asks | SesTestResult, ses_driver_publish | Driver orders assertion and failure lists. Faults transfers hits and count under lock. The reader consumes the result once. |
| run, run_case | ses_test_run | One invocation owns a fresh directory and fault table. It invokes the reader before close, joins on close success and releases the directory on either outcome. |
| run_step | ses_run_step | Driver owns the pending action, node and continuation. Client performs Op calls. |
| settle | ses_settle | Driver chooses the first outstanding ticket and wait budget. Client owns replies. |
| Dir, fresh, path, Drop | ses_driver_dir | Driver owns retry count and lifetime. The host creates, lends and removes the path. |
| reexports Failure and Hit | checks, SesHit | Checks owns rule payloads and hit history until publication. |
| reexport start_observed_module_collection | origin group | Origin owns the observed collection. |

Build with the port environment and RUST_TREE set to the pinned workspace.
Run ./check.sh for the comparison and ./check.sh bench for paired samples.
The first workload measures the original numeric layout predicate over
point and box operands, including boundary tolerances. Alternate optimized
Rust and K in one process, compare output checksums and retain elapsed
nanoseconds and workspace sizes. No shipping performance claim.
