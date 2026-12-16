# Exact3 TypeScript session carrier

Experimental port of engine/js-carrier. The deadline file is complete at
rung 2. The account and library files are partial at rung 2. The native
reference and adapter each passed 14 of 54 tests. See [coverage](coverage.csv),
[evidence](evidence.json) and the [study](research.md). Keep shipping Rust.

## Interface and ownership

The table gives the intended interface. The boundary below lists the work
still performed in the driver.

| Rust surface | K counterpart and owner |
| --- | --- |
| Options, Clone, Default, mode, config, bundle_timeout, counts | jc_default and jc_admit choose development, engine settings, duration and ordered rejection. Clones share the work ledger. |
| Counts, Clone, Default, Counts::read | jc_count updates the locked ledger. Readers borrow a snapshot. Release builds omit instrumentation. |
| Work, Clone, Copy, Debug, Default, PartialEq, Eq, threads, joined, bundles, runtimes, dropped, asked, invoked, answered | Eight u64 counters in declaration order. K owns accounting, the ABI projects a Rust value. |
| start_app, start_collection_app, start_module_app, app_carriers | jc_launch selects the session entry and collection linkage. The session owns the opened application. |
| Carrier, Carrier::start, Carrier::ask, Drop | jc_worker and jc_post own ordered dispatch, lazy execution or sticky failure, closing, loss and join decisions. The host holds channel endpoints, callback closures and thread handles. |
| Scope, Scope::of, Clone, Copy, Debug, PartialEq, Eq, door, generation, login | jc_scope projects the two halves of the door id and both generation words. jc_same compares all four. |
| AccountJsCarrier, AccountJsCarrier::new, scope, settled | jc_account owns the optional live scope, next key and outstanding calls. Only the door side holds opaque capability handles. |
| AccountJsCarrier::pump, follow, ask | jc_pump controls rereads, delivery, dispatch and retirement. jc_owed owns key lookup and removal. jc_lose detaches outstanding calls for ordered failure. |
| AccountJsCarrier::join_retired, Drop | jc_reap selects finished handles or drains all after retirement. |
| Internal Deadline and output | jc_clock and jc_output own remaining time, sleep cap, operation sequence, failure precedence and cleanup. Host supplies monotonic samples, files, child and OS completions. |
| Internal Compiled, Shared, BuildFailure, Execution | jc_build, jc_keep, jc_run and jc_message control source selection, build and open order, publication under lock, wire calls, diagnostics and replies. Dependency handles stay opaque. |

Jobs are private to the caller. A driver executes one requested effect and
resumes the same job. Finished calls consume their capability once. A runtime
never receives a capability. Cache publication happens only after successful
open within the deadline. Times travel as seconds and subsecond nanoseconds.
Text arguments originate as UTF-8 Rust strings. Counts and offsets inside a
loan fit u32. A trap discards unpublished results.

## Boundary

K stores the four scope words, live flag, high-water key and outstanding
count in a seven-word loan. Its dense keys index the host's parallel
capability slots. Removal slides the suffix. The host still grows both
loans, drains the detached slots in order, partitions retired handles,
coordinates delivery and closes channels. K chooses when to retire, whether
to join or wake, and which calls to drop. The driver owns the thread,
mutex, cancellation atomic, callback captures and unwind boundary.

K decides the build steps, source admission and publication result.
The host still owns the cache mutex and typed plan, bytecode, execution
and errors. It constructs requests for the Rust dependencies, wires
session callbacks, supplies development diagnostics, transports the
wire payloads, projects decoded replies and maps dependency errors.
The module-only entry has a separate Rust link path to keep writer
symbols out. It checks K's selection before starting. Rust still
implements the public trait projections and the release configuration
has no work ledger. Only debug integration was exercised.

For commands the driver retains the monotonic clock anchor, two file
handles, child and output buffers. K issues each file, spawn, poll,
sleep, kill, wait, seek and read request. Remaining time is projected
to zero for timeout or the exact next sleep up to five milliseconds.
Consuming the handles releases OS resources on each terminal path.

## Reproduction

Set RUST_TREE to the pinned Exact3 checkout and provide LASER,
LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN, CARGO_TARGET_DIR
and LASER_CACHE_DIR through the port environment. Use absolute paths
for tools and scratch storage. The driver needs Python 3.9+, Node,
Clang, ar, wasm-ld and the populated Cargo cache. The native application
tests need EXACT_TS_TOOLS_DIR pointing to the Exact3 esbuild 0.28.2
and native tsc 7.0.2 distribution or its standard cache location.

* `./check.sh k` builds the committed K and runs the three Laser arms
  and Wasm. It needs no Exact3 source.
* `./check.sh differential` also regenerates the original Rust vectors
  in scratch, compares them byte for byte and checks seeded faults.
* `./check.sh` additionally runs every native suite, records evidence
  and exits nonzero on integration failure. Full logs are under
  `$CARGO_TARGET_DIR/js-carrier-check`. A private probe uses direct
  Ibex compilation to exercise successful runtime behavior independently
  of the missing bundler. The unmodified suites always run separately.
* `./check.sh bench` prints seven paired samples and process peak RSS.

For each of the five implementation files, run the sampling command
with the corresponding stem in both positions. The separate explicit
faults in the full check exercise each group of decisions.

```sh
kmutate account.lsrk --root . --run 'python3 -B oracle/probe.py account'
```

## Size

Physical source counts exclude the generated ABI and test data.
The port has 346 local K lines. The 1,038 Rust adapter lines include
all four host drivers. The other oracle files contain 769 Rust lines,
449 Python lines, 25 JavaScript lines and 231 K lines, plus 589 lines
of recorded K vectors and 6 lines of shell. Vendor code and the entire
oracle are excluded from port credit.
