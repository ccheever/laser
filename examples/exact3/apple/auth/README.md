# Apple sign-in in Laser K

Experimental replacement for exact-apple-auth. The interface below names
the owners. [Coverage](coverage.csv) records what has run.
The original Swift host and account controller remain callers. All K
names in the table have the prefix `aa_` unless qualified.

All seven rows reached rung 3 on macOS. Keychain and Security
are complete under the host-request rule. The sheet parser has a
size limit, so src/lib.rs is partial. See the [audit response](AUDIT-RESPONSE.md).
K
requests each native object creation, use and release. Rust holds
the native references for the duration of those requests. All four test
files stay unchanged. [Evidence](evidence.json) lists each test and
[research](research.md) describes the limits and measured costs.

| Public Rust item including reexports | K entry or representation | Ownership |
|---|---|---|
| Refusal (Callback, Url, Redirect, Space) | negative sheet results −1 through −4 | K chooses the first refusal |
| SheetEnd (Callback, Cancelled, Failed), answer | window, answer, codes 0 through 2 | K decides the result and writes the returned callback. Caller takes the published buffer. |
| sheet_scheme, exact_apple_auth_sheet_scheme | url_range, project, workspace, sheet | K validates borrowed UTF-8, callback (oa_url role 3) and authorization URL, counts decoded redirects and publishes a lowercase scheme only on success. Host borrows pointers for the call. |
| ITEM_NOT_FOUND, DUPLICATE_ITEM, INTERACTION_NOT_ALLOWED, MISSING_ENTITLEMENT | status constants | K classifies Security completions. Rust mirrors constants for patterns. |
| LEASE_FILE, FLIGHT_FILE, LEASE_MARK, lease_directory, flight_file (internal module) | text | K constructs namespace and file names. Caller owns returned strings. |
| Item {service, account}, SecOps::{copy, add, update, delete} | record requests with two borrowed names and optional bytes | K selects namespace, operation, retries and publication. Host owns the native store and each call's returned bytes. |
| Security and its SecOps implementation (Apple only) | security, sec_step, sec_success | K specifies dictionary entries, allocation and release order, framework operation, result access and publication. Host executes one request and supplies the completion. |
| refusal, read_answer | window, refusal, read, text | K maps status and UTF-8 failures and writes diagnostics. The error owns the message. |
| keep_readable_with (Unix) | protection | K supplies command and class and interprets errno. Host lends the descriptor and invokes fcntl. |
| KeychainBackend::for_app, in_directory, Debug | window, namespace, text | K checks the absolute HOME flag and names, derives paths and keys. Rust formats the Debug projection. Host retains immutable strings and the SecOps object. |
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
pointing to the pinned tools and reference. Use an absolute RUST_TREE
and writable cache and target directories outside the checkout. The
runner stages copies under `$CARGO_TARGET_DIR/apple_auth` (WORK in
the log), keeps compiled bindings there and compares regenerated Rust
answers with committed K calls. A successful run atomically writes
`$CARGO_TARGET_DIR/apple_auth/evidence.json`. The checked-in evidence
is a snapshot. No step rewrites the checkout. Use `./check.sh bench`
to print raw pairs without changing evidence.

## Host protocol

The operation modes and completion tags are private. Each invocation
borrows a fresh eight-word continuation. The hold loop passes raw device and
inode numbers, the result category and remaining nanoseconds. K selects
the next action, name and error text. A file or directory handle stays
in the host stack frame. A reopened attempt drops its previous anchor.
The only cross-operation mutable bit is the lease mark. K requests a
relaxed load and store on the per-backend atomic. No shared Rust map
indexes leases. File locks are the source of exclusion.

A record call has separate success and OSStatus fields, so even an
injected error with status zero is distinguishable from success. Modes
distinguish typed and credential operations, setting and deleting, and
writes with a caller permit. A refused permit consumes exactly one
callback and no write. K requests the lease identity again after the
permit and before an add or a retry. Only an absent read returns None.
The copy, add, update and delete requests go to the caller's SecOps.

Rust performs the ABI borrows, owns the returned String, Vec and PathBuf
carriers, maps tags to enums, projects Debug fields, joins path components,
holds the OS handles, invokes the platform calls, and drops native
references. It provides the public discriminants and pattern constants.
The Security bridge takes the reference's CF declarations, conversion
helpers and Drop verbatim (98 lines including comments). It appends the
two original private tests without editing them. The addition and update
attributes, data-protection choice and match limits come from K.

For Security the caller starts `aa_sec_step` at phase zero. Each returned
request becomes the next phase. The driver returns the result of
`aa_sec_success` on the saved OSStatus and the most recent data length.
Keep those completions through release. The OSStatus stays opaque to
Rust. Phases 1–4 and 7 create value, service, account, query and change
objects. Phases 5 and 6 release the names after the dictionary has
retained them. Phases 8–11 request exactly one platform call. Phases
12 and 13 obtain the data length and borrow nonempty bytes. Phases
14–17 release the result, change, query and value when present.
Terminal 20 publishes, 21 returns the original error. Request 18 and
terminal 22 support the original private test's query transfer. The
host never dereferences an empty result and keeps a guard for unwinding.

## Borrowed buffer limits

The host lends at most 65,537 bytes of a callback answer, record read
or app ID at once. On a nonfinal loan, `aa_window` uses one byte of
lookahead to keep a split UTF-8 scalar for the next call. K validates
every part and applies the leading-dot rule only at the start of the
app ID. The host publishes an answer only after K accepts all parts.
Record names and services lend up to 65 bytes. K rejects more than 64
before inspecting the alphabet. A diagnostic includes the full name.

K computes a u64 reservation for three fields plus the longest fixed
text. The host passes marker bytes 1, 2 and 3 to `aa_text`. The returned
bytes request a copy from the corresponding field or a literal byte.
No caller-controlled byte is treated as a request. Output capacity and
the positions in the source strings use host-sized integers.

The host lends the raw URL to K in parts. On the first pass
`aa_url_range` checks all UTF-8 and finds the outer trim boundaries
using u64 offsets. On the second pass `aa_project` copies the URL prefix,
redirect pairs and delimiters. It drops unrelated fields and the fragment
body. A 38-byte continuation keeps the phase and a pending encoded name.
The host treats it as opaque and appends only bytes K published.

The OAuth callback and retained URL still require contiguous u32 slices.
The two scratch loans
use 24 times the longer input plus 64, capped at u32::MAX when the
longer retained input exceeds 178,956,967 bytes. The sheet returns Space
if either retained input exceeds u32::MAX. No parity is claimed where
scratch is clamped or the Rust URL serializer overflows its own offsets. This limit does not apply to `answer`.

The full check compares the actual adapter to Rust at loan boundaries.
An optional stress test reuses a buffer to exercise K with more than
4 GiB of logical input. After the full run, from this directory, run

```sh
work="$CARGO_TARGET_DIR/apple_auth"
AA_BINDING="$work/abi/aa.rs" rustc --edition=2021 -O oracle/inputs/stream.rs -Lnative="$work" -lstatic=aa -o "$work/stream"
"$work/stream"
```

This tests cursor progression and per-loan results. It does not
allocate a contiguous 4 GiB Rust string.

## Verification and scope

Run `env -u RUST_TREE ./check.sh k` to verify and build the native
library and wasm32 module without a reference checkout. This writes
[`k-only.json`](oracle/k-only.json) in WORK. The release build has no
Rust source input. To assemble just the K
library, run the following from this directory with a writable TMPDIR.

```sh
python3 -B -c 'import sys;sys.path.insert(0,"oracle");import replay;print(replay.joined())' > "$TMPDIR/aa.lsrk"
"$LASER" build "$TMPDIR/aa.lsrk" --lean --release --emit-abi "$TMPDIR/abi" --static-lib "$TMPDIR/libaa.a"
```

The pinned Rust tree is required for the oracle and integrations. The
checker builds the original crate in a scratch workspace, compares the
generated vectors byte for byte and runs them through K. It also runs
the wasm32 replay in Node. A recording framework runs both the
original Security bodies and the new adapter on both platforms.
The original implementation supplies the expected traces. The typed
recording calls never enter an operating system Keychain. The test target uses unoptimized third-party
dependencies and no debug symbols. Its executable paths come from
Cargo JSON. The macOS run includes ignored Swift tests, with a file lock
around xcrun to serialize concurrent compiler requests. A Linux run
cannot qualify either Apple framework. The host tests use an in-process
double, a local test provider and the original nonprompting macOS probe.

For a changed K file only, run the separate sample with a fresh
TMPDIR, for example `python3 -B oracle/audit.py project`. The fast stage
runs just the selected file's tests and transitive K declarations.
The full replay runs only on survivors. The [new sample](oracle/project-results.tsv)
uses seed 1, 40 faults and two jobs. The [older samples](oracle/mutation-results.tsv)
keep their original pins. The [manifest](oracle/samples.json) records
the file hashes, including vectors, scripts, joined sources and providers.
The check verifies the active inputs and result digests. A different
compiler pin only receives historical credit.

The full replay rejects 62 named changes. The checker enumerates
runtime imports in the adapter. For each, the selected stock Rust
test must pass and both a skipped call and a replaced return after
the real call must fail. On a suite failure the checker compares the
passing and failing test names with stock and records both sets.
A shared provider is
copied byte for byte. The compiler input normalizes indentation and
includes only the configuration prefix needed from OAuth.

## Scaffolding

Local K accounts for 413 lines in six implementation files.
The Rust oracle has 691 lines for vectors, 245 for generated comparisons,
92 for adapter boundary tests, 52 for the optional stress test and 81
for the benchmark. The Rust adapter has 792 handwritten lines plus 98
reference lines for native interop. These exclude the unchanged tests,
generated Rust bindings and the five-line Cargo link script. Staging
and checks use 589 Python lines, 10 JavaScript lines, 12 shell lines
and 394 K lines of helpers and private probes. The 1,352 lines in
oracle/vectors.lsrk are generated calls. None count as ported source.
