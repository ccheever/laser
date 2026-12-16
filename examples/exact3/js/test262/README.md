# Test262 over ibex3

The pinned crate is the standalone package exact-js-test262. Its manifest
links plan, js/value, sha2, Oxc and the ibex3 toolchain. No Cargo package
in the pin depends on it. Keep the shipping implementation in place.

## Interface plan

Names in the K column have prefix `t262_`. Methods grouped on a row
use that prefix and the listed method name unless mapped separately.
Modules cli, ibex3, meta, run, suite, totals and vm_api follow their Rust
stems. This table specifies the target interface. See coverage.csv for
the implemented subset and evidence. All byte ranges are u32 half-open
offsets in synchronous UTF-8 loans. Byte budgets are u64. The caller
owns the published result and drops scratch on failure.

| Rust public surface | K representation or operation | Target owner |
|---|---|---|
| Kind (Script.strict, Module), Phase (Parse, Resolution, Runtime) | kind 1/2/4, phase 1/2/3 | run plan |
| Program (text, prelude_len, kind, path, fixture), Profile (sloppy, can_block, unsupported, unsupported_prefixes, refused_calls) | program spans, plan and profile rows | execution holds loans until compile returns |
| Refused (Error phase/name/detail/at, Unsupported code/detail/at), Called (name, printed) | judge input tags, byte ranges and offsets | single run |
| Engine (Realm, Unit, name, profile, compile, instantiate, called, thrown) | engine requests and completions | session owns engine, each run consumes one unit and releases its realm |
| meta Meta (includes, flags, features, negative), Negative (phase, name), parse, Meta.flag, opens_strict | parse span stream, flag, opens_strict | parser publishes complete metadata or first error |
| run HARNESS_LOADED, LIMITS, IMAGES | marker, limits, image environment key | immutable |
| State (Passed, PassedStrict, Failed, Refused, Trapped, TimedOut, Unsupported), NAMES, index, passed | state tags 0 to 6, state_name, passed | verdict owns state and diagnostic |
| Files.harness, fixture, suite Dir | harness and resolve requests | file system executes reads |
| End (Refused, Completed, Threw, Trapped, RunRefused), Run (end, printed, test_start, called), Judge, judge | judge with end tag and borrowed payloads | one observation per run, caller supplies alternate judge |
| Made (meta, runs, sloppy_dropped), Runs, run_test, verdict, execute, refused_call, run_program | plan, verdict, refused_call, realm transitions | runner owns order, failure and attribution |
| suite ENV, MANIFEST, SAMPLE_EVERY, Manifest (commit, digest, files), manifest, root | pin, root request, sample_step | immutable pin and one root loan |
| Entry, digest, fingerprint, verify, verify_against, selected, tests_in | digest, verify, selected | traversal owns sorted list and verification result |
| sample, fixtures, flagged, resolve | sample_step, fixtures, flagged, resolve | sampler owns debt and fixture traversal |
| totals Counts, Totals (dirs, passing, reasons, selected), add, counted, areas | seven counters per key, add, counted, areas | report owns counts, paths and reason rows |
| directory, names_digest, reason, ledger, compare, table, ranked | directory, names_digest, reason, ledger, compare, table, ranked | report publishes sorted bytes and differences |
| cli TIMEOUT, STACK, ledger_path, main_for, one, execute_one | limits, ledger_path, command, execute | driver owns argument and test cursors |
| reply, read_reply, run_workers | reply, read_reply, worker | one outstanding path per child, parent reaps and publishes in selection order |
| test262-ibex3 and test262-ibex3-es2024 main | engine selector | process owns argument loans |
| ibex3 Ibex3, Ibex3Es2024, Unit (module, lockdown), Compiler, compile_with, Realm | profile, compile, realm | compiler owns graph, realm owns evaluation root, print log and last refusal |
| vm_api Shape, Value, HostBuffer, HostValue, HostArg, Completion, Host.post and call_sync | typed boundary values and host requests | host retains foreign values during call |
| Limits (heap_bytes, call_fuel, task_fuel, snapshot_holder_bytes), SessionInput.ClockMs, SessionInputs (clock_ms, random_seed, locale, time_zone, time_zone_rules), defaults | limits, session defaults | session |
| Generation, RequestId, CallId, BufferHandle, BuiltinUnit | u64 IDs, u32 slot and unit bits | realm |
| LimitKind, Refusal (code, message, new), ThrownHandle (new, serial, equality), Thrown (text, handle, From, Deref, equality), Failure (From), CallOutcome, TurnOutcome (settled, posted, failed), EncodedSnapshot (bytes, digest) | failure tags, thrown identity, outcome and image loans | realm owns handles until release, caller owns image |
| JsRealm (also reexported with Limits and Failure), VerifiedBytecode, Snapshot, new, verify_bytecode, load, start_call, deliver, step_task, read_thrown, thrown_error_class, release_thrown, share_buffer, detach | realm request tags | one live realm per run |
| JsRealm.snapshot, fork, encode_snapshot, restore_in_session, from_checkpoint, from_launch_snapshot, charged_bytes, fuel_spent, generation, is_retired | checkpoint and meter requests | realm holds charge until drop |

## Checks and baseline rule

Set RUST_TREE to the Exact3 checkout and use the port environment.
Run `./check.sh` for evidence and `./check.sh bench` for paired raw
samples. The primary microbenchmark is suite path selection over the
same fixture paths, with identical count checks. Alternate optimized
Rust and K order after warmup, repeat Rust for noise, record process peak
RSS and compare paired medians. This is a baseline only.

## What runs now

The interface table is the design. The implemented surface and the scope
of each differential claim are in [coverage.csv](coverage.csv). This is
a mixed implementation. Shipping Rust remains the reference. Rung 2 on
a partial row applies to its named vectors. The 41 integration tests
exercise a native library, with K private tests for transitions that do
not have a corresponding public Rust function. No dependent exists at
the pin, so no row claims rung 3.

| Module | K owns | Remaining Rust or host |
|---|---|---|
| meta | parse, opens_strict, lookup, workspace, retain and meta_error, including data layout, list order, retry sizes, flag lookup and text publication | supply the requested storage and translate the result into public Meta, Negative and Phase fields |
| suite | selected, resolve, flagged, fits, sample_step, digest, entry, verify, git, neighbor, specifier and fixture_name | root and manifest handling, directory traversal and ordering, file operations, Git read sequence, fixture worklist |
| run and lib | kind, plan, harness, program, attribution, judge, verdict, scan, prefix and realm transitions | trait objects, profile iteration, Oxc scope walk, caller-provided judge, panic handling, checkpoint operations, outstanding loans |
| totals | directory, reason, add, area, merge, counted, names_digest, fields, tokens, compare, header, row and rank | public maps and lists, selected and reason frequencies, iteration, sorting reasons, joins and final output |
| cli and main | both entry selectors, command, option, jobs, threads, claim, feature, reply, read_reply and worker actions | argument loans, thread and process handles, lock, timed reads and waits, storing results and features, printing and ledger I/O |
| ibex3 | profile bytes, compile_base, format, on_graph, origin, rejection, limit, pending, thrown, one_line and unit sequence | Oxc and ibex3, host script, resolver state, graph and bytecode storage, promise and exception inspection, static profile views |
| vm_api | limits, session buffer initialization, shape, log_value and thrown_equal | foreign values and traits, identity and retirement, snapshots, zero clock and empty time zone rules |

Metadata is the self-contained port. A successful parse publishes a
phase/type triple followed by key/start/end triples. The runner lends
the source until retain packs the text and rebases offsets. Sizing can
use an empty destination. A short loan leaves the offsets unchanged.
Discard parse work on -6 and retry at the next workspace size. Invalid
UTF-8 returns -7. Errors -1 to -5 map to the Rust diagnostics. The
adapter marshals the current flag list on each lookup so edits by a Rust
caller take effect. All lengths and offsets must fit the u32 loan ABI.
The host is responsible for allocating requested loans. Allocation
failure and multi-gigabyte inputs have no end-to-end evidence.

The sample comparison uses separate scratch libraries and a real worker
process per job. Both original binaries and both adapted binaries run.
The ibex3 sample checks its existing ledger with one worker. ES2024 uses
two workers and writes a scratch ledger because the sample ships none.
All records, ledger bytes and console text except elapsed seconds must
match. The scratch overlay replaces selected bodies, with unsafe allowed
only in compiler-generated bindings. The negative probes are compiled
separately. They never run in the positive comparison.

## Reproduction and scaffolding

Use the environment selected by the port instructions, including the
toolchain, both pin variables, K and Lean executables and cache paths.
Set RUST_TREE to the Exact3 root. Use a dedicated CARGO_TARGET_DIR.
The check cleans only the exact-js-test262 release targets there between
overlays because Cargo embeds the package path. Run one full check at
a time in that target directory. All Cargo builds are offline and locked.

- `./check.sh` verifies vendored inputs, checks the Unicode table,
  rebuilds the vectors from the original package, runs all comparisons
  and writes [evidence.json](evidence.json) on success.
- `./check.sh replay` needs no Rust sources. It joins committed sources
  and cases in scratch and runs all three K builds. Leave T262_FOCUS
  unset for the full set. The focus filter is for mutation runs.
- `./check.sh generate` deliberately replaces the committed vectors.
  Inspect changes before accepting a new reference.
- `./check.sh bench` runs the optimized paired selector workload.
  [Raw baseline](oracle/baseline.txt) includes shared peak RSS.

The differential and build harness has 721 Rust lines, 394 Python lines,
18 JavaScript lines and 6 shell lines. The adapter has 689 Rust lines
and 159 Python lines. These counts exclude generated bindings, fixtures,
vectors and copied reference bodies. None count as K. The nine vendor
files are unchanged. The build joins the imported base fields directly
and expands indentation in scratch. The runner uses only the scalar
plan tags and the unit and string shape tags from the two Exact3 ports.
