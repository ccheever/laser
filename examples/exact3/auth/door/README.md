# The Exact3 account door in Laser K

This is an experimental Unix port of the decision logic in Exact3's
account door. The [coverage table](coverage.csv) lists each implementation,
the Rust reexport layer and the original tests. Rust hosts the OAuth
controller, engine, backend and writer capabilities. They are dependencies
of the door. This work does not replace their implementations or change
the shipping workspace.

The [audit response](AUDIT-RESPONSE.md) records all three reviews. Account
projection, header expansion, product launch and write fences use K
request and completion protocols. Five implementation files still share state
with Rust. The reexport layer and the original tests stay in Rust.
Rung 3 records integration. The coordinator alone assigns rung 4.

## Interface and ownership

Names below omit the K prefix `ad_`. A dash denotes a direct Rust
loan or forwarding method without a separate K entry. The adapter
lends opaque objects, fixed-size state arrays and byte buffers. K
updates the reservation, attempt, flight, header and file continuations.
Door IDs cross as two u64 words. Slice lengths are u32. Absolute
header offsets, list positions and file byte counts are u64. A refused operation publishes only
its refusal. Unpublished output is discarded on a trap.

| Rust public item | K counterpart | State and remaining host work |
|---|---|---|
| state_name, account_value, outcome_value | state_name, project, selection | K selects ordered fields, typed values, visibility and errors. Rust lends the plan, invokes Value constructors and supplies static label storage. |
| AccountEngine, Opener, Directories | opener, startup | Rust retains the engine, factory closures and typed directory. |
| DoorConfig (auth, envelope, read, base, grants, url, silent) | — | Rust owns the configuration and decoder. |
| DoorCapability (door_id, generation, login, engine, credentialed) | live, classify | Rust stores the engine handle and stamped identity. K checks all identity words. Clones share an atomic resend state. |
| Phase (Outside, Starting, Inside, Closing, Failed) | phase | K hides retry as starting. Rust retains the typed stage. |
| AccountDoor::open, open_in | startup, open, enter, install, partition_start, observe | K orders decode, admission, controller creation, randomness and initial load. Rust supplies the directory, controller and initial object graph. |
| AccountDoor::snapshot, id, generation | — | Rust lends the controller snapshot and identity and reads the atomic generation. |
| AccountDoor::phase, partition, engine, refusal, failure, ended | phase, partition, stage_action | K decides partition visibility. Rust lends stage payloads, status, failure and last close result. |
| AccountDoor::settled, read_landed, deadline, retry_unlock | settled, landed, deadline, retry_ms, moving, stage_action | Host keeps Instant values, calls the controller on unlock and clears a refused start. |
| AccountDoor::pump, take_calls, deliver, Drop | pump, drain, filter, reply, deliver, live, snapshot, source, find_source, follow, moving, retirement, leave, advance, refused, collection, release | K orders the pump, start and close transitions. The vendored origin-start K drives writer startup and close. Rust retains queues, calls engines and publishes the generation. Drop releases the reservation. |
| AccountDoor kept file storage | kept_path, temporary, kept_io | K requests file operations and orders collision retries, synchronization and cleanup. Rust lends file handles and OS results. Non-Unix paths use the Rust directory API. |
| Fence::new, passed, holding | stamp, passed, begin_hold, visit_hold, finish_hold | K stores the opening generation and revision, tracks eligibility and decides publication. Rust loads the caller’s atomic and invokes the leased action on request. |
| Engine(AccountEngine), Collection | — | Rust forwards opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies and unshown_refusals. |
| Fenced::new, Door, AsyncClose | gate | Rust retains the writer and forwards post, close, pumped, detach_on_drop, worker_ended and begin_close. |
| FencedDirectory::new, StoreDirectory | stamp, gate, visit_hold, finish_hold | K stores the epoch and checks before open, open_next, open_next_when and destroy. Rust wraps and closes handles. |
| FencedStore, Store | gate, visit_hold, finish_hold | Rust holds the lease on commit and forwards opened_durable, get, get_many, range, maintain and space. |
| fill | next_header, literal, expand, append, reason | K owns list order, window progress, growth, callbacks, diagnostics and publication. Rust lends windows and strings and invokes the providers. |
| Product (session, viewport, platform, draw, row_pairs), opener | opener, product | K captures session, epoch, viewport bits and row-pair support and orders live draws, factory invocation, open and configuration. Rust holds opaque callbacks and engine slots. |
| AccountDoor::launch, launch_in | launch, opener | K selects the native or supplied directory operation and publishes its result once. Rust calls the requested open method. |
| RefreshTicket, RefreshWork::ticket, refresh_with, Refreshing::result | issue, refresh_ticket, receive, finish, pending, commit | K stores one outstanding ticket. Rust retains the typed worker, completion and weak liveness handle. |
| AccountDoor::take_refresh, refreshed, cancel, parked_visits | receive, landing, land, cancel, unpark, sweep, detach, parked, retry_step, advance_refresh | K owns ticket consumption, cancellation and retry decisions. K counts visits. Rust lends typed slots, holds Instant values and executes atomic updates. |
| Unheld (Moved, Busy, Unreadable), Committed::holding | lease, hold | K compares observed and expected revisions. Rust acquires and releases the lease across the call. |
| SharedStore::new, backend, committed, TypedBackend, LeasedBackend | book, unbook, reserved, hold, pending, commit, growth | K changes the reservation and orders pending commits. Rust owns the backend, locks and pending completion vector and forwards read_typed, write_typed, lease, try_lease and try_flight. |
| SignInTicket, SignInStep (Authorize, Exchange), SignInWork::ticket, step, exchange_with, Exchanged::result | attempt, awaiting, sign_ticket, sign_reply, exchange, slot | K owns sequence, active generation, nonce and phase. Rust retains URLs, forms, clock, endpoint and typed completion. |
| AccountDoor::take_sign_in, authorized, exchanged, attempt | begin, attempt, awaiting, authorize, answer, try_exchange, settle_attempt, end_login | Rust retains callback and unread answer slots, invokes the controller and releases the typed step. |
| DoorWork::capability, method, url, target, body, forced, header_names | classify | K classifies the headers. Views borrow the Rust work payload. |
| Outgoing (method, url, headers, body) | — | Carrier borrows the host request only during handoff. |
| AccountDoor::take_work, dispatch | drain, filter, dispatch, grant, read_error, filled, handoff, scrubbed | K gates, delays, parks or refuses. K requests grant windows. Rust lends work payloads and readers and holds the lease while invoking the carrier. |

### The host boundary

[Shared K declarations](types.lsrk) define the revision, tickets,
reservation, pending batch, compaction moves, name cursor, fence stamp
and callback state. The adapter uses generated layouts. K computes
stable moves for up to 64 borrowed generation rows per call. Each
retained row has an absolute source and destination. Rust performs
these swaps on opaque values, then truncates the returned vector.
Rust also supplies the clock, atomic loads, locks and typed stage slots.
K accepts u64 queue lengths and capacities and returns an i64 growth
request, with −1 indicating refusal. The host executes
reserve_exact, moves typed values at the selected positions and drops
discarded values. A reentrant drain resumes with its own remaining count.
The bindings log completed calls in the test overlay only.

The host maps Rust enums, returns borrowed getters, implements Debug for partial rows and
invokes external APIs. It retains secrets and closures in typed slots.
The door never serializes these into fixtures. There is no serde decoder
in the adapter. Text from Rust strings is UTF-8. Unix paths may contain
non-UTF-8 bytes. The round 3 reviewer tested the merged input revision
on Linux x86-64. The results here cover the revised code on macOS
arm64 and wasm32.

### Refusals and limits

Each ABI slice fits u32. Header scanning, seal comparison and replacement
validation borrow at most 1 MiB at a time. K stores absolute positions
and growth requests in a ten-word frame. Literal headers reuse the
input. A draft is published only after the final checked append.
Diagnostics use separate loans for the name, header and provider error.

The account cursor requests a name at a time. Ten bytes distinguish
all known fields, whose longest name has nine bytes. Unknown fields
borrow the entire name for the diagnostic. A selected subject, code,
message or error is a typed slot, with no packed length. The portable
replay alone retains the packed account format. Grant and source names use paired
windows of at most 1 MiB. K selects the first matching row and supplies
the missing-source diagnostic with an insertion point for the original
string. Thirteen bytes distinguish every source tag, the longest of
which is twelve bytes. Both legacy packet decoders are test-only.
The snapshot cursor and list counts are u64. In work, each classified
header name, value and sealed handle still has to fit one ABI slice.

Queue growth and header capacity accept wide counts and check them
before narrowing. K refuses an exhausted ticket before changing state.
The host translates a checked overflow to Rust's panic. With overflow
checks off, K wraps the counter and issues ticket zero. Visit counts
are maintained only in builds with debug assertions.

## Checks

From this directory run `./check.sh` with the pinned `LASER`,
`LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN`,
`K_PIN`, `EXACT3_PIN` and `RUST_TREE` pointing to the reference root.
If `RUST_TREE` is unset, Rust comparisons use `EXACT3_BASE`. Python 3,
Node, Cargo, kmutate and a populated offline registry are required.
The large comparisons need a 64-bit host with room for both a 4 GiB
input and its growing output, plus allocator and tool overhead. Run modes
sequentially. The driver rebuilds a disposable overlay and writes logs
under `$CARGO_TARGET_DIR/auth_door`. If the environment does not supply
a target, it prints the temporary output path it created.

The default run writes `evidence.json` and `cases/<package>.tsv` under
that output directory. It leaves all tracked files alone. The checked-in
[evidence](evidence.json) and [case traces](oracle/exact-auth-door.tsv)
are copies from the local clean run. The runner checks the vendored base
files against the numbered snapshots in this repository before building.
It prints every matching version and requires the latest one. The three
files in this checkout match base 007.

- `./check.sh build` joins the vendored K and builds the verified ABI and
  library without reading the Rust source tree. Both `RUST_TREE` and
  `EXACT3_BASE` may be unset.
- The default compares fresh Rust output with the committed vectors,
  runs Laser's three test builds and fixed mutations, runs wasm32, checks
  thirteen million generated comparisons and runs both unmodified test suites
  plus the vectors through the linked overlay. It includes the 4 GiB
  literal and account subject, 2 and 4 GiB handle expansions, full 16 MiB
  packets and four counter profiles. Fixed faults first run the relevant
  replay tests on wasm32. A named failure ends the trial. A pass requires
  the full three-arm replay of the fault. The unmodified suite always
  runs on all four targets.
- `./check.sh integrate` runs the original suites and linked vectors.
  The trace tables record completed calls by test thread. A dash means
  none was recorded. Each export must fail a control when skipped with
  `Fail(987654)`. A separate run changes one successful return or edit
  after the real call. The check requires a named test failure or a
  difference from the passing linked vector run. For the fence it
  requires specific assertions in the [public test](oracle/answers.rs).
  See the [audit response](AUDIT-RESPONSE.md) for the limits of this
  evidence. No device, Swift host or external identity service is needed.
- `./check.sh mutate` checks the [sample ledger](mutation-results.tsv).
  The default run also checks it. Each row records source and replay
  digests and the compiler used for the sample. The context digest
  guards the compiler, joined code, vendors, tests, vectors and scripts.
  Seven historical rows retain their original sample pins. Their new
  context guard dates from migration. Changed inputs trigger a new sweep.
  `AD_RESAMPLE='fence.lsrk work.lsrk' ./check.sh mutate`
  repeats only the named samples plus any that are stale. A changed
  result requires review before the ledger can match. The declaration-only
  module is hashed with each importer.
- `./check.sh bench` prints alternating optimized state_name samples and
  combined process peak memory. See [research](research.md) for limitations.

The 1,308 local K lines include 56 lines of shared record definitions.
They exclude vendors and scaffolding. The adapter has 2,530 lines,
including 633 Python lines with inline Rust and 1,897 Rust lines with
fragments. The unchanged origin-start adapter adds 1,152 Rust lines.
The oracle and drivers have 3,825 lines, including 938 Python, 1,349
Rust, 1,526 private K and 12 JavaScript, plus a four-line shell launcher.
Counts exclude tables, generated bindings, negative probes and original
Rust source. The installer modifies only a disposable copy. Original
tests and test support remain intact.
