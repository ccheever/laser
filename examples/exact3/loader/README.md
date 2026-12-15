# exact-loader in Laser K

Experimental port at Exact3 fa6a2bcc. The Rust checkout is the oracle.
Run `./check.sh` here after sourcing the lane environment. Run
`./check.sh bench` for the paired native workload. See coverage.csv
for which parts of this interface have landed.

## Interface and ownership

Names below use the loader_ prefix in K. Operations on a session have
exclusive access until they return an action for the host. A callback
receives only its published arguments. The engine retains authority over
capabilities. The adapter can carry opaque capabilities, token identity,
strings and original response buffers across calls. Only K decides when
to retain, copy, move or drop a payload. Indices and lengths use u32,
byte charges and times use u64. An unexpected trap discards the session.

| Public Rust surface | K counterpart and owner |
|---|---|
| Time, Request = Work<()> | Milliseconds and borrowed work fields. Caller supplies time and UTF-8 bytes |
| Transport::start, abort | Start and abort actions. Host performs transport and holds the token |
| Exchange, info, failure, Clone, Debug | Session and exchange ids with a shared life observation. Host clones handles and materializes CapabilityInfo and failure |
| DEFAULT_CACHE_BYTES | DEFAULT_CACHE_BYTES constant. Session owns the byte limit |
| Loader<C>, new, with_cache_ceiling | init creates the session. K owns groups, waiters, queue, cache and id allocation |
| Loader::complete | complete admits one completion, records invalidation and enforces the bound |
| Loader::pump | pump drives cancellation, ready and held queues, delivery, work and storage. Host dispatches Engine and Transport calls |
| Loader::close, Drop | close retires all pending exchanges and cache entries. Host releases backing storage |
| faults::Action (Answer, Unreachable, Dropped with status and headers, Pass), Row (prefix, method, action, after, park, times), Clone and Debug | Tagged input rows and opaque replies. K owns matching, counts and due times |
| faults::Faults, new, Default, clock, pass, hits | faults table owns ordered rows, armed flags, clock and counters |
| Faults::start, abort, take_started, take_aborted | fault_start, fault_abort and ordered transfer of work and cancellation handles |
| Faults::settle, release, Settled (completed, parked), Default and Debug | fault_settle and fault_release. Transport owns pending rows until transfer. Parked observations borrow identity |
| Loaded<E,C>, engine, loader, faults, new, with_turn_count | loaded session owns loader and fault state. Caller supplies engine and optional absolute count callback |
| Loaded::retained_refused_len, set_now, now, settle | history length, clock and settle actions. Loaded owns the clock and refusal log |
| Loaded as Engine, Capability = Exchange, info, deliver, take_work, take_cancelled | exchange view and drive actions. K decides whether to record a refusal or retry the pump |
| turns, next_turn_index, forget_turns | history merge, absolute indices and prune. K owns retained refusal positions and pruned counts |
| post, run, sync, resize, refuse, acknowledge, completions_held, take_revision, open, url, KeptAnswers::open_kept, take_kept | Direct engine calls without loader state. Rust trait forwarding |
| launch::requests, resolve, guard_safe_pre_url | requests, resolve, guard_safe. K evaluates rows, applies guards and emits request bytes. Plan and router supply declarative input and top entry |
| exls::EXLS_MAGIC, EXLS_VERSION, EXLS_MAX_BYTES, EXLS_MAX_HEADERS, EXLS_MAX_BODY_BYTES, EXLS_FLAG_HAS_ROUTE_GUARDS, EXLS_FLAG_HAS_ROUTE_DEPENDENT | EXLS wire constants. K owns limits and flags |
| exls::ExlsRow (method, url, headers, body), ExlsManifest (flags, plan_sha256_prefix, pre_url_rows), Clone, Debug, PartialEq, Eq | Ordered row fields and manifest header. K checks ranges. Host materializes, copies, displays and compares Rust values |
| ExlsManifest::has_route_guards, has_route_dependent | flag tests on the manifest value |
| exls::encode_for_plan, encode, decode | plan selection, encode and decode. K publishes bytes or a refusal. Caller owns the backing loan |
| exls::sha256_bytes, sha256_prefix_8 | sha256_bytes and sha256_prefix_8 over base snapshot 002. Private stack state |

Oracle and adapter scaffolding initially contain zero lines. They never
count as ported code.
