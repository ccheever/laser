# OAuth lane

## Friction

* Joining the unchanged base 005 digest (spaces) and codec (tabs) gave
  "K line 323: mixed indentation. Use one tab or two spaces per level throughout the file".
  The build normalizes leading tabs while joining. I wanted to import the
  internal SHA compression function across modules to stream two fields.
* Full-tree cargo test --offline --locked failed on an unrelated dependency
  with "can't checkout from https://github.com/expo/ibex3: you are in the offline mode".
  The isolated workspace keeps the original packages and a subset lock.
  The registry lacked getrandom 0.4.4. One cargo fetch populated it.

## Platform coverage

The missing capability for the four partial test files is a Linux
host with the public Exact3 OAuth file-store backend. The pinned source
exports both types on Apple. Calling `LoggedFileBackend::oauth_store`
there returns `Err(Unavailable("OAuth requires a leased device-only
Keychain or Keystore backend"))`. The upstream cfg excludes 23 cases
on Apple and restricts a separate umask case to Linux. None was edited
or enabled artificially.

[The minimal K request](repro/file_lease.lsrk) emits action 3 and accepts
the lease result. It passes `laser check`. The [host probe](repro/file_store.rs)
runs as a Cargo example in the check and records the backend response.
The platform blocks this operation before a file lease can reach K.
This is a restriction of the Rust host implementation. K syntax does
not prevent the request.

| Rust test file under auth/oauth | Disabled tests | Disabled lines | Share |
|---|---:|---:|---:|
| src/tests/expiry.rs | 7 | 218 / 753 | 29.0% |
| tests/session.rs | 1 | 142 / 1,456 | 9.8% |
| tests/session/regressions.rs | 12 | 317 / 1,408 | 22.5% |
| tests/session/storage_regressions.rs | 4 | 98 / 563 | 17.4% |

These spans count the disabled functions with their test attributes.
Shared helpers and the enclosing file_lease module are outside these
counts. The gate derives names, line ranges and actual exclusions from
the pinned sources and native test output. The two ignored Swift tests
run with `--include-ignored` on macOS.

## Friction continued

K rejected 'oa_zero(edit m:,at: OA_READ)' with 'use an explicit return,
binding or assignment'. Used 'let _=oa_zero(edit m:,at: OA_READ)' even
for unit. I wanted a plain call statement. The pinned Rust compiler has
no rustfmt component. Used the already installed stable formatter only.

## Unused grants origin stack fails Lean

Adding grants/origin.lsrk wholesale to the assembled module at 2492910cb
with the local endpoint extensions gave "oauth.function 272 failed Lean
cutpoint check", "oauth.function 274 failed Lean cutpoint check".
The JSON reports "Lean Checker rejected function `gr_origin` cutpoints or
acyclicity check (entire function mask revoked fail-closed)" and the same
for gr_origin_of. The binding comes from url::Url::parse in config.rs.
Reproduce with the original grants order, or in this crate concatenate
the full vendor/grants origin with its sibling grants types, vocabulary
and codec instead of selecting the imported helpers. Neither function
is called here. I wanted to import only private host helpers. The build
selects their complete declarations verbatim from unchanged vendor files.

## Borrowed resources and controller storage

Update 7 now accepts private named function arguments. The analogous
exported borrow still reports the following diagnostic under `laser check`.

```lsrk
@export_abi
pub fn oa_request(callback: fn(u32) -> u32) -> u32:
  return callback(2)
```

```text
[LSR0105] Error line 2:1 (12..63): function parameters require a private function. Export a wrapper with a concrete target
```

Rust's CredentialLease::write_credential_if takes a borrowed predicate.
TokenTransport::exchange is another borrowed trait call. A native callback
with scoped ownership would keep the lease and conditional install in
one call. Instead K issues an explicit action, the Rust guard invokes
oa_expiry at installation, and oa_step consumes the completion. This
also applies to the move-only Flight guard and public trait object.
The platform still supplies direct HTTP, TLS, timers, entropy and locks.
These host calls are already handled and do not block additional rows.

```lsrk
record Session:
  bytes: Slice[u8]
```

```text
[LSR1001] Error line 1:1 (0..15): record `Session` field `bytes` stores a second-class view type (violates Law 1/2)
hint: Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.
```

AuthSessionController holds variable-length config, records and pending
data across calls. A portable owned byte bank with a generated Rust ABI
would avoid host backing allocations. K uses packed cursor/length values
and controls each live span. The host lends and grows the vectors and
presents the borrowed snapshot. K record imports cannot import private
helpers or change the rule above. The update 7 ABI still uses borrowed
slices for this owner. The bank and its scratch must each fit u32.
There is no claim of parity on multi-gigabyte inputs or allocator failure.

## Host work after the port

K validates and stores configuration fields and materializes diagnostics.
The adapter exposes native DTOs, maps K text to static references and constructs
the Url required by the caller's trait. K owns the frame, publishes
snapshot spans and requests clock reads, randomness, backend calls and
exchange. The adapter holds borrowed leases and move-only flights and
provides backing allocations. K chooses the direct POST target, headers,
timeout, limits and response handling. The host performs the socket and
TLS operations. No serde derive remains in the adapter.

The current ABI carries u32 slice lengths. Capacity requests beyond
that range return zero and a frame cursor is checked before narrowing.
Multi-gigabyte instances, allocator exhaustion, all possible IDNA labels
and the timing of the native state comparison remain unverified.

## Other friction

A generated local named `out` failed with
`invalid lowered Beam [LSR0002] expected binding name; found \`out\``.
Used `var result: FixedArray[u8,512]=fixed_new()` in the URL vectors.
A contextual keyword or a direct diagnostic at the original binding
would make generated tests easier to debug.

## Evidence limits

The journal covers storage effects and failure outcomes over a memory
backend. It cannot reproduce native crash recovery, file locking, or
the platform's persistence ordering. All enabled Rust test inputs reach
the K overlay at run time. Only a subset is harvested as standalone
portable vectors. The named seeds and kmutate samples leave untested
branches. Equal-length state comparison reduces the whole input, but
a constant-time guarantee for the compiler output is unverified.

## Configuration and frame size

The exported [minimal slice](repro/slice_capacity.lsrk) has a u32 length.
The generated Rust wrapper returns `OverflowTrap` on a 2^32-byte slice.
The old configuration adapter unwrapped this error. The revised adapter
uses K sizing before allocation, fallible reservations and streamed client
and scope validation. The public probe splits multi-byte text at a 64 KiB
boundary and exercises invalid fields on both sides. K tests use u64
lengths to exercise exact fit, overflow by one and wraparound inputs.
No multi-gigabyte String was allocated.

Two source rows remain partial at this limit. For `config.rs`, an oversized
URL that requires more scratch than fits in one slice can be refused even
if Rust accepts it. For `session.rs`, the controller bank cannot retain an
arbitrarily large valid configuration. `new` reports Storage for such a
bank after validating the fields. Other calls still assume representable
inputs and enough space for their frames. The largest supported sizes
depend on scratch expansion, so this can matter below 4 GiB. A segmented
URL and frame representation would be needed for full parity. The
executable examples are `test_oa_config_slice_limits` and
`test_oa_frame_limits` in [the boundary suite](oracle/boundaries.lsrk).


### Controller storage on update 7

The missing capability for `src/session.rs` is a byte bank addressable
across u32 slice boundaries. The direct example is `new` at lines 242–259
(18 lines of 1,124). It retains an owned String for a validated client ID.
A 2^32-byte nonblank ASCII client ID passes the field rule. The current
`OA_CLIENT` span cannot represent it. This holds the entire row at
partial. The same bound applies when later actions combine multiple
live spans in a frame. Build [slice_capacity.lsrk](repro/slice_capacity.lsrk)
with `--lean --release --emit-abi`. The generated Rust binding contains

```rust
let _len_s = u32::try_from(s.len()).map_err(|_| LaserError::OverflowTrap)?;
```

K now carries scope output across this boundary in `OaScopeStream`.
The adapter lends windows of 65,536 bytes. `OaInputLoan` lets K skip
a wrong-length name or stale callback before reserving space. Neither
requires a wide slice. The remaining frame needs a segmented span
representation throughout the request, record and refresh operations.
The boundary tests use synthetic counts, including a cursor crossing
4 GiB, and the public probe runs actual multi-window sign-ins.

### Configuration validation on update 7

The missing capability for `src/config.rs` is a URL and query workspace
addressable across u32 slice boundaries. The URL part of `endpoints`
(lines 56–71), callback and query checks (99–115) and URL parsers
(117–167) account for 84 of 167 lines, counting the intervening blanks
inside each range. The file remains partial. The same minimal
[slice_capacity.lsrk](repro/slice_capacity.lsrk) demonstrates the
generated length conversion above.

Validation stores decoded names only. Query values and paths add no
validation scratch. The public probe passes a 1 MiB value and refuses
a second occurrence of the same name with different percent encoding.
A name of 2,147,483,646 ASCII letters by itself would still require a
4 + 2 × 2,147,483,646 byte reservation in the current key reader,
which is 2^32 bytes. Rust's clean_query has no such bound. This is an
arithmetic example. No giant String was allocated. A segmented key store
and URL reader would be needed to cover the whole range.

### Round 2 checks on the limit

The transport now reads the serialized path and query in 64 KiB loans.
The caller supplies a typed Url whose path start fits u32. HTTPS can
reuse the address and the loopback prefix is bounded. This path no
longer allocates a K slice the size of the full URL plus headers.
Account identity is different. The pinned public Rust function already
requires each identity field to fit u32 and panics on a larger field.

The controller requests K loans for metadata and token responses before
allocating. If compaction cannot reserve its replacement bank, the
previous offsets and bytes remain paired. The detached send may keep
that bank until release. The main controller and record parser still
require their live spans to fit one bank. A failed reservation can
produce Storage. The Linux file-store capability remains unavailable
on the Apple host.
