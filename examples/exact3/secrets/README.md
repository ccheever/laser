# exact-secrets in Laser K

Experimental interface at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Linux partial overlay, with Rust still responsible for host operations. See [coverage](coverage.csv) for which
parts have passed checks. K names below share the prefix `sec_`.
Text arrives as borrowed UTF-8 bytes. Presence is separate from length.
Indices are u32 and clocks and byte totals are u64. Callers publish only on
normal success. Discard unpublished output on a trap.

| Rust public surface including reexports | K counterpart or host boundary | State and release |
|---|---|---|
| SecretError {UnavailableBeforeFirstUnlock, InvalidName, Unavailable, Io, InvalidData, Busy, DurabilityUnknown}, prefix, Display, Error, From<io::Error> | prefix, display, invalid | K formats errors and chooses prefixes. Rust maps OS errors and holds messages. |
| check_name, check_app_name | name | K validates each borrow via grants. |
| TypedBackend {read_typed, write_typed} | SecRecords.read/write or store and stage | One backend owns each namespace. |
| LeasedBackend {lease, try_lease, try_flight} | wait, lease, flight | Store owns exclusion. Host holds locks and supplies time. |
| Flight, Flight::new, Debug | flight or exclusive SecRecords.write | Rust guard drops the hold once, including external holds. |
| CredentialLease {read_credential, write_credential, write_credential_if, confirm_durability} | SecRecords.read/write, permit, stage, pending | Lease keeps the pin through cleanup. K separates preflight and commit around the host predicate. |
| LEASE_WAIT, wait_for_lease | wait | Host attempts first and sleeps for K's requested duration. |
| MemoryBackend {new, default, set_locked, Debug, TypedBackend} | SecRecords, access | Separate locked bit under host mutex. K owns sorted keys and payloads. |
| OAuthMemoryStore {new, default, set_locked, Debug, TypedBackend, LeasedBackend} | SecRecords.write with exclusive insertion | Ordinary, credential and flight tables have distinct lifetimes. |
| ANDROID_SECRETS_STORE_PATH, verify_android_backup_exclusion | path, backup | K owns scanning and section state. Caller lends comment workspace. |
| LoggedFileBackend {new, clone, journal, oauth_store, TypedBackend} | log, named, store, stage, ancestry, flush, platform | Host holds journal, path and directory descriptors. K drives installation and cleanup. |
| OAuthFileStore {clone, TypedBackend, LeasedBackend} | lease, binding, attachment, prune, flight_name, flight, permit, pending, stage | Clones share a host pin. Lease owns pending cleanup. Host executes descriptor operations. |
| desktop::SecretStoreError {Unavailable, InvalidKey, Corrupted, SymlinkRefused, Io}, Display, Error | route, target and slot statuses | Host carries message or path. |
| desktop::SecretScope {app_id, drive_scope, app_group, canonical_target_name} | target | Host holds fields. K validates and writes the ordered target. |
| desktop::DesktopPlatform {WindowsCredentialManager, LinuxSecretService, AppleKeychain}, OsStoreProbe {Available, Locked, Absent} | route | Host supplies platform and current probe. |
| desktop::OsCredentialBackend {platform, probe, read_target, write_target} | route requests | Host supplies injected backend and owns its values. |
| desktop::FallbackJournalEvent {seq, event, target_hash} | journal | One event per installed update. Host appends and syncs. |
| desktop::JournaledFileFallback {open, read, write, read_journal} | slot, latest, commit, journal, next | Host owns descriptor, lock and temporary file counter. K selects the slot and drives replacement, cleanup and audit. |
| desktop::DesktopSecretStore {new, read_secret, write_secret, fallback_journal} | route, target, latest | Host retains scope and both handles. Only absent Linux service may use a configured fallback. |
| windows::WindowsCredentialBackend {new, TypedBackend} | Windows host | Platform interface including service string, wide buffers and CredFree stays native under PORTING.md. |

Rust retains derived comparison, hashing, debug, serde and lifetime traits
where needed for interoperation. The public modules are desktop (feature)
and windows (target). File types are exported at the crate root.

Run `./check.sh` in the lane for evidence and `./check.sh bench` for paired
samples. Workload **name classification** checks the same ordered name pairs
with both predicates per iteration. Alternate release implementations after
warmup, compare checksums and report raw elapsed times and memory. No timing gate.

## Build and ownership

Run in this lane on x86_64 Linux with its pinned toolchain and offline
Cargo cache. The script sources lane-env.sh. The default invocation
regenerates vectors and compares them byte for byte, verifies Lean,
tests the three builds, rejects mutations, runs portable Wasm under
Node, checks the Rust Wasm target and compares named Cargo tests. Two
known compiler failures are checked separately and kept in evidence.
The bench invocation leaves evidence.json alone.

The fixed source order in oracle/run.py builds two libraries in scratch.
The portable library borrows validated strings and caller-owned buffers.
Raw Unix path keys are bytes. The native SecRecords owner joins types,
memory and owner. Each generated session owns its arenas until drop.
The adapter transfers sessions exclusively and serializes shared calls
with Rust mutexes. Temporary ancestor sets are local to one call.
K reserves, shifts and publishes sorted records. Removal compacts live
bytes. No claim of erasing freed bytes is made.

The adapter in oracle/adapter/overlay.py inserts Rust modules and function
body fragments into a scratch workspace. See [coverage](coverage.csv)
for retained Rust decisions in each file. The Cargo run uses unchanged
tests. The K replays cover a subset of their observations. See
[research](research.md) and [blockers](BLOCKERS.md) before interpreting
the integration results.

## Scaffolding

Physical line counts exclude generated bindings, manifests and locks.
None count as ported Rust.

| Component | Lines |
|---|---:|
| Rust oracle including main, emitters and publication probe | 884 |
| Rust paired benchmark | 46 |
| Rust adapter modules and fragments | 777 |
| Adapter overlay.py including scratch build script | 154 |
| Runner run.py, wasm.js and check.sh | 175 + 11 + 9 |
| Generated replay vectors | 973 |
| Private K cases and separate limit reproducer | 103 + 6 |
