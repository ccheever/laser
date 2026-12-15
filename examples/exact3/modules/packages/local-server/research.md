# Local server study

The first decision tested is HTTP Host matching. The corpus starts with
the accepted and rejected lists from callback_tests.rs, then adds port
extremes, empty and malformed suffixes and 24 deterministic pairs.
A port equality inversion changes 43 of the 83 answers. The pinned base
005 ascii and radix files supply case folding. The standalone Rust timing
driver compiles the unchanged host_is_loopback body with rustc -O and
compares the generated native binding on identical inputs. Each pair
alternates order. Peak RSS from wait4 includes process launch. Neither
arm allocates in this loop. This measures no listener I/O.

## Parsing and effect planning

Address parsing and wire data use byte offsets. K performs UTF-8 validation,
lossy recovery, Unicode trimming, SHA-1 and base64, last-wins header insertion,
duplicate query refusal, constant-work comparison for equal-length nonces
and response assembly. The SHA-256 constructor in Rust discards its value.
The K handshake computes only the digest that contributes bytes. Base 005
supplies scalar validation, whitespace, comparison, radix and base64.
Sorted offset rows avoid per-field allocation inside K, at the cost of
quadratic shifts on reverse-sorted queries. No claim of timing resistance
of the compiled nonce comparison.

Transport decisions use explicit statuses. Poll interruption, wake priority,
HTTP retries, recall of the active connection, publication of OAuth ids and
queue consumption are separate transitions. Door and schema boundary files
are vendored unchanged as interface references. Real door, schema and
doubles objects belong to the calling Rust tests. The admission predicate
comes from doubles/session.lsrk. No local fork of their types is used.

## First integration

The scratch overlay replaces all five implementation modules, restores
the inline wake tests verbatim and leaves the other five test files
unchanged. The first run passed 37 unit and 3 exhaustion tests plus
8 enabled auth-session tests. Its hourly Swift adapter test is ignored
upstream. Failure and cleanup paths include a refused delivery waking a
queued close, a failed wake write, shutdown during a read, and an idle
stop at the descriptor limit. The deliberately broken reference controls
in the tests still run as written and in some cases never invoke the
adapter. They are evidence about test sensitivity only.

Remaining Rust work includes the ABI carriers, generic serde derives,
conversion of immutable schema bytes to ModuleSchema, conversion between
typed JSON values and borrowed fields, formatting Debug error details,
allocation of backing buffers, the physical socket and thread resources,
synchronization and effect drivers. This is mixed integration. The
test count alone cannot establish full K ownership.
