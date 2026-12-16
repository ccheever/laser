# JavaScript carrier for Ibex

Experimental port of exact-js-ibex. The reply string encoder is in K.
The other twelve source files still need Rust. [Coverage](coverage.csv)
identifies the portions tested through K. The [audit response](AUDIT-RESPONSE.md) covers F1–F4. The [earlier findings](AUDIT-PREVIOUS.md) remain archived. The table below is the original
interface plan. The working entry points follow the table.
Run `./check.sh` with the environment described below. The [dependency probes](repro/README.md) identify the missing operations and verify the corrected origin normalization case.

## Apple worker interface

Vendor [shared/local_calls.lsrk](shared/local_calls.lsrk) as one file.
[EXPORTS.md](EXPORTS.md) fixes the layouts and loan protocol for
IbexAppCarrier, LocalRequest, LocalCall and IbxLocalResume. The operation
ibx_shared_resume takes the worker, ticket, captured call, inner ID and
typed result, then consumes that ID before reentry. The worker owns
the authoritative state. Never retain a copy to replay a completion.
This is additional coverage for the partial carrier/local.rs row.

Two checks exercise complementary boundaries. [The K consumer](oracle/apple_client.lsrk)
imports Apple's unchanged types, jobs and completions. It takes one of
two jobs with the same inner ID, refuses a cross-job resume and cancels
the other. A third call reuses the first outer ticket. The client checks
the captured call before removal and again after detach. This consumer
runs on the three Laser arms and as a separate linked Wasm module. [The live client](oracle/adapter/local_calls.rs) roots the
actual native calls. [The Rust comparison](oracle/local_calls.rs) drives
three original realms in a fixed order, including a second request
from inside a pump and both kinds of provider reply. The full gate
compares traces and seeds incorrect dispatch, call and inner IDs. Its
native client is test scaffolding. Apple's worker and UI are unchanged.

## Interface and ownership

Each module maps to a K file of the same stem. The table gives K prefixes.
For each listed method append an underscore and its Rust name to the prefix.
Reexports at the root and in carrier use the original binding. Data fields
keep their names. The actor bridge translates modes to its own four local tags. No mutable global state.
An owner issues requests with IDs, accepting a completion only for a live ID.
Host tools perform I/O. All slices are synchronous loans, with validated UTF-8
for text, u32 indices and u64 byte totals. Publish a result only on success.
An expected refusal returns status and progress. Discard a trapped job and
its unpublished storage, with unknown charge.

| Public Rust item | Planned K name or prefix | Owner and lifetime |
|---|---|---|
| actor, ActorState (Running, ShuttingDown, Closed), ScheduledTimer (id, fire_at_ms, repeat_ms, label) | ibx_actor, ibx_state, ibx_timer | Actor owns live timers and ordered due copies |
| IbexActorRuntime, new, account_partition_epoch, state, mode, live_vm_count, check_origin_grant, call_turn, schedule_timer, cancel_timer, advance_clock_ms, begin_shutdown | ibx_actor | One partition epoch, clock, grants and engine until shutdown |
| capsec, DenialReason (OutsideGrant, MethodDenied, BudgetExhausted, Revoked, Cancelled), as_str | ibx_caps, ibx_reason | Static reason bytes |
| DenialRecord (turn_id, principal, cap, operation_summary, reason, untrusted, suggested_minimal_grant), DenialSink.on_denial | ibx_denial, ibx_sink | Session emits snapshot after unlocking |
| BudgetDebit (calls, request_bytes, response_bytes, bytes_out, hold_concurrency), one_call | ibx_debit | Caller supplies charge |
| BudgetLease, session_epoch, Drop.drop, RevocationReport (session_epoch, vm_epoch) | ibx_lease, ibx_revocation | Session releases a matching live lease once |
| CapSecSession, new, with_approval_record, with_denial_sink, policy, approval_record, session_epoch, turn_id, in_flight_count, set_session_grant, session_grant_snapshot, reset_turn, reset_session, authorize_op, emit_denial, revoke_all | ibx_session | Shared accounts, approval, sink and grants. Turn change retains concurrency |
| CapSecResolver, new, with_env, with_fs, with_http, with_native_modules, CapabilityResolver.allows, verify_module_load, resolve | ibx_resolver | Session and backend handles. Realm owns minted capabilities |
| capsec_carriers, CarrierError (Denied, InvalidInput, HeapBudgetExceeded, Transport), into_js_error | ibx_carriers, ibx_error | Operation owns payload, VM owns guest error |
| HttpRequest (url, origin, method, headers, body), HttpResponse (status, headers, body), HttpTransport.resolve_ips, send_hop | ibx_request, ibx_response, ibx_transport | One hop owns buffers and stream until release |
| ExactHttpCarrier, new, fetch, fetch_simple | ibx_http | Carrier owns session and transport, call owns redirect and lease |
| FsBackend.realize_path, open_read, write_string, ExactFsCarrier, new, read_text, write_text | ibx_fs_backend, ibx_fs | Backend handles, operation owns both paths and lease |
| ExactEnvCarrier, new, get | ibx_env | Carrier owns values and session |
| NativeModuleDispatcher.invoke, ExactNativeModuleCarrier, new, invoke | ibx_native_dispatch, ibx_native | One lease per operation, stream closes on return |
| carrier, IbexAppCarrier, from_bytes, from_plan, verify_plan_exports, retire_replacements, engine, engine_mut, source_names, invoke_bytes, call_reply, answer, start_local_call | ibx_app | Carrier owns plan, module, signatures, replacement counter and engine |
| IbexCarrierWorker, start, call, Drop.drop | ibx_worker | Worker owns carrier until channel closes and thread joins |
| LocalRequest (id, package, operation, args), LocalCall, take_reply, take_requests, complete | ibx_local_request, ibx_local | Invocation owns pending IDs, reply, roots and realm until finish or drop |
| signatures_from_plan, IbexRuntime, from_bytecode, bytecode, answer, call | ibx_signatures_from_plan, ibx_runtime | Runtime owns bytecode and dispatcher with signatures |
| TURN_HOST_GLOBAL, PUMP_FUEL, TurnHost.request, TurnCall (host, pump, entropy_seed) | ibx_turn_host_global, ibx_pump_fuel, ibx_turn_host, ibx_turn | Call binds host and optional entropy until return, including failures |
| intl, IntlProvider, from_postcard, validate_number_options, validate_datetime_options, validate_plural_options, validate_list_options, validate_locale, cache_len, format_number, format_datetime, select_plural, format_list, format_relative_time, marker_count | ibx_intl | Shared catalogue and formatter caches, enabled only on request |
| verify_ibc_bytes | ibx_verify_ibc_bytes | Borrowed immutable artifact |
| IbexEngine, new, set_capability_resolver, with_fixed_now_ms, set_fixed_now_ms, with_turn_host, without_web_events, with_runtime_profile, with_intl_postcard, intl_provider, record_diagnostics | ibx_engine | Engine owns configuration, resolver, cache, session crypto and diagnostic sink |
| IbexEngine.replace_retired_runtime, last_pumps, template_resets, fresh_fallbacks, template_captures, last_used_template, last_fuel_spent, last_charged_bytes | ibx_engine | Engine retains telemetry and drops pooled VM on retirement |
| IbexEngine.verify_callable_exports, call_with_shape_refusal, call_bytes_with_shape_refusal, call_with_turn_host, call_with_detached_buffer, test_carrier_buffer_oom | ibx_engine | Turn owns borrowed inputs, roots, fuel and detachment, caller takes success |
| JsEngine for IbexEngine, format, config, compile_module, call_stateless, call_stateless_bytes, is_retired, live_vm_count | ibx_engine | Runtime-only engine, precompiled modules |

## Measurement rule

Use a reused reply buffer and identical mixed UTF-16 bytes in release builds.
Compare complete frame bytes first. Alternate order and keep raw pairs, repeat
Rust as a noise control, report median paired change and quartiles. A win needs
repeatable improvement beyond noise, including the integrated cost, before adoption.

## Current ownership

All entries below use the `ibx_` prefix. The native archive receives
borrowed storage. The component that supplies a buffer releases it.
Each cursor has a single writer. Start it from the documented initial
words and keep its backing private between successive calls. Abandon
the entire in-progress operation after a trap. These interfaces assume
a trusted caller and validated plan tables.

| Rust work | K entries and state | Still in Rust |
|---|---|---|
| wire/strings.rs | measure, reservation, string. Choose exact or conservative capacity, check limits, decode scalars, replace unpaired surrogates and commit the UTF-8 frame. | The caller in wire.rs lends a Vec tail and truncates unused capacity. |
| wire.rs | list, typed, args, read, read_error, count_ok, number_ok, reserve, element_width, room, collection, charge, index. IbxRead reports token bits, consumed bytes and faults. K selects diagnostics, traversal, growth and charging. | Lend plan rows, allocate storage, perform guest conversions and consume VM charges. |
| actor.rs | open_actor, schedule, cancel, advance, delivery, shutdown, can_turn, actor_result, origin, insert_origin, grant, set_label. Six-word clock, slot triples, packed label bytes, IbxLabel descriptors and grant keys. | Vec backing, URL parsing, returned String and engine lifetime. The vendored grants implementation normalizes host labels. |
| capsec.rs | admit, apply, turn_reset, drop_lease, epoch, live, commit, name_find, name_add. Family and principal indexes, five in-place counters per account and epoch-aware release. | Grant store, backing, lock, lease lifetime and VM bindings. |
| capsec_carriers.rs | method, http_step, follow, receive, redirect, location, sensitive, ipv4, ipv6. Four-word response cursor orders read, debit, reservation and publication. | Backend handles, URL joins, grants, transport, Vec and session. |
| host.rs | seed, fill, draw, refilled, view, prelude, host_binding, algorithm, digest, entropy, console, line and vendored crypto_format_uuid. K evolves stream words and checks log capacity before writing log bytes. | OS entropy, synchronization, VM callbacks and heap loans. |
| lib.rs | cache, promise, ibc_end, trailing, turn_fuel, frames, exc, message, meter. IbxMeter owns capture, reuse, fallback, fuel, heap and pump counters. Check section extent, compute limits, choose fault precedence and escape diagnostics. | Instruction verification, exception facts, realm, GC, evaluation and execution. |
| carrier.rs and runtime.rs | app_source, invoke, worker, signature, row, param, params, answer, name_find, name_add, diagnostic. IbxParams borrows a validated plan window. K maintains the sorted source index and sequences validation, retirement, execution, worker requests and signature traversal. | Plans, shapes, returned BTreeMap, dispatcher, worker thread and engine. |
| carrier/local.rs | local_key, parts, local_allowed, local_op, local_ticket, local_reply, local_wait, name_find, name_add. K manages allowed keys, IbxPending slots, serial replacement, decimal IDs and reply frames. | JSON conversion, backing storage, result shapes and VM roots. |
| turn_host.rs | binding, open_call, arguments, callback, install, pump, pending, diagnostic. Two words order drain, inspection, charge, resolution and call. | Callback loan, guest primitives and fault values. |
| web_events.rs | receiver, registration, poll, stored, listener, visit, propagate, abort. Poll cadence, snapshot limit, removal and fault policy. | GC-traced slots, properties, events and callbacks. |
| intl.rs | intl_binding, locale, style, option, currency, fraction, digits, truth. Interpret formatter options, defaults and numeric bounds. | Guest coercion, catalogue and caches. |

The five counter transitions use the Rust package's overflow setting.
On 64-bit hosts K asks for a continuation at the provider and retirement
limits. A checked Rust addition unwinds before that continuation. K
wraps on continuation. Meter updates are candidate records. A wrapped
counter triggers the same Rust check before publishing the candidate.
Only Rust holds guest values. A live pending ID may be zero.

Source, signature, local-operation and budget indexes use IbxName records. K writes
the sorted descriptors, appends key bytes and returns stable indices
for caller-lent values. A duplicate replaces the value in its old
slot. Rust allocates the three buffers and lends initialized rows to K
for each operation. The index cannot represent a key pool larger than
u32 or more than u32::MAX rows. This restriction, live VM operations
and the remaining Rust shape graph keep these rows partial.

IbxLabel records are private to the actor. Rust supplies initialized
rows and a byte buffer. K checks capacity before writing, closes the
gap on removal and adjusts offsets. Empty labels use a zero descriptor.
Keep all live label bytes within a u32 slice. Releasing many one-shot
timers in a single batch can take quadratic work. The public Rust API
has no equivalent aggregate limit. The engine and actor own their
respective backing allocations until drop or shutdown. The callback
tables choose names and tags. Rust still constructs live VM closures.

## Reproduction

Run in this directory. Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and RUSTUP_TOOLCHAIN. Set RUST_TREE
to the Exact3 checkout for harvest,
integration and benchmarking. The build-only mode needs no Exact3 source.
Output goes under CARGO_TARGET_DIR/ibx-check. Use the pinned compiler,
Node, wasm-ld, a native linker compatible with the SDK, Cargo with the locked offline dependencies and LLVM ar.
The offline test uses Cargo directly. No Cargo deps directory is assumed.
The recorded run used the following environment.

* K_PIN `3214567e49a7c269f30b969994aa3e2fde1541a2`
* EXACT3_PIN `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`
* `rustc 1.100.1 (20ddd0171 2026-11-25)`

* `./check.sh build` verifies both targets and emits the archive
  without visiting the Rust tree.

* `./check.sh` builds the joined library, verifies native64 and wasm32
  with Lean, harvests Rust answers and runs three-arm and Node Wasm
  comparisons. Each mutant must produce an actual failed test. The
  script restores the stock sources in scratch before applying the
  adapters, then runs the original Ibex and Android session suites.
  Supplemental checks exercise the remaining calls and challenge writer publication.
  The [native writer check](oracle/writer_check.rs) compares capacities and
  physical loans, then seeds two boundary edits and two discarded answers.
  The repository gate runs here too. It needs npm and the complete Laser tree.
  A successful run writes `$CARGO_TARGET_DIR/ibx-check/evidence.json`.
  The [committed evidence](evidence.json) is a copy of a successful run.
* `./check.sh replay` checks stored vectors and writes replay.json in the output directory.
* `./check.sh probe runtime intl` reharvests, checks selected modules
  and runs library tests. It leaves the full evidence alone.
* `./check.sh bench` builds the optimized mixed-text comparison and
  writes `$CARGO_TARGET_DIR/ibx-check/paired.txt`. See the
  [recorded timings](oracle/paired.txt). Next run
  `python3 oracle/bench_names.py` for the [name index](oracle/paired-names.txt)
  and `python3 oracle/bench_reader.py` for [reader timings](oracle/paired-reader.txt).
  Run `python3 oracle/bench_names.py pending` for [pending tickets](oracle/paired-pending.txt).
  Run `python3 oracle/bench_paused.py` after the build for [worker costs](oracle/paired-paused.txt).
  It uses its own scratch copy and writes to `$CARGO_TARGET_DIR/ibx-paused`.
  Use `python3 oracle/ratios.py` to summarize the committed pairs.

All check modes leave tracked files unchanged. Rust writes fresh answers
under the output directory. The check compares them byte for byte with
the committed inputs before replay. A mismatch stops the check and
names both files. Build, replay and benchmark commands share temporary
files, so run them sequentially.

For a clean run from the repository root with a temporary destination
outside the checkout, use the following commands.

```sh
snapshot=$(mktemp -d)
git archive HEAD | tar -x -C "$snapshot"
cd "$snapshot/examples/exact3/js/ibex"
env -u RUST_TREE ./check.sh build
./check.sh bench
python3 oracle/bench_names.py
python3 oracle/bench_names.py pending
python3 oracle/bench_reader.py
python3 oracle/bench_paused.py
./check.sh
```

The crate stays linked to the original VM. Handwritten adapter templates
in oracle/adapter supply bodies only. oracle/prepare.py keeps the
original Rust signatures and applies the substitutions in a disposable
copy. Harvesting uses additional test modules with access to private
operations. All upstream tests remain unchanged. The ignored SDK matrix
requires an external bundle set. See [research.md](research.md) for
additional failed checks and limits of this evidence.

Each oracle/writer.bin record starts with three little-endian u32s
(wide flag, input length, prefixed frame length), then raw bytes, frame
including a leading unit, then three (end, reservation) u32 pairs for
short, exact and generous budgets. Other Rust probes emit K replay text
compared with the files matching `oracle/*_cases.txt`. Private K tests
cover allocation refusal, stack guards and protocol transitions.
These assertions are counted separately in the study.

## What the checks cover

The full run first tests the unmodified Rust writer with the adapter
absent. The runtime check must reject this successful Rust run for
missing K calls. It resets its markers before integration. Each mark
follows the native return and status check. The [manifest](oracle/calls.tsv)
lists the required symbols for each source. Only the adapted suites and
their supplemental comparisons can satisfy it. The latter compare the
Intl, runtime and carrier vectors and a local-call trace against Rust. This covers
reply, cancellation, unknown ID and repeat completion. The separate
[profile trace](oracle/overflow.rs) checks five counter overflows with
overflow checks both enabled and disabled, each time with the opposite
debug assertion setting. The check removes one symbol at a time from
the observed set to confirm that each missing call causes rejection.
It also verifies the file inventory, newline counts and the original
Rust test bytes against the pin. The writer calls ibx_measure internally
and the generated tests exercise it directly. The supplemental
[writer probe](oracle/publication.rs) tests both bindings after a
successful native return and checks their effects on the caller.
It also rejects a control that invokes both bindings and publishes
the Rust result. It checks that a trap surfaces with its original
kind and that the caller keeps the old prefix.
The [reader control](oracle/read_publication.rs) varies returned bits,
consumption and error text. [Storage controls](oracle/storage.json)
alter seven more successful results. A skipped call or a replacement
Rust answer must change the outcome of the corresponding probe.
A trace alone cannot establish consumption at every partial call site.

[Generated inputs](oracle/generated.rs) exercise typed and untyped frames,
Latin-1, UTF-16, URL keys with grant decisions, section extents after
Rust header validation, sensitive header names, app source selection,
runtime signatures, [local operations](oracle/generated_local.rs),
[Location fields and sorted name lookups](oracle/generated_names.rs),
[six reader operations](oracle/generated_reader.rs),
[receiver and fraction inputs](oracle/generated_numeric.rs) and
[HTTP method tokens](oracle/generated_methods.rs).
The UTF-16 run also compares complete eight-unit blocks around U+0080.
Each has at least one million comparisons. Two
more sweeps compare diagnostics on every Unicode scalar. Check bytes,
public error text, reservation and guard bytes where applicable. NaN
results are compared by class, other floating results by bits including
signed zeros. These paths return bytes, integer decisions or statuses.
No platform transcendental functions or serde derives supply a K answer.
The Wasm tests link a 1 MiB stack. A separate Wasm measurement expands
Latin-1 to exactly 64 MiB and then tries one extra output byte.
The list reader receives an actual string one byte below, at and
one byte over the same cap. A separate Wasm fixture checks name
insertion in initialized storage including the bytes on refusal.
The [timer probe](oracle/label_rows.js) verifies row edits and packed
bytes after scheduled label replacement, deletion and refusal.

## Mutation checks

Run from this directory in the same environment. The full check uses
separately named copies of the module and tests for each directed edit.
Only unchanged dependency definitions are shared. It requires a common
failed test on all three Laser arms for each edit.

For the wider sample, the following commands run the audit examples,
seed up to 40 faults per implementation file and replay earlier survivors.

```sh
python3 oracle/audit_faults.py
python3 oracle/sample.py "$CARGO_TARGET_DIR/ibx-sample" reader telemetry bindings methods payloads
python3 oracle/sample.py "$CARGO_TARGET_DIR/ibx-sample" local_calls
python3 oracle/recheck.py
```

The sample driver gives kmutate the implementation file, the fixed
prefix and the vector tests in a private root. It checks the exact
joined text against the ordinary replay before running the copies.
The driver retains reports with survivors for inspection. To sample
using the entire crate root, run the following for a chosen file.

```sh
file=capsec_carriers.lsrk
kmutate "$file" --root "$PWD" --jobs 2 --run "python3 oracle/mutate.py ${file%.lsrk}" \
    --out "$CARGO_TARGET_DIR/${file%.lsrk}.tsv"
```

The [first sample](oracle/kmutate.tsv) and [audit sample](oracle/audit-sample.tsv)
record the results before adding tests for their survivors. Columns
are one-based character offsets, counting tabs as one character.
Each [first recheck](oracle/rechecked.tsv) and [audit recheck](oracle/audit-rechecked.tsv)
names a failing test. The recheck first runs the unchanged module, then
requires a named Wasm failure for each distinct surviving edit except
the [documented equivalents](mutation-survivors.tsv). These samples
are separate from the always-on directed tests and the
[dependency witnesses](repro/README.md).

The 640 historical edits were recorded with compiler
`91ed8193ec878057442a32463ff2c33e4a7b57be` at commit `a1aead027c`.
The 680 audit edits for the then-current 17 files and the five new files'
[170 edits](oracle/storage-sample.tsv) used update 6
`335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`.
Two extra controls [reject both callback edits](oracle/storage-rechecked.tsv).
The [final sample](oracle/storage-final.tsv) retains the four unchanged
method and two unchanged label outcomes with reasons in the same ledger.

On update 7 three changed implementations needed new samples.
Run `python3 oracle/sample.py "$CARGO_TARGET_DIR/ibx-sample" carrier local telemetry`.
Two [initial local edits](oracle/serial-survivors.tsv) survived. The
[new assertions](oracle/serial-rechecked.tsv) check the exact package
prefix and a leading separator. The final [ticket and carrier](oracle/serial-final.tsv)
and [meter](oracle/meter-final.tsv) runs rejected 120 of 120 edits.
Three edits to the old zero-as-empty guard have no source line left.
The recheck reports these as retired and tests the new occupancy rule.

The shared module's [initial sample](oracle/paused-initial.tsv) found
one missing case. An index lookup must still work when the last slot
is occupied. The named test test_ibx_shared_queue now rejects the
[changed guard](oracle/paused-survivors.tsv). The [repeat sweep](oracle/paused-final.tsv)
rejected all 40. Run `python3 oracle/recheck.py local_calls` for the
reduced comparison.

`python3 oracle/sweep.py` checks [the input index](oracle/sweep.json).
For each module it hashes the implementation, replay after survivor
tests, vectors, applicable JS drivers, entire vendor tree and recorded
compiler pin. The index identifies the closed set of inputs, including
tests added after the initial samples. It does not rerun those samples
or transfer counts from a previous compiler. The full gate verifies the index and the current replay scripts, then
records the matching compiler entries separately from historical ones.
The directed changes run on every full check. Older sample results stay in their original files.

Scaffolding includes 3,360 lines of Rust oracle code, 768 of benchmarking,
1,777 of Rust adapter templates, 2,003 of Python including adapter assembly,
1,243 of K replay support, 138 of JavaScript, 12 of shell and 192 directed
mutation rows. More directed changes are in oracle/run.py. Generated
case files add 3,880 lines. Separate dependency probes add 130 K,
51 Python and 10 Rust lines. The implementation has 1,829 K lines
before dependencies, including 121 in the shared module.
