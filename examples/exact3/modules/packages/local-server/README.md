# Local server in Laser K

Experimental port of exact-pkg-local-server. The interface below specifies the
intended division of work. See coverage.csv for the measured subset.

## Interface and ownership

K names below omit the ls_ prefix. The caller lends initialized storage
and retains foreign objects in slots chosen by K. Each outstanding operation
belongs to one session or connection. A driver performs a requested effect
once and resumes that operation with the result. A trap discards unpublished
output with unknown cost. A reported failure has explicit cleanup steps.

| Public Rust API | K entry or value | Owner |
|---|---|---|
| PACKAGE_ID, schema | package, schema | K immutable module and target declarations, caller receives ModuleSchema |
| LocalServerError (NonLoopbackRefused, InvalidPipeName, InvalidSocketPath, Destroyed, InvalidArgument, Io) | status and detail bytes | K selects refusal, caller supplies OS detail and offending input |
| LoopbackHost (Ipv4, Ipv6, Localhost), parse, from_code, ip, validate_loopback_ip | host, family | K recognizes exact literals and maps codes to address family |
| loopback_origin, validate_windows_pipe_name, websocket_accept_key | origin, pipe, websocket | K writes origins and handshake, validates pipe names |
| LoopbackHttpRequest (method, target, headers) | head, header ranges | K parses and normalizes, caller receives owned fields |
| LocalServerSession (Default), bind_loopback, bind_loopback_at, listener_addr, active_listener_count | session, lookup | K allocates listener ids and address slots, OS owns socket |
| serve_one_http, serve_one_http_with_timeout | accept, read, head, response | K owns retries, deadlines, validation and wire bytes, caller supplies responder |
| bind_unix_socket, accept_one_unix_line | unix, line | K orders staging, modes, rename, cleanup and read/reply |
| close_listener, destroy | session | K releases published slots and requests unlink |
| LocalServerReducer, L1Reducer::initial_state, step | initial, reduce | K owns simulated port, id, listener patch and reply, doubles carry state |
| callback::MAX_HTTP_REQUEST_BYTES, CONNECTION_DEADLINE, MAX_REDIRECT_URI_BYTES | limits | K read, response and redirect budgets |
| callback::OAuthCallbackHit (path, code, state, error, params), DuplicateQueryKey, parse_query_params | query, evaluate | K decodes, detects duplicates, compares nonce and selects fields |
| callback::validate_redirect, validate_callback_path, host_is_loopback | path, authority | K checks syntax and byte limits before admission |
| callback::ReadHeadError (TooLarge, Malformed, TimedOut, Shutdown), read_request_head | read | K tracks head and decides retry, timeout, cancellation |
| callback::LoopbackOAuthServer::bind, local_addr, redirect_uri, await_callback, accept_wakeups, shutdown, Drop | worker, origin, stop | K owns capture and teardown sequence, host lends thread, atomics, channel, clock and stream |
| server reexports LoopbackOAuthServer, OAuthCallbackHit and three callback constants | same as callback | same owners |
| server::HostReply (Done, Pending), LocalServerNativeHost (Default), new_real, is_destroyed, active_listener_count, queued_call_count | native, lookup | K owns host flags, id tables and publication, door owns leases |
| bind_loopback, close_listener, bind_oauth_callback, await_oauth_callback | native, execute | K orders validation, admission, delivery and rollback |
| take_resumed, resume, destroy, run_canonical_scenario | native, resume, scenario | K consumes woken ids in FIFO order and tears down sessions before door |
| ffi::ExactLocalServerStatus (Ok, NullHandle, NonLoopbackHost, BindFailed, UnknownListener, NullRecord), ExactListenerRecord (listener_id, port, family), ExactLocalServerHandle | ffi, family, session | K validates, selects status and controls publication, ABI owns pointer and mutex |
| exact_local_server_session_create, exact_local_server_bind_loopback, exact_local_server_close_listener, exact_local_server_session_destroy | ffi, session | K selects effects, host handles raw pointers and nulls slot |
| Java_exact_modules_exact_1local_1server_JniLocalServerBridge_ nativeCreateSession, nativeBindLoopback, nativeListenerPort, nativeCloseListener, nativeDestroySession | ffi, jni | K checks narrowing and signed returns, JNI transports primitives |
| wake::Ready (Listener, Woken), Endpoint, WakeSender, WakeReceiver, pair, tcp_pair | pair, poll | K orders setup and wake priority, host holds descriptors |
| wake::HalfClose::shutdown_write, WakeSender::wake, half_close, WakeReceiver::wait | signal, poll | K requests write then shutdown even after failure, host performs poll and shutdown |

## Reproduction

Use the pinned environment with RUST_TREE pointing at the Exact3 reference.
Run ./check.sh and ./check.sh bench. Primary timing workload is the Host
header validator on a fixed mixed corpus. Compare alternating paired
elapsed times per call and record process peak RSS. Keep shipping Rust.
