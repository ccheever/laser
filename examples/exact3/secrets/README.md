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
| ANDROID_SECRETS_STORE_PATH, verify_android_backup_exclusion | path, backup | K owns scanning and section state. Caller lends comment workspace. |
| LoggedFileBackend {new, clone, journal, oauth_store, TypedBackend} | log, named, entry, missing, temp, store, stage, ancestry, flush, platform | Host holds journal, path and directory descriptors. K drives installation and cleanup. |
| OAuthFileStore {clone, TypedBackend, LeasedBackend} | lease, binding, attachment, recheck, prune, flight_name, flight, permit, pending, stage, recover, scope | Clones share a host pin. Lease owns pending cleanup. Host executes descriptor operations. |
| desktop::SecretStoreError {Unavailable, InvalidKey, Corrupted, SymlinkRefused, Io}, Display, Error | route, target and slot statuses | Host carries message or path. |
| desktop::SecretScope {app_id, drive_scope, app_group, canonical_target_name} | target | Host holds fields. K validates and writes the ordered target. |
| desktop::DesktopPlatform {WindowsCredentialManager, LinuxSecretService, AppleKeychain}, OsStoreProbe {Available, Locked, Absent} | route | Host supplies platform and current probe. |
| desktop::OsCredentialBackend {platform, probe, read_target, write_target} | route requests | Host supplies injected backend and owns its values. |
| desktop::FallbackJournalEvent {seq, event, target_hash} | journal | One event per installed update. Host appends and syncs. |
| desktop::JournaledFileFallback {open, read, write, read_journal} | open_read, slot, latest, commit, journal, next | Host owns descriptor, lock and temporary file counter. K selects the slot and drives replacement, cleanup and audit. |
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

The check builds one portable source join and a native SecRecords owner.
It compares fresh Rust outputs to committed vectors, runs optimized
native, sanitized native and Pilot, exercises Wasm under Node, and
compares unmodified test inventories for the crate and local-auth.
On Apple the public OAuth constructor refuses a file store. The runner
records the skipped generation of that Linux group and still runs the
committed K replay. Only Linux has been exercised here.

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
failure in a baseline test fails the batch. Separately, observe.py logs
binding calls in the scratch integration build. For each adapter binding
it reruns a calling test with an early error in place of the K call and
requires both a skip marker and a failed assertion or test panic.

## Ownership

Each SecRecords session owns sorted rows and bytes until drop. Rust
moves sessions exclusively under a mutex. K reserves before publication,
compacts after deletion and rolls back an unpublished tail on failed
growth. The host stores a lock bit required by the layout test and
executes the clock and mutex requests. K orders release around a
reentrant permit and reacquisition before a write. A native path key
is an opaque byte sequence. Temporary ancestor sets belong to one call.

K builds the slot map in caller workspace, sorts offsets and computes
the checksum. Unknown JSON fields use the unchanged base 006 reader.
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
| Rust vector emitters, generator and additional probes | 1,377 |
| Rust paired benchmark | 61 |
| Rust adapter modules and fragments | 989 |
| Overlay and skip instrumentation | 178 + 77 |
| Python runner, mutation batch and kmutate commands | 244 + 61 + 27 + 37 |
| Wasm runner and shell entry | 11 + 23 |
| Generated replay vectors | 978 |
| Private K cases and separate limit reproducer | 221 + 6 |
