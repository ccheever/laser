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

## Implementation boundaries

The server exports byte and scalar calls from six K sources. The ordered
command-line passes in `ss_options` surround scenario decoding. A request
worker loans the receive prefix to `ss_request`. A successful read publishes
offsets into this prefix. The worker supplies EOF, timeout and interruption
events to `ss_io`. The worker never publishes scratch contents on a failed
K call. Resource handles are scoped to the worker. A drop and a failed
spawn follow the same credit return path.

Rust still owns the socket, clock, entropy, descriptor and threading calls,
backing allocations, part of startup, the launch closures, locks and counters.
It converts the typed Studio messages and formats serde_json diagnostics.
The K library calls the Studio API schema and vendored base snapshot 007.
The vendored Studio board, engine host and web session sources are reference
snapshots. The integrated server still uses those three Rust dependencies.
The browser client needs Bun and Playwright. The Rust workspace has no
dependent of this binary.

## Reproduction

Use a private CARGO_TARGET_DIR and LASER_CACHE_DIR. The port environment
supplies LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and RUSTUP_TOOLCHAIN.
RUST_TREE selects the unchanged reference. For a lane shell it defaults
to the adjacent Rust checkout. The full check makes a separate working
copy for Cargo. It never edits the selected reference.

- `./check.sh library` checks the vendor copies, verifies Lean and builds
  the native library without the Rust reference.
- `./check.sh portable` also extracts the Rust functions into a deterministic
  byte-stream oracle, checks the stored TSVs, runs native generated
  comparisons, all three test arms, Wasm and the targeted mutations.
- `./check.sh` includes the package tests, compares the captured replies,
  replays the exchanges on all three arms and Wasm, and writes evidence.json.
  The `integrate` mode resumes a portable run with the same pins, host and
  source hashes.
- `python3 -B oracle/sweep.py` repeats the independent 40-fault sample
  on each K implementation file. Results under the target directory
  include equivalent changes. Compare them with mutation-survivors.tsv.
  The full check verifies saved sweep hashes and runs targeted faults.

The original five tests are kept byte for byte. A test-only format macro
maps their hardcoded temporary directory into TMPDIR. A second copy logs
HTTP inputs and replies after replacing the fixture root, port and random
token. A separate client checks board calls, file replies and startup
errors. The canvas Rust target tests the web emitter independently. When Bun
is missing, a separate Node run supplies the stdin reader for the same
Brotli expression. The check records both results in evidence.json and
returns the original canvas status.

At this revision the six local K sources have 583 lines. Scaffolding is
separate. The Rust adapter including the build and temporary path helpers
has 626 lines. The Rust oracle and client sources have 393 lines, the
Python harness 587 lines, the JS drivers 22 lines and the private K
checks 265 lines. The shell entry point has nine lines. Stored vectors,
generated bindings and dependency snapshots earn no port credit.
