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
