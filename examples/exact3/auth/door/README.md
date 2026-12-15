# The Exact3 account door in Laser K

This experimental port replaces the account record and header bodies. Seven
other source modules run a mixture of K and Rust. The original Rust library
root reexports that surface. [Coverage](coverage.csv) gives file-level scope.
The entire crate has **not** reached rung 3.

## Interface and ownership

Names below omit the K prefix `ad_`. A dash indicates that the item still
lives in Rust. The adapter lends opaque objects, fixed-size state arrays
and byte buffers. K alone updates the reservation, attempt, flight, header
and file continuations. Door IDs cross as two u64 words, lengths and indexes
as u32, counts of bytes on disk as u64. A refused operation publishes only
its refusal. Unpublished output is discarded on a trap.

| Rust public item | K counterpart | State and remaining host work |
|---|---|---|
| state_name, account_value, outcome_value | state_name, record | K writes the ordered Value or first field error. Rust lends plan fields and converts the resulting wire value. Four OnceLock loans give the Rust label its static lifetime. |
| AccountEngine, Opener, Directories | product, startup | Rust retains the engine, factory closures and typed directory. |
| DoorConfig (auth, envelope, read, base, grants, url, silent) | — | Rust owns the configuration and decoder. |
| DoorCapability (door_id, generation, login, engine, credentialed) | live, credentialed | Rust stores the engine handle and stamped identity. K checks all identity words. Clones share an atomic resend state. |
| Phase (Outside, Starting, Inside, Closing, Failed) | phase | K hides retry as starting. Rust retains the typed stage. |
| AccountDoor::open, open_in | startup, open, enter | K orders decode, admission, controller creation, randomness and initial load. Rust supplies the directory, controller and initial object graph. |
| AccountDoor::snapshot, id, generation | — | Rust lends the controller snapshot and identity and reads the atomic generation. |
| AccountDoor::phase, partition, engine, refusal, failure, ended | phase, partition | K decides partition visibility. Rust lends stage payloads, status, failure and last close result. |
| AccountDoor::settled, read_landed, deadline, retry_unlock | settled, landed, deadline, retry_ms, moving | Host keeps Instant values, calls the controller on unlock and clears a refused start. |
| AccountDoor::pump, take_calls, deliver, Drop | pump, take, deliver, live, source, follow, moving, leave, advance, refused, release | K orders the pump, start and close transitions. The vendored origin-start K drives writer startup and close. Rust retains queues, calls engines and publishes the generation. Drop releases the reservation. |
| AccountDoor kept file storage | kept_path, temporary, kept_io | K requests file operations and orders collision retries, synchronization and cleanup. Rust lends file handles and OS results. Non-Unix paths use the Rust directory API. |
| Fence::new, passed, holding | passed, fence, publish | Rust holds the atomic generation, revision and closure. K authorizes one callback and decides publication. |
| Engine(AccountEngine), Collection | — | Rust forwards opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies and unshown_refusals. |
| Fenced::new, Door, AsyncClose | passed | Rust retains the writer and forwards post, close, pumped, detach_on_drop, worker_ended and begin_close. |
| FencedDirectory::new, StoreDirectory | fence, publish | Rust checks before open, open_next, open_next_when and destroy. It wraps and closes handles. |
| FencedStore, Store | fence, publish | Rust holds the lease on commit and forwards opened_durable, get, get_many, range, maintain and space. |
| fill | next_header, capacity, fill, header_error | K drives list order, growth, grant and read requests and aborts on first refusal. Rust supplies memory, invokes closures and converts typed responses. |
| Product (session, viewport, platform, draw, row_pairs), opener | product | K orders platform creation, opening and row-pair configuration. Rust retains factories and creates the engine and live draw closure. |
| AccountDoor::launch, launch_in | startup, product | Rust supplies the selected opener to open or open_in. |
| RefreshTicket, RefreshWork::ticket, refresh_with, Refreshing::result | issue, claim, finish, rotation | K stores one outstanding ticket. Rust retains the typed worker, completion and weak liveness handle. |
| AccountDoor::take_refresh, refreshed, cancel, parked_visits | claim, land, cancel, sort, parked, advance_refresh | K owns ticket consumption, cancellation and retry decisions. Rust stores queued payloads, delays, debug counters and executes atomic updates. |
| Unheld (Moved, Busy, Unreadable), Committed::holding | hold | K compares observed and expected revisions. Rust acquires and releases the lease across the call. |
| SharedStore::new, backend, committed, TypedBackend, LeasedBackend | reserve, release, admits, hold, rotation, unstored | K changes the reservation and orders pending commits. Rust owns the backend, locks and pending completion vector and forwards read_typed, write_typed, lease, try_lease and try_flight. |
| SignInTicket, SignInStep (Authorize, Exchange), SignInWork::ticket, step, exchange_with, Exchanged::result | attempt, awaiting, exchange | K owns sequence, active generation, nonce and phase. Rust retains URLs, forms, clock, endpoint and typed completion. |
| AccountDoor::take_sign_in, authorized, exchanged, attempt | begin, attempt, awaiting, answer, try_exchange, settle_attempt | Rust retains callback and unread answer slots, invokes the controller and releases the typed step. |
| DoorWork::capability, method, url, target, body, forced, header_names | credentialed, bearer | K classifies the headers. Views borrow the Rust work payload. |
| Outgoing (method, url, headers, body) | — | Carrier borrows the host request only during handoff. |
| AccountDoor::take_work, dispatch | take, dispatch, read_error, fill_failure, handoff, scrubbed | K gates, delays, parks or refuses. Rust retains delayed work, grant names and readers and holds the lease while invoking the carrier. |

## Checks

From this directory run `./check.sh` with the pinned `LASER`,
`LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN`,
`K_PIN`, `EXACT3_PIN` and `RUST_TREE` pointing to the reference root.
The lane environment also supplies a default Rust tree. Python 3, Node,
Cargo and the offline registry are required. The driver writes only the
evidence and per-test call tables here. It rebuilds an overlay under
`CARGO_TARGET_DIR/auth_door`. Run modes sequentially.

- `./check.sh build` joins the vendored K and builds the verified ABI and
  library without reading the Rust source tree.
- The default compares fresh Rust output with the committed vectors,
  runs Laser's three test builds and fixed mutations, runs wasm32, checks
  three million generated comparisons and runs both unmodified test suites
  plus the vectors through the linked overlay. Exit 1 is expected only for
  fault variants, which must report failing tests. The trace tables record
  completed K calls by test thread. A dash means none was recorded.
- `./check.sh mutate` runs the separate kmutate sample on every implementation
  file. It checks the source hashes, results and reviewed equivalent changes.
- `./check.sh bench` prints alternating optimized state_name samples and
  combined process peak memory. See [research](research.md) for limitations.

The 690 implementation lines exclude all vendored code and scaffolding.
The local adapter is 763 lines (481 Python including inline Rust and 282
Rust including two fragments). The unchanged origin-start adapter adds
1,096 Rust lines.
The oracle and drivers are 1,430 lines (419 Python, 576 Rust including the
34-line benchmark, 423 private K tests and helpers, 12 JavaScript), plus a
four-line shell launcher. Tables, generated bindings and the Rust reference
are excluded from those counts. The adapter patches a disposable copy of
the pinned crate. The remaining Rust bodies are listed above.
