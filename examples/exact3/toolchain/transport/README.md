# Toolchain transport

This group owns fetch.rs, fetch_tests.rs, http.rs and release.rs.
The frozen interface is in ../PLAN.md. Run ./check.sh with the root
check's environment. No external service is used by the differential
harness. The crate suite exercises its own local HTTP fixtures.

## Wire and response contracts

Object name selectors 0 through 6 produce the head, commit basename,
blob basename, trust path, catalog path, commits path and checked archive
basename. Zero means refusal. Other results are the required size in
bytes. A short destination is private and must be discarded. The URL
writer strips trailing slashes before adding one separator. URL
validation imports vendor/trust/origin.lsrk unchanged as trust_origin.

Start xtc_http_step with a zeroed eight-word job and action 0. Pass the
same status and limit until completion. Action 1 supplies the pending
ticket, classification and count. Action 2 cancels an unissued request.
Op 1 advances the header iterator, with class 0 for a value and 1 for
the end. Op 2 reads at the offset in word 5 into at most word 6 bytes.
Return 0 for a successful read, 1 for interrupted, 2 for timed out or
would block, 3 for invalid data, 4 for another read error and 5 for an
embedded library error. At terminal op 0 word 2 is 0 for a complete
body, 1 for a confirmed miss, 2 through 10 for a refusal and 99 for
cancellation. Op 255 rejects malformed calls. Drop body storage on
every terminal path except success. K examines all lengths and does
not accept a partial body.

## Evidence boundary

876 fixed comparisons and a private protocol suite run in the native
optimized, native sanitizer, Pilot and Wasm builds. The generated check
runs a million cases each for labels, URLs, timeout settings, two
release hex decoders, commit names, HTTP response headers, release heads, commit records, PEM bundles, remaining time and Unix root paths.
The two bins for root paths represent absolute and working-directory
routes. Both are successful path projections. The
Rust harness borrows the original private decoder, timeout expression
and status, length and successful read branches. The header and byte
source are modeled. The five request paths come from fetch_tests.rs.
The live crate suite and its runtime call audit are separate checks.
The group ledger names the decisions still implemented by Rust.

## Local release objects

Use source 1 for an initial trust root with at least path.len destination
bytes. K requests the current directory (8) or filesystem root (9).
Source 2 needs seven destination bytes for the commits directory (10).
Word 3 gives the resulting byte count and word 4 the read limit. Supply
the retained result as status 0 or 1. The Unix path stays raw throughout.

With source 0 the nine-word read job borrows its parent directory and owns the
returned file. Requests 1 and 2 ask storage for an absolute regular
file or a confined relative one. Supply the observed size with the
open result. Request 3 starts an empty destination. Request 4 reads
at word 4 for at most word 7 bytes. Retry an interrupted read with
the same offset. Request 5 observes the count except for signing keys.
Request 6 checks the held file size and request 7 drops the handle.
The terminal publication flag in word 8 stays zero until close has
completed. Cancellation before a close still requires that close.
The host retains OS errors and the public Vec backing. The differential
checks absolute and relative regular files, empty and multi-chunk
objects, exact and bounded sizes and the full refusal text.

## Signed heads

Pass the encoded head, public key, two byte loans of input length
and input length plus 80, and twelve u64 words to xtc_release_verify_head.
On result zero, the first two words are sequence and signed_at. The
following offset and length pairs index target, commit, record_sha256,
core_sha256 and signature in the first loan. Discard both loans on
failure. Result 1 means malformed or invalid data, 2 means a bad
signature, 3 means an unsupported signed target and 255 means an
undersized loan. Preserve this order when several conditions fail.

The decoder uses the base pull parser for both object and sequence
forms. The canonical message and decoded signature go to the K trust
verifier. Ring signs deterministic test fixtures in the oracle. Only
the Rust reference verifies them with ring. The K replay compares
all published fields on success and distinguishes each refusal class.
Native comparisons also check the exact code, text and remedy.

## Commit records

Give xtc_release_parse_record an input, expected commit, optional
target, two input-sized byte loans and 70 u64 words. On success the
first four offset and length pairs name commit, tree, version and
target in the second byte loan. Word 8 indicates the presence of
tree and version with bits 0 and 1. Word 9 counts bytes used. Each
five-word row after that holds the name and hash spans and the byte
count. Row zero is core, rows 1 through 11 use the API component
ordinals. An empty name in a non-core row means an absent part.
Release all loans after projecting the public record or on refusal.

Top-level extra values pass through a strict JSON traversal because
the core archive is flattened. Within a part, ignored fields use the
base IgnoredAny scanner. A duplicate part name replaces the previous
entry before hash and byte bounds are checked. Every occurrence still
has to deserialize. With an 82-word output loan, word 70 counts effective parts, followed by
their five-word row offsets in lexical name order. The adapter borrows
these rows across archive callbacks. Only parts_map copies out a map.
The separately callable serde trait still uses the original Rust fields.

## Worker and HTTP deadlines

Run xtc_transport_step with 25 zero words, a one-byte mode, an empty
byte loan and eight completion words. Mode zero is a local worker,
1 and 2 request required and optional remote objects, and 3 samples
time. Actions 0, 1 and 2 start, resume and cancel. Request op 21
samples the clock, 24 starts or waits for a worker, 25 requests the
GET and 27 writes the work observation. Word 6 distinguishes these
five effects in order, numbered from one. Return the ticket in word
0, effect status in word 2 and the worker generation in word 3.
The sender carries the receiver's generation through the channel.
Words 23 and 24 retain the directory-read ticket and resolution state.
A stale result cannot change progress or retire the receiver.

Input 4 followed by the remote, loopback and development flags uses
eight private words to bind, inspect or release an origin. Directory
leases live with the actual owner and worker clones. The receiver
generation governs delivery separately. Input 5 followed by raw Unix
bytes writes the source spelling to the supplied loan.

On completion, words 10 through 12 hold status, charged completions
and publication. Word 15 holds the first refusal. Timeout (8) wins
over even a delivered worker error. HTTP failure (10) returns
immediately. Tags 16 and 17 mean spawn failure and disconnect.
Cancellation drops the receiver. The detached worker owns its
cloned handle until the read ends.

The 37 deadline traces run methods extracted from fetch.rs against
scripted clock, spawn, wait and HTTP effects. Native comparisons check
both event order and refusals. K replay checks each requested operation,
ticket and terminal tag. The workspace tests use real host effects.

## Staging and replacement

Use eight zeroed words for xtc_release_stage. Words 6 and 7 store
the temporary handle generation and role. Echo word 6 in reply word 3. Mode false creates
a temporary file in the supplied directory, writes the suffix starting
at word 4, applies the supplied permissions and syncs the handle. Those
requests are 1 through 4. For write completions use status 2 for
interruption and word 2 for bytes transferred on success. Status 1
is a host error. Op 5 drops an unpublished temporary file and op 6
syncs a borrowed directory after replacement in mode true. Tag 6
reports uncertain durability, 7 a zero write, 1 the retained host
error and 99 cancellation. On successful staging word 5 transfers the
file. The host supplies the tempfile library's unique-name operation.

The live Unix oracle checks bytes, mode and drop cleanup. Failed
creation includes a random six-character suffix in each error. The
harness checks the suffix grammar and compares the full stable
prefix, code and remedy. A live socket supplies the failed sync.
The harness also injects errno 9 and 22 into the original Rust
sync_after_replace body and the K effect adapter on every host. The
socket must match one of these rows exactly. Both rows replay in K.

## Archive verification

xtc_release_archives_step receives the API usage ordinal or 7 for all
archives. It borrows the core and up to eleven sorted public part
rows. Start with fourteen zeroed words. Word 3 selects a row, word 4 a
pin to compare. Op 1 reads a part name. Before a selected fetch,
op 7 borrows its hash and size. Words 8 through 13 retain the size,
transfer phase, hash, bytes and file IDs and validity of the pin.
Ops 2 and 3 invoke the fetch
and unpack callbacks. Op 4 requests manifest commit, component and
part count. Op 5 compares the key, digest and size of the next pair.
The K commit table and the foreign BTreeMap iterator both use ascending
UTF-8 byte order. After an equal count, equality of every pair proves
the same membership as a lookup for every key.
Only op 6 transfers bytes and extracted files to the accept callback.
Completion tag 1 names a fetch or unpack error with the archive hash,
2 is a manifest mismatch and 3 preserves the accept callback's full
error. Terminal success is tag zero. Canceling drops held outputs.

The oracle extracts the pinned selection and manifest methods. The
fixtures mock fetch, unpack and accept, including errors from each.
The native comparison checks the actual callback sequence and all
refusal fields. Replay also validates every requested pin index.
The archive group supplies unpacking in the integrated workspace. Both builds borrow the membership predicate in archive/parts.lsrk.

## Origin and object routing

The driver asks K whether to open a located origin or a local
directory. Storage owns the spelling and local-origin policy. The
OS supplies the path as UTF-8 when possible. K selects the exact
development CA bundle variable first, then the curl compatibility
variable. An empty value still wins. A disabled policy reads neither.

xtc_transport_route takes the object ordinal from the wire table, a
remote flag, an optional size, a seven-byte label loan and an initially
zero twelve-word job. Word 11 publishes the progress label length.
xtc_transport_ca writes the environment key after a one-byte length in
a 26-byte loan. The Rust caller performs one lookup per requested key.
Requests 1 through 4 select local head, optional confined metadata,
record and blob reads. Requests 5 and 6 call required and optional
downloads. Words 3 through 6 select byte limit, missing and bounds
diagnostics and exact-size checking. Reply with the ticket, status
and returned length. Status 0 means bytes, 1 a retained failure and
2 a confirmed optional miss. Tag 2 on completion refuses an archive
of the wrong recorded length. The host supplies the OS handle and
service callbacks. The fixed comparisons extract the Rust origin
methods and record the effect name, path, limit, error codes and
final outcome. CA probes record the order of environment accesses.

## Transport error mapping

The adapter projects ureq and I/O error variants as integers.
xtc_http_error maps them to refusal classes, text and optional remedies.
Start with queried false. Only the Linux empty-store diagnostic
returns op 22 with SSL_CERT_FILE and SSL_CERT_DIR as its two outputs.
Read those variables and resume with queried true. K reads the borrowed
directory search path to decide whether it contains any nonempty
component. The output spans share no storage with the original error.
Two u64 lengths report required reason and remedy sizes.

The oracle links the pinned error types and extracts map_error_ref.
A separate Linux comparison uses the same refusal function with only
its platform gate and environment reads supplied by the fixture.
That comparison does not exercise a Linux TLS installation.

## CA certificate decoding

xtc_pem_certificates borrows up to 4 MiB of input and two private
byte loans of the same length. Give it three header words and an
editable slice of XtcSpan from the shared types module, one slot for
each 53 input bytes. On success word 0 publishes the count of spans
in input order. The TLS builder borrows each range of the same DER
buffer directly. A first error invalidates every
earlier output. Pass its tag, the input and header to xtc_pem_error
to render the reason. Tag 255 means invalid loan sizes.

K validates the base64 of all recognized section types and emits
only certificate sections. The decoder strips ASCII whitespace and
tracks padding in eight-symbol batches to retain the pinned parser's
error order. It does not validate X.509 or implement the TLS library.
The Rust oracle projects successful items to their raw DER bytes.

## Nonblocking CA file reader

Use an eight-word job for xtc_bundle_step. Start with action 0. On
action 1 pass the ticket, status, byte count and generation from
word 6. Word 7 retains the role until request 6 completes. Action 2 cancels a request before issue. Request 1 opens a
nonblocking read handle. Request 2 reads at byte offset in word 3,
up to word 4 bytes. Report status zero with the count, 1 with a
read error, 2 on interruption and 3 on WouldBlock. Request 3 checks
the deadline. Pass status 1 on expiry or 0 and the remaining time
in nanoseconds. Request 4 sleeps for word 4 nanoseconds. Request 5
calls the K PEM decoder and request 6 drops the handle. Only word
5 at terminal op zero authorizes publishing certificates.

The reference uses the original read_to_end loop with scripted
Read, clock and sleep effects. Its buffer growth depends on the
standard library. The oracle compares contiguous byte counts between
observable events and splits them at K's 64 KiB chunk size for
replay. At the limit, one more byte can distinguish EOF from overflow.
Tests compare all reported sleeps, interruptions, errors, close
events, successful certificates and remedies. The original FIFO test
uses the Unix adapter. Native Windows reads remain untested.

Each targeted change builds the production graph in its own scratch
directory. A known change must fail its original assertion. The
input is pinned by digest in oracle/witnesses.json, or named private
for a private protocol assertion. A missing input fails the check.
New changes without a witness run all cases until the first assertion.
The shared seed cache checks the tool binaries, imported modules,
harness inputs and all build and failure records. XTC_REFRESH_SEEDS=1
forces a new run. At most two workers run, bounded by
CARGO_BUILD_JOBS. The report lists results in seed order.

## Platform roots and explicit bundles

Call xtc_roots_step with a validated URL, the macOS flag and a
seven-word job. Path states are 0 for absent, 1 for empty and 2 for
present. Request 1 reads SSL_CERT_FILE and takes its path state as
a completion. The explicit path takes priority, including an empty
path. Word 4 selects the explicit provider (1) or the environment (2).
Words 5 and 6 carry the bundle and returned root slots. Use tag 10
of xtc_roots_text for the original path bytes, including non-UTF-8.
For request 2 give xtc_roots_text the selected path's display bytes
and the object label. It returns the reader label and remedy. Issue
the read through the worker deadline job. Reply with 0 for certificates,
1 for a timeout or 2 for a retained error.

Terminal tags 0 and 1 select the platform or a specific certificate
set. Render an empty path (2) and a late read (3) through
xtc_roots_text. Tag 4 keeps the original error. Cancellation drops any
unpublished result. The standard library still presents the native
path and ureq constructs its platform objects. The oracle replaces
the environment and CA read with fixtures and checks lookup count,
selected path, reader arguments, returned certificates and refusals.

## Release settings

Supply the compiled public pin to xtc_release_pin with queried false.
Result 1 requests the development environment value once. Retry with
queried true. A present but malformed pin refuses without that lookup.
Result zero publishes the 32 bytes. Any other result is the refusal
length. xtc_release_time accepts the signed epoch offset and publishes
whole seconds or an error message. The host supplies clock measurements.

xtc_release_observe receives debug mode, operation, object kind and
byte count. Result 1 requests the presence of the work-count setting.
Zero emits nothing. Other results are the required bytes without the
trailing newline. The host writes the exact bytes to stderr.

The oracle uses synthetic public test values, an injected setting
probe and real SystemTime offsets around the epoch. It checks lazy
lookups and complete refusal text in both debug and release policy.

## HTTP attempts

xtc_http_attempt runs a seven-word job. The six requests validate the
URL, create an absolute deadline, load TLS roots, sample remaining
time, issue one direct GET and process its response. At request 5,
word 4 enables the same timeout for the global budget, connection,
response headers and body. Word 5 is the redirect limit. The low
three bits of word 6 govern redirect errors, HTTP status errors and
proxy lookup. K selects a zero limit and clears all three bits.

Reply with the ticket and 0 for success, 1 for an error or 2 for
a confirmed miss at request 6. Only optional callers can receive
that miss as a successful empty result. K stops after a refusal.
The adapter owns the sockets, platform verifier and library values
while K holds the attempt state. The fixture builder records every
timeout and agent option from the original Rust method and supplies
a scripted failure at each step. No HTTP server is needed for this
comparison. The unchanged loopback test runs through the full adapter.

## Interface and lifetimes

All K names below have the `xtc_` prefix. The table includes crate-visible
items. The public Rust value owns any returned String, Vec, map or File.
Only terminal success transfers a result. The caller discards private
buffers on failure, and a timed-out worker drops its own handle.

| Rust interface | K counterpart | State owner and boundary |
|---|---|---|
| fetch Origin::{Directory, Url}, open | transport_policy, XtcOrigin, transport_route | K selects the route. Storage checks the location. The host keeps the Arc or URL loan. |
| Directory, Download | transport_step, transport_url, transport_ca | K retains the policy, directory and worker leases, orders reads and chooses CA probes. Host supplies worker, clock, path and stream handles. |
| Origin::{head, optional_trust, optional_catalog_page, record, archive} | transport_name, transport_route | K names, labels, validates and bounds each object, including optional absence. |
| Deadline(Instant), new, remaining, run | transport_timeout, transport_remaining, transport_step | K owns the schedule and result release. The host samples Instant against a call-local reference and waits. |
| http validate_origin_url | http_validate_origin_url | K trust validator borrows UTF-8. |
| get_bounded, get_bounded_optional | http_attempt, roots_step, bundle_step, pem_certificates, http_step, http_error | K selects options, controls body offsets, writes DER spans and reports errors. Host holds the socket, TLS library and byte storage. |
| release ReleaseHead, ReleaseReceipt | vendor API and release_verify_head | API reexports. K decodes head fields. Receipt storage belongs to the API consumer. |
| HEAD_FILE, HEAD_LIMIT, RECORD_LIMIT, QUALIFICATION_LIMIT | transport_name, transport_route, publisher qualification limit | Rust constants remain public. K uses the corresponding file name and bounds. |
| read, read_at, read_initial_root, read_record, read_blob | release_read_step, release_read_reason, transport_name | K orders bounded reads. K projects initial-root prefixes and selects the record parent. Host supplies parent handles. |
| observe, trusted_key, unix_time | release_observe, release_pin, release_time | K selects probes, checks values and writes text. Host supplies environment, stderr and time. |
| commit_path, commit_name, blob_path, blob_name | transport_name | K builds the bytes. Rust presents PathBuf. |
| signature_hex, decode, signed_message, verify_head | release_signature_hex, release_decode, release_signed_message, release_verify_head | K writes and verifies the signed bytes. Caller keeps the result. |
| CommitRecord, commit, parse, core_hash, core_bytes, target, tree, version, parts_map | release_parse_record, XtcCommit, XtcArchive | K decodes and validates. Retain the decoded spans and publish sorted slot IDs for archive traversal. Materialize the public map on request. |
| VerifiedArchive::{hash, bytes, files}, CommitRecord::{verify_archives, verify_selected_archives} | release_archives_step | K selects parts, compares ordered manifest keys and pins, and orders fetch, unpack and acceptance. Callback takes the verified values. |
| is_valid_semver_label | release_is_valid_semver_label | K borrows the supplied label. |
| staged_file, sync_after_replace | release_stage | K orders writes, permissions, sync and cleanup. Host owns the named temporary file primitive. |

The scaffold has 4,871 oracle lines and 1,504 adapter lines
by the lead's `oracle/lines.py` convention. Neither counts toward coverage.
The baseline workload is a batch of release label validations, with
alternating Rust and K order. Report paired elapsed times, result counts
and process peak resident memory. No performance gate applies.

## Running the checks

Export LASER, LASER_LEAN_CHECK, K_PIN, LASER_CACHE_DIR, EXACT3_PIN,
CARGO_TARGET_DIR and RUST_TREE. Use the pinned Rust toolchain and
a short XTC_SESSION_TMP directory for Darwin session sockets.
Run `./check.sh` for native differential, Lean, three-arm replay,
Wasm, seeded edits and the joined Unix Cargo audit. The audit compares both suites with stock Rust.
A matching stock failure still leaves rung 3 failed. Inspect the two
Cargo exits and failure output in evidence.json separately from the
comparison result. The combined audit adds three storage bindings to the lead's required
set. It uses the lead's adapter and
the current storage and archive groups in a scratch copy of the
pinned tree.

Use `./check.sh build` without a Rust tree, `./check.sh fixed` to
compare the Rust and K transcripts with the committed bytes before
running any generator, `./check.sh native` for a
fresh comparison with Rust, `./check.sh replay` for committed vectors,
`./check.sh controls` for binding influence tests and `./check.sh bench`
for the label workload. Controls take their entry list from the Rust
adapter, cross-check the K exports, perturb the first selected result
and link a separate stock-return build for each entry. The probe must
fail on the changed result. If the build discards it and returns the
recorded stock scalar, that same probe must lose its effect.

Use `./check.sh quick pem`, `./check.sh quick archives` or
`./check.sh quick route` for the corresponding Rust fixture and 10,000
draws per generated family. These runs do not publish full receipts.
For changed files, run `./oracle/sweep.sh pem archives route` with just
the affected stems. Each sample starts with `./check.sh fast STEM`,
which uses that file's fixed answers and guards in Wasm. Survivors
run the complete fixed Wasm replay. Keep the compiler, source,
vector, script, shared and vendor hashes with the sample results.
Keep earlier receipts for files whose implementation and focused
tests stayed unchanged. The full check verifies hashes and pins.
A ten-second timeout on the Node process refuses stuck Wasm replays.
The fixed Rust comparison has a separate sixty-second limit.


Use `./check.sh differential` to rerun the full differential including
controls and mutations. Its receipt is
`$CARGO_TARGET_DIR/xtc/transport/differential.json`.
Use `./check.sh integration` for the joined stage alone. It writes
`$CARGO_TARGET_DIR/xtc/transport/join.json` and leaves the group
receipt alone. The shared adapter indexes a temporary stock copy
for the archive fixture and builds it in a fresh Cargo target. The default check runs each
stage serially. With two Cargo jobs and no other workloads in the
lane, XTC_PARALLEL_JOIN=1 runs the two Wasm workers and the joined
comparison concurrently.
