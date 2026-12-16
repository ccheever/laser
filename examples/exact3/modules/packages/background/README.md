# exact-pkg-background

The port targets Exact3 fa6a2bcc. See [coverage](coverage.csv) and the
[latest results](research.md#latest-checks). The [audit response](AUDIT-RESPONSE.md)
records the earlier review.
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
| validate_redirect_chain | bg_redirect | K checks borrowed origins in hop order |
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
It needs no Rust source. The production K files total 1,180 lines excluding
vendor, including the generated debug table. The linked providers come
from base snapshot 007 and grants/text. The original implementation totals
910 physical lines.

Before joining K, [the provider check](oracle/providers.py) invokes the
published base refresh tool in a checkout. For a separate package copy
set EXACT3_K_BASE to the checkout's examples/exact3/base directory to run
the same comparison. With no sibling checkout the package checks the
[committed snapshot hashes](oracle/base.json). Both paths check the full
file list and every byte. Updating base requires regenerating these hashes
from the newest published snapshot. The wire decoder uses base_hex4_strict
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

`bg_native` and `bg_door` return a pair of u32 lengths in a u64, state
above reply. State length zero retains the prior revision. All ones requests
larger scratch. One less signals invalid input. The host only repeats the K
transition on short output, keeping any external completion for the retry.
`bg_settled_reply` converts the retained outcome into the door's reply.
The caller's ModuleDoor and coordinator own leases. K handles cancellations,
foreign grants, scheduling, resumed outcomes and teardown. Rust supplies
backing buffers. Each new revision publishes a boxed output slice at the
byte range K selects. It exists to lend stable Rust String and WakeOutcome
addresses. Each borrow uses the live row range from K. Transitions never
read this slice. Reprojecting history costs extra time and linear space.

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
checks the session first on durable completion. Buffer growth stops before
a result length would collide with the reserved codes. The generated
bindings and the redirect packer check sizes before conversion.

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
every Unicode scalar. It exercises all nine byte-input entries with seed
0xc0ffee, including control characters, nested values and redirect refusals.
It checks single-byte URL tails and malformed UTF-8 separately. The three
remaining exports take only an output buffer.

The adapter in `oracle/adapter` is 653 lines including its build script.
The oracle and benchmark use 1,505 Rust lines. The drivers use 809 Python
and 62 JavaScript lines. The 256 private K test lines, generated bindings,
vectors, dependency snapshots and scaffolding are excluded from port totals.
The [evidence](evidence.json) lists commands and counts. The [study](research.md)
describes the limits of the comparison.

## Mutation audit

The regular check seeds independent changes against specific witnesses under
`laser test`. It also runs the original module on wasm32. To repeat the
separate automatic sample, use the same environment as above with TMPDIR
in scratch. Run this in the package directory with kmutate on PATH.

```sh
for file in lib.lsrk redirect.lsrk schema.lsrk wire.lsrk reducer.lsrk native.lsrk door.lsrk codec.lsrk history.lsrk
do
  kmutate "$file" --root . --seed 1 --jobs 2 --timeout 160 \
    --run 'python3 -B oracle/faults.py' --out "$TMPDIR/$file.tsv"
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
