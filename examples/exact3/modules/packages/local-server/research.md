# Local server study

The first decision tested is HTTP Host matching. The corpus starts with
the accepted and rejected lists from callback_tests.rs, then adds port
extremes, empty and malformed suffixes and 24 deterministic pairs.
A port equality inversion changes 43 of the 83 answers. The current base
007 ascii and radix files supply case folding. The standalone Rust timing
driver compiles the unchanged host_is_loopback body with rustc -O and
compares the generated native binding on identical inputs. Each pair
alternates order. Peak RSS from wait4 includes process launch. Neither
arm allocates in this loop. This measures no listener I/O.

## Parsing and effect planning

Address parsing and wire data use byte offsets. K performs UTF-8 validation,
lossy recovery, Unicode trimming, SHA-1 and base64, last-wins header insertion,
duplicate query refusal, constant-work comparison for equal-length nonces
and response assembly. The SHA-256 constructor in Rust discards its value.
The K handshake computes only the digest that contributes bytes. Base 007
supplies scalar validation, whitespace, comparison, radix and base64.
The first version shifted sorted rows for each insertion. The revised
version heapsorts offset rows, then walks equal-key runs. Query parsing
records the earliest repeated offset across runs. General HTTP compacts
the rows and keeps the last value. Names and values stay in the byte
loan. This avoids quadratic shifts for reverse-sorted input. No claim of timing resistance
of the compiled nonce comparison.

Transport decisions use explicit statuses. Poll interruption, wake priority,
HTTP retries, recall of the active connection, publication of OAuth ids and
queue consumption are separate transitions. Door and schema boundary files
are vendored unchanged as interface references. Real door, schema and
doubles objects belong to the calling Rust tests. The admission predicate
comes from doubles/session.lsrk. No local fork of their types is used.

## First integration

The scratch overlay replaces all five implementation modules, restores
the inline wake tests verbatim and leaves the other five test files
unchanged. The first run passed 37 unit and 3 exhaustion tests plus
8 enabled auth-session tests. Its hourly Swift adapter test is ignored
upstream. Failure and cleanup paths include a refused delivery waking a
queued close, a failed wake write, shutdown during a read, and an idle
stop at the descriptor limit. The deliberately broken reference controls
in the tests still run as written and in some cases never invoke the
adapter. They are evidence about test sensitivity only.

Remaining Rust work includes the ABI carriers, generic serde derives,
conversion of immutable schema bytes to ModuleSchema, conversion between
typed JSON values and borrowed fields, formatting Debug error details,
allocation of backing buffers, the physical socket and thread resources,
synchronization and effect drivers. This is mixed integration. The
test count alone cannot establish full K ownership.

## Validation and misses

The Rust harness links the unmodified crate in an offline locked mirror.
It harvests the Host corpus from callback_tests.rs. It calls the published
validators, handshake, query, FFI, reducer, schema and live server, and
records ordered replies and counts before and after cancellation and
refusal. For private parsing only, the harness includes verbatim source
ranges from callback.rs and lib.rs in a separate module. No Rust input
is needed to compile the K library. The schema bytes in schema.lsrk are
the committed immutable descriptor, checked against the Rust result.
The oracle assembles the expected response wire from the original
decision and protocol constants. It does not independently validate
every header against a captured TCP stream.

The generated comparison runs one million seeded iterations. Each
iteration checks a bind literal, a Host value, a pipe name, a path,
an IPv4 or IPv6 origin, a redirect, a WebSocket key, a query, a general
request head and an OAuth decision with response bytes. This exercises
short and malformed text, truncation, repeats, Unicode, port boundaries,
all byte values and both replay states. It leaves the following questions
open. The physical buffers and u32 ABI cannot demonstrate parity above
4 GiB. The socket tests exercise local macOS behavior. They cannot prove
the same timing under pressure, simulate every scheduling order or
establish Windows behavior.

The first 83-vector pass used an isolated Rust function while Cargo built.
The linked harness produced identical answers. A first replay launched
from the wrong working directory and reported
`failed to read replay.lsrk: No such file or directory (os error 2)`.
The runner now binds its temporary directory at call time. The first
Wasm queue trace failed with LSR0105 on a mixed-width shift. Widening
the shift count explicitly fixed it. The initial combined generator
build failed with `error[E0425]: cannot find function bytes in this scope`
after adding live traces to main.rs. The generator and harvester now
include just common.inc.rs.

kmutate initially found the following survivors.

```
query.lsrk:81    <  -> <=   while pos<s.len
response.lsrk:41 == -> !=   status==200
response.lsrk:42 == -> !=   status==400
```

The old query change made an extra empty pass that produced no row. The two response changes were real misses.
The general responder has its own status writer, separate from OAuth.
Adding exact 200, 400, 404 and fallback lines rejected both changes
in the repeated five-fault sample. That first scan used up to five faults per file.

## Timing and memory

See baseline.json for raw samples.

Eight alternating pairs of 800,000 Host checks accepted 500,000 inputs
in every arm. Median times per call were 307.76 ns for Rust and 165.27 ns
for K including its binding. Peak RSS in KiB across runs was
1,872 for Rust and 1,872 for K. K was faster in 6 of 8 pairs.
Process startup contributes to RSS. These samples on a loaded machine do not measure server throughput,
stack usage of workers or listener setup.

## First integrated run before STEER

The first split run combined the per-file mutation scans using
`./check.sh collect`. The live gate checked 271 reference vectors and 12
private tests on each of the three test arms and on Wasm. A separate
port-equality mutant failed 47 of the 283 cases. The integration overlay
recorded 35 local-server tests with completed K calls, including two
descriptor-limited child reruns, and three auth-session tests with calls.
The normally ignored Swift adapter case passed in a separate invocation
of the same dependent test binary. Other auth-session tests exercise
independent behavior. Controls for
accepting every Host, keeping the last duplicate, resetting the read
deadline, polling while idle and connecting to wake never enter K.
Their good counterparts exercise the same corpus or client under K.

Two partial source rows report integrated evidence for the FFI status
and wake controllers only. Three mixed source rows stop at differential
evidence because higher-level binding code still constructs typed values,
formats errors and holds state. Five test rows report the corresponding
integrated inputs. No complete source row or whole-crate replacement is
claimed. There is no stand-in for an absent Exact3 port. The live door
boundary remains Rust. Review and platform work remain with the coordinator.

## Snapshot and host limits

After merging the coordinator branch, I refreshed the vendored base,
door and schema files. Only radix and codec changed in the joined library.
I compared the source selected by the mutation runner before and after
the update, including the test functions. All 13 selected programs were
byte-identical. The runner does not reach the changed hex parsers through
this crate's percent decoder. The integrated checks and timing samples
were run again against base 006. The updated sample appears in oracle/mutations.tsv.

The shared fixed-width record support does not carry a callback, a
borrowed Rust resource, a generic serializer or the caller's live
ModuleDoor. The K controllers therefore pass scalar effects and slices.
The generated ABI cannot present the original C or JNI pointer signatures.
The driver also retains the host's locks and storage for error values.
No shared record was duplicated to join these programs. The unmodified
schema snapshot includes a trailing blank line in fields.lsrk. This is
the one warning from git diff --check against the coordinator branch.

The initial native Lean run on base 006 approved 395 sites and kept 320
run-time checks. Current measurements appear in evidence.json. The post-merge npm run check exceeded
its 60-second budget. Running its components separately passed the
seven budget categories, 22 cap tests, issue format and all 1,673
references in 271 LLP documents. No whole-server timing or independent
review was performed.


## STEER follow-up

The environment supplies the compiler commit. The runner records it
alongside the executable digest and the output of rustc --version in
evidence.json. The silent findings report had no entry for local-server.
The joined code passed the duplicate scan and the compiler's unresolved
name checks. There were no f32 expressions, signed 64-bit slices or
arena allocations in this implementation. The largest local K array
in a test is 16,385 bytes. The largest implementation array is 320 bytes.
The pipe prefix and map oracle both compared variable needles. A pipe
with a one-byte prefix mismatch and a wrong map of the right width
now exercise those cases through base_compare. The new build checks
every vendored base helper against the latest snapshot.

### Ownership by file

* wake.rs selects the platform backend, ephemeral port, peer check,
  retry after releasing a foreign peer, wait timeout, wake byte,
  half-close order and readiness result in K. The socket shim issues
  the requested system calls. Rust's HalfClose trait carries the host
  operation, including the unmodified test implementation that rejects
  writes. Runtime evidence includes the pair under descriptor exhaustion.
* ffi.rs passes pointer presence and primitive fields to K. K validates
  signed JNI ids and narrowing, selects lock recovery, sets the three
  record words only on success and requests destruction of a live slot.
  Rust maps the status tag, transports pointers and holds guards.
* lib.rs now runs the open responder through a two-word continuation.
  Failed parses skip invocation, success consumes it once and later
  refusal cannot invoke it again. K also asks to release both tables
  and unlink a removed Unix socket. The public LoopbackHttpRequest
  serde implementation, ModuleSchema construction from K bytes and the
  reducer's Json map updates still depend on Rust.
* callback.rs uses a K read, evaluate, send and reply sequence. Failure
  of a channel send cannot consume the nonce. K builds path diagnostics,
  thread names and timeout messages. Rust still supplies Debug spelling,
  OAuthCallbackHit serde, foreign handles and the real clock and channel.
* server.rs stores queued operations as six words and an indexed byte
  loan. K chooses the payload per tag and emits a field stream for
  admission and reply. Rust still constructs the live door's typed
  values, holds replies and formats foreign error detail.

Only wake.rs and ffi.rs meet the host-shim ownership rule. No claim
covers live Windows poll behavior or arbitrary lengths beyond the u32
slice ABI. The serde derives in the adapter count as Rust work. A byte
JSON port alone cannot implement the caller's generic serializer or
alias the caller's borrowed ModuleDoor.

### Misses and controls

The revised mutation campaign initially reported these survivors.

```
query.lsrk:56    rows[i*3]!=rows[j*3] -> false
query.lsrk:100   at!=j -> true
server.lsrk:61   family==6 -> false
```

The first changed the tie break for two empty header names with equal
end offsets. The new Rust vector sends a nonempty value followed by an
empty one, then Host. The last empty value wins. The second adds a
self-copy. When at equals j all three offsets are copied in place. The third substituted
the IPv4 origin width for IPv6. The new direct preflight test exercises
both limits and one byte past each. The repeated samples rejected
both behavior changes.

Five test-only bypasses in the scratch binding return early from
ls_authority, ls_pipe, ls_jni, ls_poll and ls_admit. Each must fail a
different original Rust test, with the function observed in the
corresponding positive run. This checks one entry per module. It does
not establish sensitivity of every call site. Five unrelated seeded
controls from the original test suite still intentionally run Rust only.

The mutation command joins the copy's K and selects the transitive
call graph reached by tests involving the target source. Each unmodified
copy must first pass. Split collection checks a digest of that selected
program, the compiler pin and sample size, as well as each changed line.
The first HTTP scan was repeated because the additional header vector
changed the selected program. The sample uses 40 faults on each of the
FFI and wake controllers and up to five on each other implementation.

## Clean checkout and limits

The check writes its joined source, generated bindings, Rust overlay,
test traces, mutation reports and evidence under the target directory.
The full command starts two mutation workers. Each exercises the
unmodified copy before trying individual mutations. A missing or
unexplained result fails the gate. The source selection also checks that
each local function is reachable from some selected test. Static
reachability alone gives no credit for a completed binding call.

The local Rust tests must record completed binding calls. The exceptions
are the upstream broken controls. The union of calls also has to cover
each expected binding. The door's delivery error labels have private K
checks only. The unsupported-backend message has private replay and a
supplemental control outside the original suites. The response builder
calls ls_header internally and the generator also compares that binding
directly with Rust. The per-case table distinguishes calls from private
replay.

Before this revision the reducer wrapped the simulated port addition
and the next-id increment. In the pinned Cargo debug profile each
overflows with the panic “attempt to add with overflow”. The example
in oracle/limits.rs catches this payload in both builds. K now returns
distinct tags before writing result words. Invalid host takes priority,
and automatic port assignment precedes the increment. A supplied port
still uses Rust's low 16 bits. The example checks both last successes,
both first overflows, a simultaneous overflow and invalid host at the
maximum id. This comparison covers the pinned checked-arithmetic profile.

K checks table and query counts before conversion. Read length uses the
remaining budget and actual buffer size. Workspace sizing takes a u64
request, checks the input and the expanded length and signals overflow
before allocation. The native binding test supplies a zero-length
mutable table because taking zero elements of a mutable K slice yielded
a shared view. These tests do not allocate multi-gigabyte buffers.
The Rust adapter still cannot expose a single K slice larger than u32.

## JNI audit follow-up

The original JNI test checks multiple exports in one test function.
Taking the union of binding names let a Rust-only port lookup borrow
evidence from a bind or a close. Even checking for any K call within
the lookup would have missed the substitution. The session accessor
still reaches ls_lookup while Rust makes all JNI decisions.

The harness now instruments each exported function in the disposable
overlay. A thread-local stack records completed calls after the generated
status check. A guard closes the frame on return, including early refusal.
The checker requires each expected entry, the operation number passed
to ls_ffi, and the decision sequence for that invocation. The Rust-only
port regression runs the original case against the substitution and
requires a rejection specifically for missing nativeListenerPort calls.
This complements the five existing binding faults, which deliberately
return wrong answers. The trace establishes execution and order. It
cannot alone prove that every result contributes to the public answer.

The sampler stamps include the compiler executable digest as well as
the environment pin. Both are printed during a full check. All ordinary
runner commands receive closed stdin. The native and Wasm stages keep
the environment's tool selection.

## Second audit

The original ordered traces still passed when an adapter made the
expected calls but reconstructed the answer in Rust. To isolate that
case, the integration now alters a completed binding's return or one
output word. A fresh test process sees one fault. The corresponding
unchanged test must first pass and log the binding. A failure counts only
after that fault fires and the named test fails. The original suites
and the additional control binary have separate counts.

The first inventory check reported `AssertionError: {'ls_lookup'}`.
The JNI port entry goes through the session accessor, which calls
ls_lookup indirectly. The inventory now requires this dependency alongside
the FFI and wake exports and their direct adapter calls. The poison,
nonblocking, wake-byte and fallback checks are supplemental. Running
the fallback body under a different name on Unix gives no live coverage
of an unsupported host. See [the response](AUDIT-RESPONSE.md) for the
individual decision faults and the Host regression.

Update 6 permits a function argument inside K. An exported function
taking one still fails with LSR0105. A concrete K target cannot stand
in for the caller's captured FnOnce. Editable shared records and borrowed
arenas can hold K state within a call. Session and door lifetimes cross
calls and include live Rust objects. K already mutates the lent table,
packet and workspace storage. Typed serde, schema, JSON and door
boundaries still keep three files partial.

## Third audit

The Linux reviewer observed no differences in 2,000,214 additional
comparisons. The reviewer also found that correct Rust replies could
replace K on bind refusals, TCP transitions and poll errors. The new
adapter controls exercise those paths. The [audit response](AUDIT-RESPONSE.md)
describes the injected completions. Because these checks cover selected
branches, ffi.rs and wake.rs remain partial at rung 2. The other three
source files still have the typed interface limits above.

Update 7 allows nested numeric rows in local fixed arrays. The new
arrays are limited to 4,096 bytes per function. They cannot hold the
caller's leases or captured callbacks across calls. Large variable
payloads remain in lent slices. The exported callback probe still fails
with LSR0105. The other three probes still fail with LSR0101.

## Current evidence

The update 7 run used `./check.sh reuse`. The update 6 scan inputs and
results are archived in oracle/scan.json and oracle/mutations.tsv.
The collector checked the current program, replay tests and per-file
selections against that archive. It kept the original compiler pin
and binary digest under rung2. The update 7 replay requires a complete
report with exactly the expected test names for each invocation.
An invalidated test cannot satisfy a negative control.

The earlier archive had a stale entry in mutation-survivors.tsv. The
new query guard changed the seed's selection. The check rejected the
unused exception after all 132 sampled faults failed. The current table
has no exceptions. The earlier runs also kept their checkouts unchanged.

Two descriptor children timed out when started together in the next
archive. Both completed separately with the same integrated executable.
The final run serialized the test cases while keeping the original
four-second deadlines, descriptor limits, worker threads and assertions.

The native build approved 448 Lean sites with 388 residual checks.
All 291 Rust vectors and 23 private checks passed on each of native
O3, ASan/UBSan, Pilot and Wasm. The generator completed
1,000,000 iterations, comparing host and address handling,
pipe refusals, callback and redirect messages, response header validity,
WebSocket bytes, query ordering, UTF-8 recovery and the general and OAuth
HTTP decisions. Every seventh iteration also compares a malformed
authority with the exact port an implementation accepting a colon as
ten would compute. That adds 142,858 comparisons. A separate 20,000-pair
reverse-order query matched Rust.

The 13 archived file scans refused 132/132 sampled mutations including 40/40
each for FFI and wake. A separate port inversion broke 51/314 cases.
Allowing a colon as a digit broke three cases. The control binary
refused 47 individual result changes across 15 bindings.
Bypassing one K call per source module caused five named tests to fail
as required.

The scratch overlay passed 40 local tests, 37 unit and 3 descriptor
exhaustion cases. 35 recorded K calls including the two resource-limited
children. Those calls reached 62 of 65 bindings. Five tests are original
Rust-only negative controls. Auth-session passed 8 enabled cases with 3
calling K. Its ignored Swift test passed separately using the same
integrated binary. This run used macOS arm64. The Linux audit covered
the earlier revision, before the added controls. Windows remains untested.
