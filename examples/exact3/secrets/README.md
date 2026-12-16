# exact-secrets in Laser K

The exact Rust and compiler revisions and rustc version are recorded in [evidence](evidence.json).
Linux partial overlay, with Rust still responsible for host operations. See [coverage](coverage.csv) for which
parts have passed checks. K names below share the prefix `sec_`.
Text arrives as borrowed UTF-8 bytes. Presence is separate from length.
Indices are u32 and clocks and byte totals are u64. Callers publish only on
normal success. Discard unpublished output on a trap.

| Rust public surface including reexports | K counterpart or host boundary | State and release |
|---|---|---|
| SecretError {UnavailableBeforeFirstUnlock, InvalidName, Unavailable, Io, InvalidData, Busy, DurabilityUnknown}, prefix, Display, Error, From<io::Error> | prefix, display, invalid, io, reason | K classifies and formats errors. Rust lends OS messages. |
| check_name, check_app_name | name | K validates each borrow via grants. |
| TypedBackend {read_typed, write_typed} | SecRecords.read/write or store and stage | One backend owns each namespace. |
| LeasedBackend {lease, try_lease, try_flight} | poll, guard, wait, lease, flight | Store owns exclusion. Host holds locks and supplies time. |
| Flight, Flight::new, Debug | flight or exclusive SecRecords.write | Rust guard drops the hold once, including external holds. |
| CredentialLease {read_credential, write_credential, write_credential_if, confirm_durability} | SecRecords.read/write, permit, stage, pending | Lease keeps the pin through cleanup. K separates preflight and commit around the host predicate. |
| LEASE_WAIT, wait_for_lease | wait | Host attempts first and sleeps for K's requested duration. |
| MemoryBackend {new, default, set_locked, Debug, TypedBackend} | SecRecords, memory, access | Separate locked bit under host mutex. K owns sorted keys and payloads. |
| OAuthMemoryStore {new, default, set_locked, Debug, TypedBackend, LeasedBackend} | SecRecords.write with exclusive insertion | Ordinary, credential and flight tables have distinct lifetimes. |
| ANDROID_SECRETS_STORE_PATH, verify_android_backup_exclusion | path, backup | K owns scanning and section state. K allocates the comment workspace. |
| LoggedFileBackend {new, clone, journal, oauth_store, TypedBackend} | log, named, entry, missing, temp, store, stage, ancestry, SecTrail, flush, platform | Host holds journal, path and directory descriptors. K drives installation and cleanup. |
| OAuthFileStore {clone, TypedBackend, LeasedBackend} | lease, binding, attachment, recheck, prune, flight_name, flight, permit, SecHeld, stage, recover, inspect, scope | Clones share a host pin. SecHeld retains the marker and retry flag. Host executes descriptor operations. |
| desktop::SecretStoreError {Unavailable, InvalidKey, Corrupted, SymlinkRefused, Io}, Display, Error | route, target and slot statuses | Host carries message or path. |
| desktop::SecretScope {app_id, drive_scope, app_group, canonical_target_name} | target | Host holds fields. K validates and writes the ordered target. |
| desktop::DesktopPlatform {WindowsCredentialManager, LinuxSecretService, AppleKeychain}, OsStoreProbe {Available, Locked, Absent} | route | Host supplies platform and current probe. |
| desktop::OsCredentialBackend {platform, probe, read_target, write_target} | route requests | Host supplies injected backend and owns its values. |
| desktop::FallbackJournalEvent {seq, event, target_hash} | journal | One event per installed update. Host appends and syncs. |
| desktop::JournaledFileFallback {open, read, write, read_journal} | open_read, slot_size, slot, slot_text, latest, commit, journal, line, next | Host owns descriptor, lock and temporary file counter. K selects the slot and drives replacement, cleanup and audit. |
| desktop::DesktopSecretStore {new, read_secret, write_secret, fallback_journal} | route, target, latest | Host retains scope and both handles. Only absent Linux service may use a configured fallback. |
| windows::WindowsCredentialBackend {new, TypedBackend} | Windows host | Platform interface including service string, wide buffers and CredFree stays native under PORTING.md. |

Rust retains derived comparison, hashing, debug, serde and lifetime traits
where needed for interoperation. The public modules are desktop (feature)
and windows (target). File types are exported at the crate root.

## Rebuild

Source the port environment. Set RUST_TREE to the pinned Exact3 workspace
when it is outside the usual sibling checkout. The runner uses LASER,
LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR.
Run `./check.sh` here and then `./check.sh bench` separately. The latter
leaves evidence.json unchanged. Both require offline Cargo dependencies,
clang, rust-lld or a compatible Wasm linker, Python 3 and Node.

The check builds one portable source join and native SecRecords, SecHeld and SecTrail owners.
It compares fresh Rust outputs to committed vectors, runs optimized
native, sanitized native and Pilot, exercises Wasm under Node, and
compares unmodified test inventories for the crate and local-auth.
On Unix the file vectors come from a test module appended to a temporary
copy of the pinned Rust source. It uses the file constructor that the
upstream Unix tests use. The public constructor has a separate contract
probe for the Apple refusal and Linux success. On macOS the runner uses
Apple clang for native test links and the selected LLVM for Wasm.
This lane has exercised Linux only.

The release ABI comparison uses a fixed seed and a million iterations
of the generators in oracle/generated.rs. The Rust oracle uses public
calls, standard path and integer rules, the original event type and an
exact copy of the private Rust slot definition and hash implementation.
Only the oracle gets this private code. See [research](research.md)
for the distinction between public results and private ordering tests.

For efficiency, oracle/batch.py builds independent mutations together.
It copies the changed implementation and all transitive callers, giving
each copy a unique prefix. Vector inputs and expected values stay intact.
Each fault needs a failing test under its own prefix. An unexpected
failure in a baseline test fails the batch. Separately, oracle/adapter/bindings.tsv names the required calls and
a different possible successful answer for each. Each binding needs
a trace, a failing test when the call is skipped, and a failing test
when its successful result changes. The check injects two faulty
versions of the actual file entry adapter to exercise both guards.
In addition, every binding has separately compiled callers that
consume the answer, omit the call or discard its successful result.
The fixture projections include private action tags. The check also
validates the pinned hashes in oracle/sweeps before using recorded
mutation results. The .order files list the K inputs in join order.

## Ownership

Each SecRecords session owns sorted rows and bytes until drop. Rust
moves sessions exclusively under a mutex. K reserves before publication,
compacts after deletion and rolls back an unpublished tail on failed
growth. The host stores a lock bit required by the layout test and
executes the clock and mutex requests. K orders release around a
reentrant permit and reacquisition before a write. A native path key
is an opaque byte sequence. Temporary ancestor sets belong to one call.

A SecTrail session keeps ordered link and detour records and the
path bytes they reference. The replay walk compares identities and
normalized native components online. The first mismatch persists until
the walk finishes. A separate session holds selected directory entries
during pruning. SecHeld retains the attachment bytes and pending unlink
state between callbacks. The host supplies the OS observations.
Inspection uses K for the metadata timestamp, marker comparisons,
history checks, name selection and repair requests.

K owns both temporary slot arenas and calculates the required output
capacity using actual escape lengths. K formats publication paths
and validation errors and selects complete journal lines. Rust supplies
the output buffer. K sorts offsets, keeps the
last occurrence of each key and computes the checksum. Unknown JSON
fields use the unchanged base 007 reader.
On stack exhaustion K retries using a local arena bounded by input size.
Rust keeps descriptors and guards alive across each request loop.
The adapter still has host-specific decisions and public serde traits.
[Coverage](coverage.csv) and [blockers](BLOCKERS.md) describe the limits.

The name classification benchmark alternates the two release builds
after warmup. It compares the acceptance bits of both predicates on
80,000 names per sample. It records eight raw pairs and process peak
RSS. Rust constructs errors while K returns status codes.

## Scaffolding

Physical line counts exclude generated bindings, manifests and locks.
None count as ported Rust.

| Component | Lines |
|---|---:|
| Rust emitters, generators and probes | 1,582 |
| Rust benchmark | 61 |
| Rust adapter fragments | 1,123 |
| Python overlay, observation and controls | 441 |
| Binding inventory and control fixtures including headers | 134 |
| Python runner, oracle helpers and mutation scripts | 571 |
| Wasm runner and shell entry | 43 |
| Generated replay vectors | 1,211 |
| Additional K cases | 508 |
| Limit reproducers | 43 |
