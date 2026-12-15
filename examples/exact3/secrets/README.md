# exact-secrets in Laser K

Experimental interface at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The table defines the target boundary. See [coverage](coverage.csv) for which
parts have passed checks. K names below share the prefix `sec_`.
Text arrives as borrowed UTF-8 bytes. Presence is separate from length.
Indices are u32 and clocks and byte totals are u64. Callers publish only on
normal success. Discard unpublished output on a trap.

| Rust public surface including reexports | K counterpart or host boundary | State and release |
|---|---|---|
| SecretError {UnavailableBeforeFirstUnlock, InvalidName, Unavailable, Io, InvalidData, Busy, DurabilityUnknown}, prefix, Display, Error, From<io::Error> | error tags, prefix | K selects the class. Host holds OS messages and Rust trait objects. |
| check_name, check_app_name | name | K validates each borrow via grants. |
| TypedBackend {read_typed, write_typed} | read, write or file requests | One backend owns each namespace. |
| LeasedBackend {lease, try_lease, try_flight} | wait, flight | Store owns exclusion. Host holds locks and supplies time. |
| Flight, Flight::new, Debug | flight, release | Rust guard drops the hold once, including external holds. |
| CredentialLease {read_credential, write_credential, write_credential_if, confirm_durability} | read, write, permit, stage | Lease keeps the pin through cleanup. K separates preflight and commit around the host predicate. |
| LEASE_WAIT, wait_for_lease | wait | Host attempts first and sleeps for K's requested duration. |
| MemoryBackend {new, default, set_locked, Debug, TypedBackend} | Records, access | Separate locked bit under host mutex. K owns sorted keys and payloads. |
| OAuthMemoryStore {new, default, set_locked, Debug, TypedBackend, LeasedBackend} | Records, flight | Ordinary, credential and flight tables have distinct lifetimes. |
| ANDROID_SECRETS_STORE_PATH, verify_android_backup_exclusion | path, backup | K owns scanning and section state. Caller lends comment workspace. |
| LoggedFileBackend {new, clone, journal, oauth_store, TypedBackend} | file, stage, platform | Host holds journal, path and directory descriptors. K drives installation and cleanup. |
| OAuthFileStore {clone, TypedBackend, LeasedBackend} | attachment, prune, permit, stage | Clones share a host pin. Lease owns pending cleanup. Host executes descriptor operations. |
| desktop::SecretStoreError {Unavailable, InvalidKey, Corrupted, SymlinkRefused, Io}, Display, Error | desktop status | Host carries message or path. |
| desktop::SecretScope {app_id, drive_scope, app_group, canonical_target_name} | target | Host holds fields. K validates and writes the ordered target. |
| desktop::DesktopPlatform {WindowsCredentialManager, LinuxSecretService, AppleKeychain}, OsStoreProbe {Available, Locked, Absent} | route | Host supplies platform and current probe. |
| desktop::OsCredentialBackend {platform, probe, read_target, write_target} | route requests | Host supplies injected backend and owns its values. |
| desktop::FallbackJournalEvent {seq, event, target_hash} | journal | One event per installed update. Host appends and syncs. |
| desktop::JournaledFileFallback {open, read, write, read_journal} | slot, latest, journal | Host owns descriptor, lock and temporary file counter. K chooses the slot and checksum. |
| desktop::DesktopSecretStore {new, read_secret, write_secret, fallback_journal} | route, target, latest | Host retains scope and both handles. Only absent Linux service may use a configured fallback. |
| windows::WindowsCredentialBackend {new, TypedBackend} | Windows host | Platform interface including service string, wide buffers and CredFree stays native under PORTING.md. |

Rust retains derived comparison, hashing, debug, serde and lifetime traits
where needed for interoperation. The public modules are desktop (feature)
and windows (target). File types are exported at the crate root.

Run `./check.sh` in the lane for evidence and `./check.sh bench` for paired
samples. Workload **name classification** checks the same ordered name pairs
with both predicates per iteration. Alternate release implementations after
warmup, compare checksums and report raw elapsed times and memory. No timing gate.
