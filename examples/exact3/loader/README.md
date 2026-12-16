# exact-loader in Laser K

This experimental port targets Exact3 fa6a2bcc. The Rust checkout stays
unchanged. K owns the session transitions, cache content, history,
fault scheduling, wire codec and launch evaluation. The standalone
library still needs the host for live Engine and Transport values.
K decodes the plan bytes, derives the launch rows and reads route
metadata on native64 and wasm32.

## K consumers

[EXPORTS.md](EXPORTS.md) lists the stable K records for Loaded, Faults,
Loader, Exchange and Request, the engine shell loan and the operations
on the loader's actual history, pending queue, group and waiter tables.
Run `python3 -B oracle/stage_shared.py DEST` in this directory to stage
the production modules in a new directory. The cross-crate clients in
shared/tests use the Apple session and exchange stores and Android
outbound packet and ID providers. Those providers in oracle/consumers
are test fixtures. The engine's CeEngine definition and shell operations
in vendor/engine/core-engine are production dependencies.

Run `./check.sh shared` to check the staged modules without Rust.
The default check runs this too and records the results under
`shared` in evidence.json. This tests consumer-facing K APIs separately
from the Rust integration. On Clang 18 the Wasm build uses the layout
group's bulk-memory wrapper to lower overlapping record copies.
`shared/mutations.tsv` records the new seed-1 samples. To reproduce
a sample, set NAME to loaded, request or exchange and run

```sh
kmutate "shared/loader_$NAME.lsrk" --root . --run "python3 -B oracle/shared.py $NAME" --seed 1 --max 40 --jobs 1 --out "$OUT/$NAME.tsv"
```

The check verifies the recorded inputs and each equivalent survivor.
A different compiler marks the sample historical. After reviewing new
runs, `python3 -B oracle/shared_gate.py --capture "$OUT"` reads the three
reports and regenerates the ledger and its input hashes.

## Reproduce

Run `./check.sh` from this directory. Set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE in the environment.
Use a writable build directory outside the checkout. The full check
needs the pinned Rust tree, a populated offline Cargo cache, the pinned
RUSTUP_TOOLCHAIN, Python 3 and Node. CC and AR default to clang and ar.
For an exported Rust tree supply EXACT3_PIN. For the compiler supply
K_PIN or its alias LASER_PIN. The evidence pairs this environment
value with a hash of the binary and the output of `rustc --version`.
Cargo reports the release dependencies through JSON artifact messages.
The loader, launch and plan decoder share base 007. The check compares
vendored files against published snapshots in the checkout and prints
each match. Standalone exports use the published 007 SHA-256 values.

The check builds native64 and wasm32, regenerates Rust vectors, runs
three-arm tests and wasm, compares traces, runs integration and checks
mutations. The seeded native driver compares a million inputs each for
URL admission, URL resolution, header parsing, EXLS encoding and decoding.
It compares header rendering in every header case and string escaping on
all Unicode scalar values. A separate million-input test compares
native plan admission and selected decoded fields. Four more suites
compare a million GraphQL documents, a million launch expressions,
a million resource lists and a million static page lists. Comparisons include
public error bytes where the loader returns them.
NaNs are classified as nonfinite before JSON encoding. There are no
floating output payloads to compare. Signed zero is preserved as input.

The check writes the new evidence.json, detailed logs, generated
sources and scratch workspaces under CARGO_TARGET_DIR/loader-check.
The version in this directory is a snapshot of a successful run.
All instrumentation and adapter overlays stay in the build directory.

Run `./check.sh build` without a Rust checkout. This builds the loader,
launch and the shared plan reader on native64 and wasm32. Node runs
the wasm plan reader on a committed EXPL fixture and passes its output
to the loader for launch derivation. It also checks the guard and page
lookups. The full check compares the fixture with Rust's encoded plan.
`./check.sh bench` prints raw prefix1024 pairs
with a separate peak RSS probe per implementation. See research.md for
the measurements, negative controls and limits of the checks.

The default check also runs the focused K boundary suites. It requires
specific tests to fail for eight audit mutations. Seven additional
public probes compare conditional headers and delivery counts across
the Rust and K implementations, including at the maximum timestamp.
Use `./check.sh bounds` to replay only these tests and
`./check.sh mutate` to run kmutate and verify both mutation ledgers.
Use `./check.sh all` for the default check followed by the full mutation sweep.
The focused checks use the local K sources and committed vectors without a Rust tree.
For each file, oracle/mutate.py joins the transitive declarations needed
by that file's tests in the trial copy. It builds with Lean for wasm32
and checks every test export in Node. The full integration gate uses the
whole production modules. The earlier root ledger covers all 18 local K files at compiler 91ed8193, with up to 64 samples per file. The records in types.lsrk contain
no seedable operations and run the URL suite as a baseline.

## Interface and ownership

K function names below omit the `loader_` prefix. Constants use `LOADER_`. Operations on a session have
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
| Exchange, info, failure, Clone, Debug | token, session, life, failure and complete. K writes the four-word shared cell. Host clones handles and materializes CapabilityInfo and Reply |
| DEFAULT_CACHE_BYTES | DEFAULT_CACHE_BYTES constant. Session owns the byte limit |
| Loader<C>, new, with_cache_ceiling | init creates the session. K owns group and waiter slots, the ready queue, cache, id allocation and limits |
| Loader::complete | complete admits one completion, records invalidation and enforces the bound |
| Loader::pump | dispatch and pump drive cancellation, ready and held queues, delivery, work and storage. Host dispatches Engine and Transport calls |
| Loader::close, Drop | close retires all pending exchanges and cache entries. Host releases backing storage |
| faults::Action (Answer, Unreachable, Dropped with status and headers, Pass), Row (prefix, method, action, after, park, times), Clone and Debug | fault_action and fault_message. K selects the tag, reply slot and header span and writes network errors |
| faults::Faults, new, Default, clock, pass, hits | faults, fault_clock and pass own ordered rows, armed flags, clock and hit counters |
| Faults::start, abort, take_started, take_aborted | fault_start, fault_action, enqueue, queue and transfer own work and cancellation order |
| Faults::settle, release, Settled (completed, parked), Default and Debug | fault_settle and transfer. Transport owns pending rows until transfer. Parked observations borrow identity |
| Loaded<E,C>, engine, loader, faults, new, with_turn_count | loaded session owns loader and fault state. Caller supplies engine and optional absolute count callback |
| Loaded::retained_refused_len, set_now, now, settle | History header, clock and drive. Loaded owns the clock and refusal log |
| Loaded as Engine, Capability = Exchange, info, deliver, take_work, take_cancelled | Exchange view, drive, record and outcome. K decides whether to record a refusal or retry the pump |
| turns, next_turn_index, forget_turns | turns, next, engine_from, prune and discard. K owns retained refusal positions and pruned counts |
| post, run, sync, resize, refuse, acknowledge, completions_held, take_revision, open, url, KeptAnswers::open_kept, take_kept | Direct engine calls without loader state. Rust trait forwarding |
| launch::requests, resolve, guard_safe_pre_url | plan_begin, plan_step, path_offset, top, resolve and guard_safe. K evaluates rows, applies guards and emits request bytes. The native plan_adapter_decode reads EXPL. derive, expression and readonly select the launch rows. plan_semantics_lookup reads page lists and guard IDs. K location and route select the top entry |
| exls::EXLS_MAGIC, EXLS_VERSION, EXLS_MAX_BYTES, EXLS_MAX_HEADERS, EXLS_MAX_BODY_BYTES, EXLS_FLAG_HAS_ROUTE_GUARDS, EXLS_FLAG_HAS_ROUTE_DEPENDENT | EXLS wire constants. K owns limits and flags |
| exls::ExlsRow (method, url, headers, body), ExlsManifest (flags, plan_sha256_prefix, pre_url_rows), Clone, Debug, PartialEq, Eq | Ordered row fields and manifest header. K checks ranges. Host materializes, copies, displays and compares Rust values |
| ExlsManifest::has_route_guards, has_route_dependent | flag on the manifest value |
| exls::encode_for_plan, encode, decode | plan_begin, plan_step, derive, plan_flags, plan_row, encode, decode and exls_message. K publishes bytes or a refusal. Caller owns the backing loan |
| exls::sha256_bytes, sha256_prefix_8 | sha256_bytes and sha256_prefix_8 over base snapshot 007. Private stack state |

## Storage and adapter boundary

* The session loans are a group slab, waiter triples, an ordered queue
  of wire ids, the cache book and an interned key pool. K allocates
  slots and returns a grow request before publishing a flight. A fresh
  drive borrows them exclusively. The caller must pass zeroed storage
  at initialization and must preserve returned metadata between calls.
  A completed public operation can be checked with `loader_valid`.
  K checks debug observations in `loader_view` and `loader_cache_check`.
  The adapter maps the returned refusal and group ID to a Rust panic.
* The book accounts body and header bytes. A published entry owns one
  K-packed byte loan. K chooses its length, contents, generation,
  recency and retirement. The host supplies the backing allocation on
  request. An in-flight response retains the original Rust buffer until
  K requests transfer to the last waiter. This preserves pointer identity.
* The fault owner selects a row, decrements its remaining uses and
  transfers queue entries by opaque slot. Four words encode each action
  as a tag, status or reply index, and a span of header bytes. The host
  supplies Work and Reply buffers, the Engine, clock observations, turn
  counter, callback execution, Rc handles and backing allocations. K
  owns exchange transitions and public failures. The adapter flattens raw
  UTF-8. K quotes EXLS fields and dropped header tuples with the
  committed table regenerated by oracle/unicode.rs. K owns refusal indices,
  ticket, verdict and URL storage. K tells the host which engine turns
  to request and how to merge and prune them.
* K validates the pinned EXPL envelope and controls guard checks,
  resolution, admission and publication. The shared K decoder
  reads the native integration's EXPL inputs. A constructor in the
  scratch exact-plan crate converts the accepted fields into Rust's
  typed Plan. K derives eligible rows directly from the shared decoder's
  table cells. Each resource gets its own bytecode, node and text
  budgets. K walks nested branches with explicit frames, selects the
  declared source and builds a typed expression graph. It appends
  missing default headers and discards the set on the ninth row.
  Rust materializes the returned row fields for the public interface.
  The host flattens the typed row into indexed spans and postorder
  nodes. K constructs both route tables, evaluates the row and produces
  the URL, body and cacheability. Ordinary UTF-8 input arrives from
  Rust strings. Untrusted EXLS text is validated by K.
  `loader_exls_limit` checks u64 lengths before conversion. The generated
  bindings reject slice lengths beyond u32. A single loan must fit this
  limit. Lengths in refusal text retain all 64 bits.
* The production overlay permits unsafe Rust only for generated
  bindings. The temporary observer also reads thread-local C counters
  to reject an early return of the correct answer at every adapter
  call site in oracle/sites.txt. It restores the source and links the
  uninstrumented libraries for the integration gate.
  The adapter copies the public declarations and keeps test-only
  observations for the reference's white-box tests. Test seeds are
  explicit parameters. Normal integration calls use seed zero.
  This scaffold exercises the native Rust interface. It does not
  provide a Rust no_std build or make the raw internal ABI safe for
  arbitrary caller-written session tables.

## Size

The 2,874 lines of local production K exclude vendored files and the two-line Unicode table. Scaffolding
consists of 1,841 lines of Rust oracle and benchmark code, 1,985 lines
of Rust adapter including typed projections, 3,725 lines of K replay
helpers and 941 lines of Python, C, shell and JavaScript. These counts
exclude generated bindings, the unchanged Rust tests and scratch-generated vectors.
No scaffolding counts as ported code.
