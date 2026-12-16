# Hostless test driver

This group covers session/src/test_driver.rs and its Rust tests. The table
defines the target interface. See coverage.csv for the implemented subset.

| Rust surface | K call or descriptor | State owner |
|---|---|---|
| CompileMode, Development, Authored, Verification | ses_driver_mode, tags 0, 1, 2 | Driver selects records and caller mode. Core owns compiled applications. |
| CompileMode::compiled, compiled_with_refusal, engine, start, entry | ses_driver_mode, ses_driver_entry | Driver selects the file and compile/start operation. Contract and Core perform it. The caller owns the refusal callback. |
| standalone | ses_driver_standalone | Driver checks the engine source list before launch. |
| start_replay | ses_driver_start | Driver selects options. Launch owns Started, the socket and the thread. |
| parse | ses_test_parse, ses_driver_source | Contract owns TestDecl and syntax errors. Driver validates fail-call names in source order, requesting an engine only when needed. |
| TestResult, assertions, failures, hits, carrier_asks | SesTestResult, ses_driver_publish | Driver orders assertion and failure lists. Faults transfers hits and count under lock. The reader consumes the result once. |
| run, run_case | ses_test_run, ses_driver_resume, ses_driver_begin, ses_driver_next | One invocation owns a fresh directory and fault table. It invokes the reader before close, joins on close success and releases the directory on either outcome. |
| run_step | ses_driver_event, ses_driver_replied, ses_run_step | K stores the node, operation, flags and clock. Client supplies text and receives events. |
| settle | ses_settle | Driver chooses the first outstanding ticket and wait budget. Client owns replies. |
| Dir, fresh, path, Drop | ses_driver_dir | K bounds attempts and names the directory. Rust supplies the attempt counter, random hash, filesystem calls and Drop. |
| reexports Failure and Hit | checks, SesHit | Checks owns rule payloads and hit history until publication. |
| reexport start_observed_module_collection | origin group | Origin owns the observed collection. |

Build with the port environment and RUST_TREE set to the pinned workspace.
Run ./check.sh for the comparison and ./check.sh bench for paired samples.
The first workload measures the original numeric layout predicate over
point and box operands, including boundary tolerances. Alternate optimized
Rust and K in one process, compare output checksums and retain elapsed
nanoseconds and workspace sizes. No shipping performance claim.

## Ownership and limits

K advances SesDriverCursor one command at a time. The portable
schedule collector uses the same operation. A launch location is
one-based so zero can select the default path. K decides whether an
input clears a request window and whether it must settle. A wait returns
a one-based index in the current calls reply and a millisecond budget.
The next observation always uses a new reply. The run protocol rejects
foreign, stale and duplicate completions before changing the directory
or reader state. No asynchronous callback escapes the invocation.

SesDriverNames owns the cached ID lengths and committed data span.
Rust lends the byte and offset buffers. K loads the cache on first use,
validates each word and selects the suggestion. The edit-distance arena
stores one row. It compares Unicode scalars after ASCII folding, then breaks ties in UTF-8 byte order. The
hit reader builds a SesHit arena per page under the lock and uses
ses_hit_next to visit each newly delivered reply. A failed write leaves
the observed count unchanged. SesDriverPart rows order the literal
pieces and argument references in a diagnostic. The output string
belongs to its Rust caller. A negative writer result of -1 asks for more
space. Discard its prefix and retry the writer with the same inputs.
No client operation repeats. Text from Rust String is already valid
UTF-8. HTTP bodies are arbitrary bytes and get lossy decoding.

This is partial coverage. Rust still projects Step, Client, Event,
Answer and TestResult, owns the strings and Vec storage across calls,
walks parsed attributes, holds the fault lock, supplies temporary paths,
invokes the reader and dispatches effects. The adapter calls the checks
group's K fault and request-body implementations via the same archive.
The driver consumes existing Contract, Core, launch, source and client
APIs. Rust still owns those service objects and the generic result.
Quote inputs and HTTP bodies are chunked. The HTTP stream retains
incomplete UTF-8 prefixes and counts written and trimmed bytes in u64.
Output growth saturates at u32::MAX. Single step and name tables,
settle packs and unchunked text comparisons still require a u32 loan.
The edit-distance arena excludes individual IDs of 1,073,741,823
bytes or more. Allocation failures and larger inputs remain open.
This comparison does not implement a shipping replacement.

## Reproduction

Use the pinned port environment, a writable CARGO_TARGET_DIR and
LASER_CACHE_DIR and the reference workspace in RUST_TREE. The default
check stages separate trees below the Cargo target. It compares both
Cargo examples with oracle/sessions.jsonl and runs exact-session and
exact-session-verify without filters. The gate compares names and counts,
including ignored tests and separate child summaries. A failed build,
missing driver case, changed failure list or changed vector fails the
comparison. Raw exit codes and diagnostics remain in evidence.json.
Check rung3_passed separately from check_passed. Allow a short temporary directory under the target's
parent for Unix sockets.

| Command | Work |
|---|---|
| ./check.sh k-only | Lean and release builds on both targets, three-arm replay and Node Wasm using frozen inputs |
| ./check.sh sample | Compare 5,000 generated inputs per comparison during iteration |
| ./check.sh portable | Regenerate primitive observations in scratch, compare random inputs, run the portable checks, fault seeds and binding probes |
| ./check.sh bench | Alternate Rust and K layout measurements with a second Rust control |
| python3 oracle/sweep.py | Sample four additional operator mutations per K file with seed 5 |
| python3 oracle/joined.py | Run the lead's joined build in scratch |

The seven K implementation files total 701 lines. The 859-line Rust
projection and 141-line binding probe are scaffolding. The Rust oracle
and timing sources in oracle/ total 543 lines. The remaining harness has
761 Python lines, 15 JavaScript lines, 11 shell lines and 328 lines
of handwritten K replay. These, generated bindings, vendored base
007 and vectors receive no port credit.

The full check extracts the names of the 19 original Rust tests and
requires them all to appear in each unfiltered session run. Filtered
child binaries are counted separately. The operator sweep is an
additional sample recorded in oracle/mutations.tsv. Run it separately
for the changed files, for example
`python3 oracle/sweep.py schedule.lsrk`. Each cached sample carries
a hash of the pin, implementation, rendered tests, vectors, providers
and observations. The default check runs 138 targeted faults. It
challenges 35 binding entries separately for a skip and for a correct
Rust result substituted after the native call. The probes cover the
binding boundary. They cannot establish reachability of every branch
in a complete application.
