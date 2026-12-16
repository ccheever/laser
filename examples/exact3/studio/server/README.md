# Exact Studio server

The package is a binary with no public Rust symbols. Its interfaces are
the command line, process lifetime and loopback HTTP. This is the design
map for the private implementation. See coverage.csv for delivered scope.

| Rust interface or boundary | K counterpart | State and publication |
|---|---|---|
| main, run, USAGE | ss_start, ss_flag, ss_number | K selects required paths, bounds, port and startup requests. Host supplies argv, diagnostics, board, listener and thread handles. |
| State, Server, schedule | ss_tick, ss_wake | K selects busy, idle and tick transitions. One mutex protects board and counters. The host waits or signals. |
| try_acquire_slot, dispatch, ConnectionGuard::drop | ss_slot | K reserves before spawn and returns credit on completion or cancellation. Atomic compare and exchange is a host effect. |
| generate_session_token | ss_hex | Host obtains entropy. K publishes exactly one encoded token per session. |
| read, read_bounded_line, strip_http_crlf, trim_http_ows, is_header_token, parse_content_length | ss_request, ss_length | K owns line boundaries, limits, header state, error order and body extent. Input stays borrowed for one worker. |
| allowed_host, allowed_origin, authorize_bearer, ct_eq | ss_host, ss_auth | K checks the port and request metadata before requesting body bytes. |
| set_remaining_read_timeout, read_exact_bounded_body, write_all_with_deadline, reply_busy | ss_io, ss_busy | K computes remaining credit, timeouts and terminal status. Host performs timed reads, writes and shutdown. |
| route, operate, decode | ss_route, ss_op, ss_decode, ss_pointer, ss_outcome | K selects a board read, operation, file or refusal. Board owns application state and replies. |
| open_site_root, read_confined_site_path, read_confined_regular, open_confined_dir, read_confined_leaf, is_safe_segment | ss_walk, ss_segment, ss_leaf | K selects components, file kind, size limits and fallback. Host owns descriptors and filesystem calls. |
| file, not_found, inject_session_bootstrap | ss_mime, ss_html | K validates and assembles HTML in an unpublished loan. Only a successful result may publish its prefix. |
| Answer, answer, reason | ss_head, ss_reason | K emits the head from status, kind, length and counter snapshots. Worker releases buffers after write or failure. |

Inputs use byte slices with u32 offsets and u64 totals. A trap discards
unpublished output. No worker keeps a slice across suspension.

Run `./check.sh` with RUST_TREE pointing at the pinned tree and the port
tool environment set. The named baseline for `./check.sh bench` is segment
validation on mixed valid and refused names. Alternate optimized Rust and
K, compare every count and retain paired elapsed times. Both scan borrowed
bytes with no heap allocation. This experiment cannot establish shipping parity.
