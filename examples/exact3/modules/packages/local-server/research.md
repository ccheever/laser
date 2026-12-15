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
