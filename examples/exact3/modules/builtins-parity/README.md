# Built-ins parity

| Rust item | K interface | Owner |
|---|---|---|
| OpenUrlError, dispatch_open_url | bi_open, bi_complete | K parses, normalizes, checks grants and maps dispatch completion. The host provides the one-shot callback and its error string. |
| WakeLockBackend | bi_backend | K tags 0..4 in declaration order and kebab-case names |
| WakeLockSession, new, backend, is_os_lock_active, acquire, release, destroy | bi_wake | K initializes the session and owns its backend, active count, destruction flag, sequence and live tokens. The caller retains opaque storage across calls. |
| SharePayload, ShareError, validate_share_payload | bi_share | K checks presence, URL and signature in order. Input strings and bytes belong to the caller. |

Run ./check.sh or ./check.sh bench after sourcing lane-env.sh. The baseline is share validation of a PNG and HTTPS link, alternating release runs with equal results required.
