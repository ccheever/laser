# Built-ins parity

| Rust item | K interface | Owner |
|---|---|---|
| OpenUrlError, dispatch_open_url | bi_open, bi_complete | K parses, normalizes, checks grants and maps dispatch completion. The host provides the one-shot callback and its error string. |
| WakeLockBackend | bi_backend, bi_parse_backend | K tags 0..4 in declaration order and kebab-case names |
| WakeLockSession, new, backend, is_os_lock_active, acquire, release, destroy | bi_wake | K initializes the session and owns its backend, active count, destruction flag, sequence and live tokens. The caller retains opaque storage across calls. |
| SharePayload, ShareError, validate_share_payload | bi_share, bi_pack, bi_unpack | K checks presence, URL and signature in order. Input strings and bytes belong to the caller. |

Run ./check.sh or ./check.sh bench after sourcing lane-env.sh. The baseline is share validation of a PNG and HTTPS link, alternating release runs with equal results required.

The Rust adapter lends buffers to synchronous calls and projects the Rust record and enum traits. K consumes explicit nullable URL and PNG bits. A successful gate authorizes one callback with the original URL. Discard scratch on error. Wake op 0 initializes four header words, 1 and 2 query backend and activity, 3 acquires, 4 releases and 5 destroys. A zero acquisition allows retry only when bi_grow requests more space. The host releases the backing loan at drop.

The harness is 205 Rust lines plus the 23-line benchmark and the adapter is 151 lines. Generated bindings stay in scratch. Base text comes from snapshot 001.

The K wire codec uses the Serde JSON field order and byte array representation. bi_pack and bi_unpack take title, text, URL and PNG presence bits 4, 8, 1 and 2 respectively. Decoding publishes four span pairs only on success. Discard the prefix on refusal. The adapter exposes Serde traits for generic Rust callers as a projection of these public data types.

The driver prepares the actual registry dependency closure under lane scratch. It prunes unrelated workspace members and transitive dev dependencies with offline cargo tree, checks remaining registry pins against the reference lock, then builds and tests with --offline --locked. It overlays only the selected crate for integration and restores it on exit. The registry uses the crate as a dev dependency. The reported 10 registry tests are the same suite for each crate.

The build joins files in oracle/order and normalizes indentation only in scratch. See evidence.json for command lists, test names, counts and verification sites. The benchmark warms each release executable, checks equal results, alternates order for seven pairs and reports elapsed nanoseconds and process peak RSS in bytes.
