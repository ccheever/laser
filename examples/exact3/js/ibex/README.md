# JavaScript carrier for Ibex

This is the interface plan for exact-js-ibex. [Coverage](coverage.csv)
distinguishes implemented behavior from planned interfaces. Keep shipping Rust.
Source the lane environment and run `./check.sh` here. Use `./check.sh bench`
for the paired baseline. Oracle and adapter scaffolding initially have zero lines.

## Interface and ownership

Each module maps to a K file of the same stem. The table gives K prefixes.
For each listed method append an underscore and its Rust name to the prefix.
Reexports at the root and in carrier use the original binding. Data fields
keep their names. Tags follow declaration order. No mutable global state.
An owner issues requests with IDs, accepting a completion only for a live ID.
Host tools perform I/O. All slices are synchronous loans, with validated UTF-8
for text, u32 indices and u64 byte totals. Publish a result only on success.
An expected refusal returns status and progress. Discard a trapped job and
its unpublished storage, with unknown charge.

| Public Rust item | Planned K name or prefix | Owner and lifetime |
|---|---|---|
| actor, ActorState (Running, ShuttingDown, Closed), ScheduledTimer (id, fire_at_ms, repeat_ms, label) | ibx_actor, ibx_state, ibx_timer | Actor owns live timers and ordered due copies |
| IbexActorRuntime, new, account_partition_epoch, state, mode, live_vm_count, check_origin_grant, call_turn, schedule_timer, cancel_timer, advance_clock_ms, begin_shutdown | ibx_actor | One partition epoch, clock, grants and engine until shutdown |
| capsec, DenialReason (OutsideGrant, MethodDenied, BudgetExhausted, Revoked, Cancelled), as_str | ibx_caps, ibx_reason | Static reason bytes |
| DenialRecord (turn_id, principal, cap, operation_summary, reason, untrusted, suggested_minimal_grant), DenialSink.on_denial | ibx_denial, ibx_sink | Session emits snapshot after unlocking |
| BudgetDebit (calls, request_bytes, response_bytes, bytes_out, hold_concurrency), one_call | ibx_debit | Caller supplies charge |
| BudgetLease, session_epoch, Drop.drop, RevocationReport (session_epoch, vm_epoch) | ibx_lease, ibx_revocation | Session releases a matching live lease once |
| CapSecSession, new, with_approval_record, with_denial_sink, policy, approval_record, session_epoch, turn_id, in_flight_count, set_session_grant, session_grant_snapshot, reset_turn, reset_session, authorize_op, emit_denial, revoke_all | ibx_session | Shared accounts, approval, sink and grants. Turn change retains concurrency |
| CapSecResolver, new, with_env, with_fs, with_http, with_native_modules, CapabilityResolver.allows, verify_module_load, resolve | ibx_resolver | Session and backend handles. Realm owns minted capabilities |
| capsec_carriers, CarrierError (Denied, InvalidInput, HeapBudgetExceeded, Transport), into_js_error | ibx_carriers, ibx_error | Operation owns payload, VM owns guest error |
| HttpRequest (url, origin, method, headers, body), HttpResponse (status, headers, body), HttpTransport.resolve_ips, send_hop | ibx_request, ibx_response, ibx_transport | One hop owns buffers and stream until release |
| ExactHttpCarrier, new, fetch, fetch_simple | ibx_http | Carrier owns session and transport, call owns redirect and lease |
| FsBackend.realize_path, open_read, write_string, ExactFsCarrier, new, read_text, write_text | ibx_fs_backend, ibx_fs | Backend handles, operation owns both paths and lease |
| ExactEnvCarrier, new, get | ibx_env | Carrier owns values and session |
| NativeModuleDispatcher.invoke, ExactNativeModuleCarrier, new, invoke | ibx_native_dispatch, ibx_native | One lease per operation, stream closes on return |
| carrier, IbexAppCarrier, from_bytes, from_plan, verify_plan_exports, retire_replacements, engine, engine_mut, source_names, invoke_bytes, call_reply, answer, start_local_call | ibx_app | Carrier owns plan, module, signatures, replacement counter and engine |
| IbexCarrierWorker, start, call, Drop.drop | ibx_worker | Worker owns carrier until channel closes and thread joins |
| LocalRequest (id, package, operation, args), LocalCall, take_reply, take_requests, complete | ibx_local_request, ibx_local | Invocation owns pending IDs, reply, roots and realm until finish or drop |
| signatures_from_plan, IbexRuntime, from_bytecode, bytecode, answer, call | ibx_signatures_from_plan, ibx_runtime | Runtime owns bytecode and dispatcher with signatures |
| TURN_HOST_GLOBAL, PUMP_FUEL, TurnHost.request, TurnCall (host, pump, entropy_seed) | ibx_turn_host_global, ibx_pump_fuel, ibx_turn_host, ibx_turn | Call binds host and optional entropy until return, including failures |
| intl, IntlProvider, from_postcard, validate_number_options, validate_datetime_options, validate_plural_options, validate_list_options, validate_locale, cache_len, format_number, format_datetime, select_plural, format_list, format_relative_time, marker_count | ibx_intl | Shared catalogue and formatter caches, enabled only on request |
| verify_ibc_bytes | ibx_verify_ibc_bytes | Borrowed immutable artifact |
| IbexEngine, new, set_capability_resolver, with_fixed_now_ms, set_fixed_now_ms, with_turn_host, without_web_events, with_runtime_profile, with_intl_postcard, intl_provider, record_diagnostics | ibx_engine | Engine owns configuration, resolver, cache, session crypto and diagnostic sink |
| IbexEngine.replace_retired_runtime, last_pumps, template_resets, fresh_fallbacks, template_captures, last_used_template, last_fuel_spent, last_charged_bytes | ibx_engine | Engine retains telemetry and drops pooled VM on retirement |
| IbexEngine.verify_callable_exports, call_with_shape_refusal, call_bytes_with_shape_refusal, call_with_turn_host, call_with_detached_buffer, test_carrier_buffer_oom | ibx_engine | Turn owns borrowed inputs, roots, fuel and detachment, caller takes success |
| JsEngine for IbexEngine, format, config, compile_module, call_stateless, call_stateless_bytes, is_retired, live_vm_count | ibx_engine | Runtime-only engine, precompiled modules |

## Measurement rule

Use a reused reply buffer and identical mixed UTF-16 bytes in release builds.
Compare complete frame bytes first. Alternate order and keep raw pairs, repeat
Rust as a noise control, report median paired change and quartiles. A win needs
repeatable improvement beyond noise, including the integrated cost, before adoption.

## Implemented slice

`ibx_measure` computes exact encoded frame bytes or zero on refusal.
`ibx_string` accepts raw VM bytes, a wide flag, an initialized mutable
destination, its current end and a byte limit. It returns the new end
or zero. A trailing odd byte in wide mode is ignored like Rust's
as_chunks. K owns the conversion, sizing and publication decision.
The caller owns the loan. The adapter still calls ReplyWriter.make_room
and handles the Vec. The rest of the engine currently runs in Rust.

The full command copies the reference into scratch, adds a second fixture
module for harvesting, and regenerates `oracle/writer.bin`. Each record is
three little-endian u32s (wide, raw length, frame length), raw bytes,
frame with a leading unit, and the three returned ends for short, exact
and generous limits. `./check.sh replay` checks the stored vectors alone.
The full command then restores the original source in scratch and replaces
the ported Rust bodies with calls to the freshly built K archive. The
original Rust tests stay in place. Evidence counts apply only to the
listed K behavior, even when the entire upstream suite passes.

Scaffolding at this checkpoint includes 58 lines of Rust harvesting,
117 lines of Rust benchmarking, 33 lines of Rust adapter, 10 lines of K
replay helpers, plus the Python, Node and shell runners. None counts
toward coverage.
