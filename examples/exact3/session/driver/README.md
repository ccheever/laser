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
| TestResult, assertions, failures, hits, carrier_asks | SesDriverTotals, ses_driver_publish | Driver orders assertion and failure lists. Faults transfers hits and count under lock. The reader consumes the result once. |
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
invokes the reader and dispatches effects. The adapter uses the launch overlay and calls the checks
group's K fault and request-body implementations via the same archive.
The driver consumes existing Contract, Core, launch, source and client
APIs. Rust still owns those service objects and the generic result.
Quote inputs and HTTP bodies are chunked. The HTTP stream retains
incomplete UTF-8 prefixes and counts written and trimmed bytes in u64.
Single-point layout and request-count checks need only distinguish
zero, one, two and larger counts. Published lengths and step positions
are 64-bit. SesDriverWindow scans a paged declaration before dispatch,
retaining the last launch location and pending request flag across loans.
A compact clock uses base_float directly. A longer one carries its sign,
decimal point, exponent, first 800 significant digits and sticky tail
in SesDriverDecimal. Display buffers are bounded by the largest fixed
decimal or the worst expansion of a short HTTP line. Larger lines stream.

The compact ID table covers one 65,536-byte page. Additional names are
backed by Rust strings filled by K in scalar-aligned chunks. If the table
or target spans pages, SesDriverRank compares case, distance and byte
ordering across the two stores. SesDriverRow carries column, diagonal
and left costs across pages. The adapter supplies the pages and scratch
storage. Allocation failure remains subject to available host memory.
The check uses smaller pages for generated comparisons.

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
| python3 oracle/sweep.py | Sample up to 40 mutations per changed file with seed 5 and two jobs |
| python3 oracle/joined.py | Run the lead's joined build in scratch |

The test host, bindings, Rust overlay, scripts, vectors and unmodified
base snapshot receive no port credit. The full check extracts all 19
test names from the reference file and requires each to appear in both
unfiltered session runs. Filtered child binaries are counted separately.

Run a changed sample with e.g. `python3 oracle/sweep.py schedule.lsrk`.
The sweep runs the file's Wasm witnesses first, then the three-arm replay
for anything they accept. The manifest records individual digests for
the scripts, shared files, implementation, state and stop tests, relevant
edge vectors, generated tests and sample observations, plus the compiler
pin. The full check verifies the digests and every equivalence record.

The portable check tests both the bindings and their consumers. A small
host compiles the same driver.rs installed in the Cargo tree. Each
witness is observed twice, once with a native answer and once with one
answer or output loan changed after the native call. An unreached entry
or unchanged observation fails the check. This establishes one live
path per entry. The package comparison covers real service interactions.
