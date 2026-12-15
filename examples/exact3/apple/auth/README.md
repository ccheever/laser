# Apple sign-in in Laser K

Experimental replacement for exact-apple-auth. The interface below names
the intended owners. [Coverage](coverage.csv) records what has run.
The original Swift host and account controller remain callers. All K
names in the table have the prefix `aa_` unless qualified.

| Public Rust item including reexports | K entry or representation | Ownership |
|---|---|---|
| Refusal (Callback, Url, Redirect, Space) | negative sheet results −1 through −4 | K chooses the first refusal |
| SheetEnd (Callback, Cancelled, Failed), answer | answer, codes 0 through 2 | K decides the result and writes the returned callback. Caller takes the published buffer. |
| sheet_scheme, exact_apple_auth_sheet_scheme | sheet | K validates borrowed UTF-8, callback and authorization URL, counts decoded redirects and publishes a lowercase scheme only on success. Host borrows pointers for the call. |
| ITEM_NOT_FOUND, DUPLICATE_ITEM, INTERACTION_NOT_ALLOWED, MISSING_ENTITLEMENT | status constants | K classifies Security completions. Rust mirrors constants for patterns. |
| LEASE_FILE, FLIGHT_FILE, LEASE_MARK, lease_directory, flight_file (internal module) | text | K constructs namespace and file names. Caller owns returned strings. |
| Item {service, account}, SecOps::{copy, add, update, delete} | record requests with two borrowed names and optional bytes | K selects namespace, operation, retries and publication. Host owns the native store and each call's returned bytes. |
| Security and its SecOps implementation (Apple only) | security | K specifies dictionary entries and result interpretation. Host holds and releases Core Foundation references and performs framework calls. |
| refusal, read_answer | refusal, read, text | K maps status and UTF-8 failures and writes diagnostics. The error owns the message. |
| keep_readable_with (Unix) | protection | K supplies command and class and interprets errno. Host lends the descriptor and invokes fcntl. |
| KeychainBackend::for_app, in_directory, Debug | namespace, text | K checks HOME and names, derives paths, keys and visible fields. Host retains immutable strings and the SecOps object. |
| KeychainBackend::lease_path, flight_path | text, stored lease path | Store owns the lease name for its lifetime. Caller takes the flight path. |
| TypedBackend::{read_typed, write_typed} | record_step | K validates the name and sequences reads, updates, adds and deletes. |
| LeasedBackend::{lease, try_lease, try_flight} | hold | K owns retry progress, protection, identity comparisons, probe order and the mark decision. OS owns exclusion. Host provides atomic storage, clocks and file handles. |
| CredentialLease::{read_credential, write_credential, write_credential_if, confirm_durability} | record_step | K checks the held identity before the permit and each mutation. Lease or flight guard takes the locked descriptor and closes it on drop. |

Byte slices use u32 lengths, with u64 byte totals and clock intervals.
Each outstanding request receives one completion. A trap discards
unpublished work and leaves the charge unknown. A successful OS mutation
is durable and cannot be rolled back by discarding the response.

## Measurement plan

Measure a batch of sheet ends, including success, cancellation, failure
and an empty callback. Alternate optimized implementations in paired runs,
check the same outputs and report elapsed time and allocation counts.
Keep a repeated Rust control. This microbenchmark cannot establish
end-to-end performance.

## Reproduction

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN and RUST_TREE
pointing to the pinned tools and reference. When working in the lane,
source its environment first and the driver defaults to the lane's
disposable Rust copy. The runner stages copies in
`$CARGO_TARGET_DIR/apple_auth` (called WORK in evidence), keeps compiled
bindings there and compares regenerated Rust answers with committed K
calls. `./check.sh bench` prints raw pairs without changing evidence.
