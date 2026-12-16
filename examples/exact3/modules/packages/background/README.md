# exact-pkg-background

The port targets Exact3 fa6a2bcc. See [coverage](coverage.csv) and the
[latest results](research.md#latest-checks). The [audit response](AUDIT-RESPONSE.md)
covers the three reviews.
The Rust edge lends compact UTF-8 buffers and projects typed values. K decides
what to store, discard, publish or return to the caller. Every edit builds an
unpublished successor. On capacity refusal the caller can retry from the same
snapshot. A trap discards scratch and leaves the cost unknown. The caller drops
the backing storage after the last borrow.

## Interface

| Rust public surface | K counterpart | Owner |
|---|---|---|
| native | native.lsrk and door.lsrk | one host per session |
| PACKAGE_ID, MIN_SYNC_INTERVAL_MS | BG_PACKAGE, BG_MIN | read-only |
| TaskConstraints (unmetered, charging, discretionary) | bg_codec, registration boolean fields | caller then schedule |
| SyncRegistration (task_id, min_interval_ms, constraints) | bg_codec, UTF-8 key, u64 interval, flags | caller then schedule |
| BackgroundError (Destroyed, RedirectGrantDenied, InvalidRedirectUrl, InvalidConstraint, UnknownTask) | tagged refusal with hop and URL, message or task | producing call |
| validate_redirect_chain | bg_redirect, bg_segment | K checks borrowed origins in hop order |
| schema | bg_schema, bg_target, bg_android_only | K constructs target support, bindings and Android predicates |
| BackgroundReducer, L1Reducer::initial_state, step | bg_initial, bg_step | K creates session and durable revisions plus ordered effects. L1 owns crash and replay |
| validate_sync_registration | bg_validate | caller lends task and interval |
| registered_sync_ids | bg_ids | K projects durable task keys and intervals |
| native::DoorCallOutcome (Settled, Queued), Woken | settlement and waiter tags, ordered request and lease pairs | door grants leases, K routes wakes |
| WEB_DECLARED_REFUSAL | BG_WEB | read-only |
| HeadlessWakeBudget (max_duration_ms, max_items), Default | bg_codec, budget pair, bg_default | K host |
| WakeOutcome (Drained, Unknown, BudgetExhausted) | bg_codec, tagged counts and interruption reason, bg_wake | K history |
| AccountSchedule (account_id, registration) | bg_codec, account and registration row | K schedule map |
| NativeBackgroundHost, new | bg_native, bg_new | K session snapshot |
| session_id, generation, is_destroyed | session, generation and destroyed projections | K session |
| scoped_task_id | bg_scoped | caller receives formatted string |
| register_sync, unregister_sync, cancel_account_schedules | bg_schedule | K updates or filters by exact account |
| active_task_ids, wake_history | ordered keys and bg_history | K session, host lends the selected slice |
| run_headless_wake | bg_wake | K charges item and elapsed budgets before appending one outcome |
| call_through_door | bg_call | K requests admission, queues or runs and asks for delivery |
| drain_woken, take_resumed | bg_drain, resumed projection and reset | K consumes FIFO and routes foreign grants |
| cancel_queued, destroy_through_door | bg_cancel | K withdraws requests and rechecks live grants |
| destroy | bg_destroy | K clears schedules and history |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. EXACT3_BASE supplies the reference
when RUST_TREE is unset. Set K_PIN (or LASER_PIN) and EXACT3_PIN to the
commits of those inputs. A missing pin falls back to Git metadata in
the corresponding checkout. The report also hashes the actual compiler
and Lean checker and records the running Rust toolchain. `./check.sh bench` compares registration
validation on identical ASCII, Unicode, blank and out-of-range inputs.
Alternate optimized Rust and K after warmup, compare every result and report
raw nanoseconds and memory. This baseline cannot establish shipping parity.

## Build and boundary

Use the pinned Rust tree as RUST_TREE. Run from this directory. The reference
and adapter builds use separate phases of a scratch workspace. Run
`./check.sh build` with RUST_TREE unset to verify and compile only K.
[The join](oracle/module.py) reads `order` and the committed providers.
It needs no Rust source. The production K files total 1,248 lines excluding
vendor, including the generated debug table. The linked providers come
from four base files and grants/text. Only the files listed in
[order](order) enter this build. The other 108 vendored K files are
unchanged dependency snapshots required by the porting brief. They do
not contribute to this package's test, function or verification counts. The original implementation totals
910 physical lines.

Before joining K, [the provider check](oracle/providers.py) invokes the
published base refresh tool in a checkout. For a separate package copy
set EXACT3_K_BASE to the checkout's examples/exact3/base directory to run
the same comparison. With no sibling checkout the package checks the
[committed snapshot hashes](oracle/base.json). Both paths check the full
file list and every byte. A new snapshot number alone leaves the
checkout check valid. Update the archive hashes when the files change. The wire decoder uses base_hex4_strict
for four mandatory hex digits.

The check keeps all outputs under CARGO_TARGET_DIR. The scratch workspace copies the package and
links the other unchanged directories. The regular run compares
the reference output to both committed fixtures and writes its fresh report
in `background/evidence.json`. The standalone build writes
`background-build/libbg.a`. The benchmark writes
`background-bench/baseline.json` and reports peak RSS in KiB. It uses
the Darwin or GNU time command on PATH, overridable via TIME_BIN.

The public Rust adapter keeps the original constant values and data types.
The K descriptors in [codec.lsrk](codec.lsrk) define field names and order.
At runtime bg_codec selects the next field, recognizes bytes and full-width
numeric identifiers, tracks the seen mask and requests ignore, duplicate,
missing or finish. Serde requires static field names, so the harness projects
those same descriptors to Rust field slots before compiling the adapter.
The caller can supply an arbitrary Serializer or Deserializer. The bridge
performs the requested trait calls, supplies typed output slots and passes
through the caller's primitive conversions and errors. This covers
TaskConstraints, SyncRegistration, HeadlessWakeBudget, AccountSchedule
and all three WakeOutcome payloads. K also chooses their discriminants.
The public traits also accept sequences, reordered maps and unknown keys.
The generated run compares bytes and error strings against the original
Rust types and checks each public type separately. The integration trace
requires K requests on both read and write, including inside nested types.

The K side receives compact UTF-8 JSON with canonical escaping, sorted value
keys and no duplicate fields. This is a typed transport. Callers may only
pass snapshots and continuations produced by this instance. Arbitrary
untrusted JSON needs a separate decoder. The redirect input uses u32
little-endian lengths, and each origin carries a capability, scheme, host
and u32 port. The result selects the original URL by its hop index.
A single hop or a chain that cannot be packed into a u32 loan uses
[bg_segment](segments.lsrk). The caller supplies windows into valid Rust
strings. K keeps the phase, port and match flag in a continuation and
reports the number of host bytes consumed. The first URL window includes
the scheme prefix. Later windows may split a scalar because matching is
bytewise. A grant window includes one lookahead byte when available.
The segmented entry assumes typed UTF-8 input. The packed entry validates
the raw bytes, including the path. Registration validation splits long
IDs at scalar boundaries and asks K whether each piece is blank.

`bg_native` and `bg_door` return a pair of u32 lengths in a u64, state
above reply. State length zero retains the prior revision. All ones requests
larger scratch. One less signals invalid input. The host only repeats the K
transition on short output, keeping any external completion for the retry.
`bg_settled_reply` converts the retained outcome into the door's reply.
The caller's ModuleDoor and coordinator own leases. K handles cancellations,
foreign grants, scheduling, resumed outcomes and teardown. Rust supplies
backing buffers. On the first borrow of a revision the adapter projects the
byte range K selects into a boxed output slice. It exists to lend stable Rust String and WakeOutcome
addresses. Each borrow uses the live row range from K. Transitions never
read this slice. Repeated reads reuse the typed projection until the
next changed revision. A revision with no history reads needs no projection.

The adapter sizes the initial loans using the lengths of the snapshot,
command and completion plus 256 bytes. It saturates at the largest supported
result size and can grow again. The [scale test](oracle/scale.rs) registers
1,500 distinct tasks on one host, compares the sorted active IDs with Rust
and counts every native binding invocation, including retries. K still
scans and rewrites a flat snapshot for each change. For N registrations
of distinct fixed-size tasks the retained snapshot takes O(N) space and
the series takes O(N²) work. Use the registration validation benchmark
only for the stateless validator.

When an index into a reducer state would panic, K returns a refusal with
the entire Rust Debug message, including escaped keys and the JSON type.
The adapter raises the supplied panic payload. K
checks the session first on durable completion. Loan growth stops at u32::MAX. Some output
codes are reserved for retry and malformed data. Nested JSON state,
commands, completions and replies still need to fit their contiguous
wire formats. The tests cover checked arithmetic and real split fields.
They do not allocate a 4 GiB host snapshot.

[Entry probes](oracle/entries.py) derive a list of public methods and
trait operations from the adapter. Each probe constructs matching fixtures
in the original Rust and adapter modules. Only the named call is measured.
The check demands both equal results and a direct binding call. It tries
the original Rust implementation in that slot and also suppresses the
binding results just for that call. Both controls must be rejected.
On macOS the package run additionally invokes the two ignored Swift tests
with Xcode. The evidence lists skipped probes elsewhere.

After the release integration run, the check recompiles a separate copy
of the emitted C with entry logging. The adapter must reproduce every
Rust vector and call each package function. A separate trace at the Rust
binding boundary distinguishes direct calls from internal K calls. Each
binding and each exported body is independently made to return zero.
A skipped call must change the output or fail. The check also replaces
the validator with the original Rust implementation in a disposable copy.
It must produce the same answers and lose exactly the direct bg_validate
call. The ordinary integration tests use the original release library.

The full check regenerates [the Unicode runs](debug_table.lsrk) from Rust
string Debug and compares the committed bytes. [The generator](oracle/generated.rs)
also checks the release K library against the original Rust package for
every Unicode scalar. It exercises all ten input entries with seed
0xc0ffee, including control characters, nested values and redirect refusals.
It checks single-byte URL tails and malformed UTF-8 separately. The three
remaining exports take only an output buffer.

The test drivers, generated bindings, vectors, dependency snapshots
and adapter are excluded from port totals. The [evidence](evidence.json) lists commands and counts. The [study](research.md)
describes the limits of the comparison.

## Mutation audit

The regular check seeds independent changes against specific witnesses under
`laser test`. It also runs the original module on wasm32. To repeat the
separate automatic sample, use the same environment as above with TMPDIR
in scratch. Run this in the package directory with kmutate on PATH.

```sh
for name in native door segments
do
  kmutate "$name.lsrk" --root . --seed 1 --max 40 --jobs 2 --timeout 300 \
    --fast "python3 -B oracle/faults.py $name" \
    --run 'python3 -B oracle/faults.py' --out "$TMPDIR/$name.tsv"
done
```

The automatic runner uses only scratch copies, building checked wasm32 at -O0 and checking
the committed Rust vectors and private K tests. It can also reject a change
at compile time. The runner stops a nonterminating Node replay after
15 seconds. [The earlier sample](oracle/automatic.tsv) separates
the original result from the disposition after adding witnesses. A row
marked `regression test` failed on the new test. See [equivalent changes](mutation-survivors.tsv) for the
accepted edits. The sample covers up to forty faults per file.

[The previous sample](oracle/audit-automatic.tsv) records the independent
audit follow-up. The targeted and automatic sets overlap. The generated
debug table has no function bodies. The full check regenerates and compares
it, then tests its behavior on every Unicode scalar.

[The update 7 ledger](oracle/update7-automatic.tsv) lists the compiler
pin and disposition for each retained or refreshed sample. It covers
the original six unchanged files plus reducer, codec and history.
The two reducer capacity regressions are part of the main check.

The [round 3 sample](oracle/audit3-automatic.tsv) supersedes the native
and door rows and adds the segmented parser. Only these files changed
their implementation or relevant fixtures. The [manifest](oracle/sweep.json)
binds the fresh sample to its pin, drivers, vectors, private tests, order,
all joined K, every vendored K file and both ledgers. The other 256 results
retain their original compiler pins. They are historical samples.
