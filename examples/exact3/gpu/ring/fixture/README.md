# Ring fixture

The session has one exclusive caller. K owns the published length, arena
length, barrier bit, table and pending edits. The caller lends backing
storage, grows it on request and retires it after release. Output stays
valid until replacement or release. A short loan publishes nothing.
An unexpected trap discards the session.

| Rust public item | K entry and owner |
|---|---|
| Session, session_new, session_free | rf_new, rf_free initialize and retire the opaque session. The adapter holds its physical allocation. |
| input | rf_input resizes the initialized prefix. The caller fills the entire loan. |
| prepare | rf_prepare replaces pending changes or publishes one refusal with the submission and generation. |
| finish | rf_finish consumes one pending transaction on commit or rollback. |
| surface, set_capabilities | rf_surface, rf_caps update the K device table. |
| output, output_len | rf_output gives the live prefix length. The adapter lends its base pointer. |
| output_arena_len, output_staged | rf_arena, rf_staged read the last fixture metadata. |
| fixture, fixture_surface | rf_fixture, rf_surface_frame publish K recordings and metadata. |
| case | rf_case builds the EGPU frame in K. The Rust carrier projects bytes into device types. |

Run `./check.sh` with the port environment and RUST_TREE set to Exact3.
The planned benchmark alternates optimized Rust and K construction and
encoding of the two-pass indexed scene (case 14), comparing all bytes.
