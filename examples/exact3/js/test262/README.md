# Test262 over ibex3

The pinned crate is the standalone package exact-js-test262. Its manifest
links plan, js/value, sha2, Oxc and the ibex3 toolchain. No Cargo package
in the pin depends on it. Keep the shipping implementation in place.

## Interface plan

Names in the K column have prefix `t262_`. Methods grouped on a row
use that prefix and the listed method name unless mapped separately.
Modules cli, ibex3, meta, run, suite, totals and vm_api follow their Rust
stems. This table specifies the target interface. See coverage.csv for
the implemented subset and evidence. Ranges within a loan use half-open
u32 offsets. Paged cursors and byte budgets are u64. The caller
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
| reply, read_reply, run_workers | reply, read_reply, claim, worker, accept, finished | K fills the selected job slot, host reaps and lends storage |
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
| meta | parse, strict directives, flag lookup, storage sizes, publication and paged scanning | lend text and storage, project Meta, Negative and Phase |
| suite | manifest fields, path order, selection, fixture discovery and LIFO stack, resolution, digest, Git parsing, verify and sample debt | std::fs, OsString, Git lookup sequence and retaining the read bodies |
| run and lib | profile exclusions and global lookup, schedule, prelude, attribution, program, judgment, continuation, image comparison and diagnostics | Oxc walk, trait calls, panic handling, actual snapshots and the caller's judge |
| totals | arithmetic profiles, names digest, ledger normalization, last-wins indexing, comparison, ranking and rendered rows | mutable public BTreeMaps and lists, iteration and output joins |
| cli and main | engine and command, error exit bytes, options, job claims, feature grouping and ranking, worker protocol and completion rows | argv, locks, threads, children, clock, response lifetimes, I/O and report assembly |
| ibex3 | profile bytes, host script, graph membership and failure spans, rejection policy, emitted text and unit sequence | Oxc and ibex3 calls, bytecode, roots, promises, exceptions and static references into projected literals |
| vm_api | limits, session buffers, result shape, export matching, refusal bytes, handle equality | foreign values, trait implementations, Arc lifetime, snapshot storage and time zone representation |

The shared module declares T262Span, T262Row and T262Index once.
The build checks the index import graph independently, then joins the
modules for private helpers and ABI emission. K uses sorted rows for
the graph and permutations for ordering variable-sized byte payloads.
The ABI generates the corresponding Rust record declarations.

For short metadata, the first triple records phase and type. Subsequent
triples hold list tags and byte ranges. A short workspace returns -6.
Retain publishes the packed bytes only when the loan is large enough.
Invalid UTF-8 returns -7. Errors -1 through -5 map to Rust diagnostics.
For long sources a T262Reader keeps absolute u64 offsets, requesting
at most 1 MiB and 16 lookahead bytes at a time. Long diagnostics and
flag names use multiple loans. Forced page cuts and fields over 1 MiB
exercise this code. No allocation of 4 GiB was required. Other partial
modules still have single-loan limits for large paths and messages.

Each job has a T262Answer row and a separate byte loan. The K code in
workers.lsrk checks the event, decides whether to retire the child,
writes the payload and publishes the row. A disconnect needs a second
event after wait. A short write requests more space without completing
the job. The adapter provides the lock and backing vectors, executes
the requested child operations and converts completed rows to State.
The worker_probe example runs both drivers on a process that returns
malformed and mismatched replies, exits early or withholds a reply.
It also checks empty input and compares output order across job counts.

The sample comparison uses separate scratch libraries and a real worker
process per job. Both original binaries and both adapted binaries run.
The ibex3 sample checks its existing ledger with one worker. ES2024 uses
two workers and writes a scratch ledger because the sample ships none.
All records, ledger bytes and console text except elapsed seconds must
match. The scratch overlay replaces selected bodies, with unsafe allowed
only in compiler-generated bindings. The negative probes are compiled
separately. They never run in the positive comparison. Invalid commands
also compare stderr and exit status on both engines.

The build script checks SHA-256 of every installed source file against
oracle/adapter-sources.json. Review the actual projection before
updating this list. oracle/boundary.py enumerates the changed methods,
substitutes original bodies or stubs out new helpers one at a time
and requires Cargo to reject each substitution at this source check.
This guard detects even a discarded K call followed by a Rust body.
The substitutions are rejected before type checking. Runtime controls
separately bypass selected calls or discard the result of each binding
observed in the 41 integration cases. The check requires a failing
unmodified test for every such binding. The separate worker example
must fail if either accept or finished is skipped. The build guard
and the runtime probes have different scopes. Neither proves that a Rust host driver
has become a pure projection.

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
- `./check.sh vectors` refreshes the Rust-derived vectors in
  oracle/vectors.txt and verifies that the engine vectors are unchanged.
  See [the audit response](AUDIT-RESPONSE.md) for mutation replay.
- `./check.sh generate` deliberately replaces the committed vectors.
  Inspect changes before accepting a new reference.
- `./check.sh bench` runs the optimized paired selector workload.
  [Raw baseline](oracle/baseline.txt) includes shared peak RSS.

The differential and build harness has 1,186 Rust lines, 797 Python lines,
18 JavaScript lines and 6 shell lines. The adapter has 1,188 Rust lines
and 260 Python lines. These counts exclude generated bindings, fixtures,
vectors and copied reference bodies. None count as K. The nine vendor
files are unchanged. The build joins the imported base fields directly
and expands indentation in scratch. The runner uses only the scalar
plan tags and the unit and string shape tags from the two Exact3 ports.
