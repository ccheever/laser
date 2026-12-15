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

The macOS host excludes OAuthFileStore and LoggedFileBackend under
cfg(all(unix, not(any(target_vendor = "apple", target_os = "android")))).
The pin disables 24 tests across four files. No tests were edited or
force-enabled. A Linux runner with the file backend is needed for those.
The two dependent Swift tests carry upstream #[ignore]. The macOS gate
explicitly enables them with --include-ignored.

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

The following two files reproduce separate limits with `laser check`.

```lsrk
@export_abi
pub fn oa_request(callback: fn(u32) -> u32) -> u32:
  return callback(2)
```

```text
K line 2: [LSR0005] expected type; found `fn`
```

Rust's CredentialLease::write_credential_if takes a borrowed predicate.
TokenTransport::exchange is another borrowed trait call. A native callback
with scoped ownership would keep the lease and conditional install in
one call. Instead K issues an explicit action, the Rust guard invokes
oa_expiry at installation, and oa_step consumes the completion. This
also applies to the move-only Flight guard and public trait object.
The platform still supplies direct HTTP, TLS, timers, entropy and locks.

```lsrk
record Session:
  bytes: Slice[u8]
```

```text
[LSR1001] Error line 1:1 (0..15): record `Session` field `bytes` stores a second-class view type (violates Law 1/2)
hint: Store a value `Span` cursor or `Handle[T]` instead of a view.
```

AuthSessionController holds variable-length config, records and pending
data across calls. A portable owned byte bank with a generated Rust ABI
would avoid host backing allocations. K uses packed cursor/length values
and controls each live span. The host lends and grows the vectors and
presents the borrowed snapshot. K record imports cannot import private
helpers or change the rule above. Wasm and the exported ABI rule out an
Arena for the shared owner. A bank and its scratch must each fit u32.
There is no claim of parity on multi-gigabyte inputs or allocator failure.

## Outstanding boundaries by source file

* config.rs uses K for parsing, Unicode mapping, query policy and canonical
  URLs. The Rust API needs owned strings and static borrowed diagnostics.
  The grants snapshot uses bounded Unicode workspaces. The comparison
  covers the tested grammar without certifying arbitrary WHATWG inputs.
* session.rs requires opaque Rust backend guards, the conditional predicate,
  immutable Rust snapshot and backing vectors described above. No local
  substitute can exercise the unavailable file-store integration.
* refresh.rs requires a move-only Flight and a borrowed platform transport.
  Rust stores the handle and optional diagnostic while K selects the
  operations, slot contents, retry delay and reload.
* transport.rs requires url::Url at the public trait boundary, a native
  TLS provider and the ureq host driver. A Rust DTO carries the body and
  optional receipt. K supplies the request fields and judges the response.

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
