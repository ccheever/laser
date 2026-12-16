# Local server in Laser K

Experimental, partial port of exact-pkg-local-server. The K kernels run
inside both the original local-server suite and its auth-session dependent.
[Coverage](coverage.csv) limits each claim to the listed behavior.
The FFI and wake source files and all five replayed test files reach
rung 3. Three source files remain partial at rung 2. Keep shipping Rust.

K chooses admission, timing and retry policy, request interpretation,
nonce consumption, refusal, queue and slot updates, teardown and wire
bytes. The adapter keeps the Rust ABI and serde types, maps status values
to public errors, lends physical storage, holds the live door and
foreign payloads, and performs OS and thread operations. See
[research.md](research.md) for remaining ownership and misses.

## Interface and ownership

K names below omit the ls_ prefix. The caller lends initialized storage
and retains foreign objects in slots chosen by K. Each outstanding operation
belongs to one session or connection. A driver performs a requested effect
once and resumes that operation with the result. A trap discards unpublished
output with unknown cost. A reported failure has explicit cleanup steps.

| Public Rust API | K entry or value | Owner |
|---|---|---|
| PACKAGE_ID, schema | LS_DESCRIPTOR, schema | K immutable module and target declarations, caller receives ModuleSchema |
| LocalServerError (NonLoopbackRefused, InvalidPipeName, InvalidSocketPath, Destroyed, InvalidArgument, Io) | status tags in path, read, head, unix and ffi | K selects refusal, caller supplies OS detail and offending input |
| LoopbackHost (Ipv4, Ipv6, Localhost), parse, from_code, ip, validate_loopback_ip | host, family | K recognizes exact literals and maps codes to address family |
| loopback_origin, validate_windows_pipe_name, websocket_accept_key | origin, pipe, websocket | K writes origins and handshake, validates pipe names |
| LoopbackHttpRequest (method, target, headers) | head, header ranges | K parses and normalizes, caller receives owned fields |
| LocalServerSession (Default), bind_loopback, bind_loopback_at, listener_addr, active_listener_count | session, lookup | K allocates listener ids and address slots, OS owns socket |
| serve_one_http, serve_one_http_with_timeout | accept, read, head, serve, response | K owns retries, deadlines, validation, one-shot responder request, field order and wire bytes |
| bind_unix_socket, accept_one_unix_line | unix, line | K orders staging, modes, rename, cleanup and read/reply |
| close_listener, destroy | session, close | K releases published slots and requests unlink |
| LocalServerReducer, L1Reducer::initial_state, step | initial, reduce, patch | K selects simulated port, id, overflow and reply tag and writes the map key and origin. Rust applies Json patches and builds typed effects |
| callback::MAX_HTTP_REQUEST_BYTES, CONNECTION_DEADLINE, MAX_REDIRECT_URI_BYTES | limits | K read, response and redirect budgets |
| callback::OAuthCallbackHit (path, code, state, error, params), DuplicateQueryKey, parse_query_params | rule, callback_params, query, piece, evaluate, capture | K decodes, detects duplicates, compares nonce and selects fields |
| callback::validate_redirect, validate_callback_path, host_is_loopback | path, authority, callback_text, debug | K checks syntax and byte limits before admission |
| callback::ReadHeadError (TooLarge, Malformed, TimedOut, Shutdown), read_request_head | read | K tracks head and decides retry, timeout, cancellation |
| callback::LoopbackOAuthServer::bind, local_addr, redirect_uri, await_callback, accept_wakeups, shutdown, Drop | bind, worker, origin, redirect, stop | K owns capture and teardown sequence, host lends thread, atomics, channel, clock and stream |
| server reexports LoopbackOAuthServer, OAuthCallbackHit and three callback constants | same as callback | same owners |
| server::HostReply (Done, Pending), LocalServerNativeHost (Default), new_real, is_destroyed, active_listener_count, queued_call_count | native, lookup | K owns host flags, id tables and publication, door owns leases |
| bind_loopback, close_listener, bind_oauth_callback, await_oauth_callback | preflight, packet, operation, field, admit, execute, closed, await, door_error, debug | K orders validation, admission, delivery and rollback |
| take_resumed, resume, destroy, run_canonical_scenario | table, resume, destroy, scenario | K consumes woken ids in FIFO order and tears down sessions before door |
| ffi::ExactLocalServerStatus (Ok, NullHandle, NonLoopbackHost, BindFailed, UnknownListener, NullRecord), ExactListenerRecord (listener_id, port, family), ExactLocalServerHandle | ffi, guard, publish, family, session | K validates, selects poison recovery and publishes the record, ABI owns pointer and mutex |
| exact_local_server_session_create, exact_local_server_bind_loopback, exact_local_server_close_listener, exact_local_server_session_destroy | ffi, session | K selects effects, host handles raw pointers and nulls slot |
| Java_exact_modules_exact_1local_1server_JniLocalServerBridge_ nativeCreateSession, nativeBindLoopback, nativeListenerPort, nativeCloseListener, nativeDestroySession | ffi, id_ok, jni | K checks signed ids and host and port narrowing and selects returns, JNI transports primitives |
| wake::Ready (Listener, Woken), Endpoint, WakeSender, WakeReceiver, pair, tcp_pair | backend, pair, peer, poll, unavailable | K selects the backend, rejects foreign peers and orders setup, host holds descriptors |
| wake::HalfClose::shutdown_write, WakeSender::wake, half_close, WakeReceiver::wait | signal, wake_arg, poll | K requests write then shutdown even after failure, host performs poll and shutdown |

## Boundary and files

The session and native host have separate two-word state blocks for
destruction and the last id. A slot table holds a count and u64 ids, with
opaque Rust values in the same order. The worker has its own phase and
capture bit. K packs the path and expected nonce in one buffer, with
the port and byte offset of the nonce in two u32 words. A successful callback send consumes the nonce even if the
response write subsequently fails. Shutdown interrupts a published stream
and uses an already-open wake descriptor before join.

Each queued operation uses six u64 words and a disjoint byte slice.
The words are tag, port, listener id, end of host, end of path and end of
nonce. K copies only the payload allowed for the tag. The field stream
specifies the key and source of each typed door argument or reply.
Only the holder of the live door can perform its admission and delivery
calls. Rust still constructs its BTreeMap, Json and DoorError values.

For general HTTP the two-word responder state holds the phase and next
header index. A parse failure never calls the responder. Success produces
a single callback request followed by status, zero or more headers, the
final framing and a write. Failure disallows a repeat callback.
OAuth uses a separate read, evaluate, send and reply sequence.

The Rust driver adapts valid strings to UTF-8 slices. Untrusted socket
bytes go through K UTF-8 checks. Offsets, slice lengths and table indices
must fit u32. The ABI requires disjoint initialized buffers sized as in
the adapter. A small query uses one temporary byte and three output
bytes per input byte and three u32s per possible pair. Public queries
larger than 64 KiB use bounded windows. K retains unfinished percent
and UTF-8 units by leaving bytes unconsumed. It requests a Rust
BTreeMap entry on the public result and decides whether to publish
or report the first duplicate. No complete large key or value needs
to cross the slice ABI. The driver lends temporary storage and owns
the final typed strings and map.
General HTTP uses one byte per input byte and three words per header.
A request for a workspace above the slice limit returns 2^32 from
ls_capacity. The adapter checks that result before allocating. The
infallible Rust APIs have no corresponding size error, so this remains
a limitation for very large inputs. Malformed row counts, short reads
and exhausted counters have direct boundary tests. These functions are
internal kernels with caller capacity requirements.

The diagnostic formatter accepts complete UTF-8 chunks up to 16 KiB.
`oracle/spelling.rs` generates the class boundaries in spelling.lsrk
from the pinned rustc. The check regenerates those bytes and compares
the K spelling of every Unicode scalar to Rust. The table is committed
so an isolated build needs no Rust tree.

The session and OAuth counters and reducer report overflow before
publication. Only on that request, the driver lets a Rust addition
raise its normal panic if checks are enabled. Otherwise K resumes
with wrapping arithmetic. The reducer example runs with overflow
checks enabled and debug assertions disabled, then the reverse.

Build order is the doubles admission predicate, base 007 radix, ASCII,
text and codec, then local files in lexical order. The full top-level
door, schema and doubles K snapshots are vendored unchanged. The Rust
suites own the live dependencies in integration. No local stand-in
replaces one of their Rust objects. There are no crate record imports.
All mutable state crossing the ABI travels in slices. The directory and
layout graph examples informed the explicit slot and cursor model.
No example source was changed or copied.

## Reproduction

Use the pinned environment with LASER, LASER_LEAN_CHECK, K_PIN,
EXACT3_PIN and RUSTUP_TOOLCHAIN. Set RUST_TREE to the Exact3 reference
or let the full check use EXACT3_BASE. The runner uses Python 3, Cargo
offline and locked, Clang, wasm-ld, Node, kmutate and Unix loopback
sockets. It prints its output directory, CARGO_TARGET_DIR/local-server.
Without a configured target it creates a temporary one. LASER_CACHE_DIR
defaults to a subdirectory of the target. Use a dedicated target outside
the checkout for each reference tree.

The check leaves the checkout unchanged. Current results go to
evidence.json, cases.tsv and mutations.tsv in the output directory.
Compare them with the committed evidence.json and oracle/*.tsv.
Host information, test paths and thread scheduling can differ.

* `./check.sh` builds with Lean, compares Rust answers with the committed
  vectors, runs three-arm parity, Wasm, generated comparisons, both Rust
  suites, negative controls and mutation archive verification. It writes evidence.json.
  The runner checks each vendored base file against the latest published
  snapshot before building. The five negative controls in the scratch
  binding each skip one K entry in a different module. The named Rust
  tests must fail after that change. The runner also requires a completed
  binding call for every expected entry across the local tests. It lists
  unobserved entries in the evidence. The generic header check is called
  inside K and directly by the generator. The door refusal helper also runs inside K.
  The control binary exercises the unsupported fallback on Unix
  under another function name. Live Windows and unsupported hosts remain
  untested.
  The reducer example compares overflow, wrap, nearby successes and
  host refusal in the reference and the K overlay.
  On macOS the Swift case must pass separately against the integrated
  auth-session test binary. Missing xcrun on macOS fails the check.
  On other systems the runner prints SKIP with the test name and reason
  and records them in dependent_hourly.
* `./check.sh integrate` builds the library and runs the original Rust
  suites, the reducer limit example and the adapter controls. A separate
  integrated test compares all nine exports against freshly harvested
  Rust answers for 1,000,009 rows. Each invocation must take its expected
  K path. One correct shortcut per export and A8 and A9 must fail. It also
  substitutes a correct Rust answer for nativeListenerPort in scratch.
  The JNI test must still pass and the per-invocation check must reject
  the substitution. A separate binary tests 47 individual changes to K
  results across all 15 FFI and wake bindings, including the indirect
  session lookup. Every named test must pass first, reach the changed
  result and then fail. A second set of tests replays each dynamic
  decision on the recorded paths through those adapters. Every substitution
  must reach the same prefix and break the case. The unmodified path must
  match the committed event list. See [the audit response](AUDIT-RESPONSE.md).
* `./check.sh build` needs no Rust source. `./check.sh replay` checks the
  committed vectors and private tests. `./check.sh probe` runs them on Wasm.
* `./check.sh reuse` is equivalent to the default check. Both verify
  the recorded sweep against the current selected test program for
  every file and the exact hashes of sources, vectors, vendor files,
  mutation driver, Wasm runner, report and exception ledger. Each
  file retains its measured compiler pin and executable digest.
* `./check.sh scan FILE.lsrk` samples a changed file. Two workers at
  most run kmutate, each with one job. A fast probe replays the affected
  Wasm cases. The full Wasm probe handles survivors. The sample is 40
  faults for wake or FFI and up to five elsewhere. For a fresh campaign
  use `./check.sh scan` and `./check.sh collect` on the same checkout
  and compiler with a shared target directory. The latter runs the
  whole check and collects those scratch results.
* `./check.sh bench` measures a fixed mixed Host corpus. The rule is
  alternating elapsed times per call with process peak RSS. The output directory receives baseline.json.

The adapter replaces all five modules in a scratch mirror. Cargo runs
the tests serially so that two descriptor-exhaustion children do not
compete for their four-second budget. Worker threads and concurrent
cases within each test still run as written. The original
inline wake tests are appended verbatim. The other five test files are
byte-compared before running. [Per-case traces](oracle/cases.tsv) list
completed calls, including direct replays of the two exhaustion children.
A dash denotes no captured call. The five standalone negative controls
deliberately use broken implementations. The matching positive cases
supply the same inputs to the K-backed implementation.

For the four C exports and five JNI exports, the generated test binding
records a separate ordered sequence for each call. Each sequence must
contain the expected dispatch and decisions. Nested exports contribute
to their enclosing call, with separate stacks on concurrent threads.
The evidence groups matching sequences with a count under
`rung3.exact-pkg-local-server.entries`. The three wake argument operations
also have distinct counts under `wake_arguments`.

## Physical source lines

The local implementation has 1,251 K lines. Unchanged vendor files add
11,455 K lines. Scaffolding is excluded from coverage.

| Scaffolding | Lines |
|---|---:|
| Rust adapter in oracle/adapter | 1,948 |
| Rust oracle, generator, traces, controls and benchmark | 1,809 |
| K comparison and private tests | 707 |
| Python drivers, including integration | 1,049 |
| JavaScript Wasm runner | 11 |
| check.sh | 12 |

The Rust oracle total includes 43 lines in oracle/stream.rs shared
with the adapter. Including those lines gives 1,991 Rust adapter
lines. These counts exclude generated bindings, evidence, vectors and the
unchanged test and dependency sources. Keep shipping Rust.
