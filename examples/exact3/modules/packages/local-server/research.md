# Local server study

The first decision tested is HTTP Host matching. The corpus starts with
the accepted and rejected lists from callback_tests.rs, then adds port
extremes, empty and malformed suffixes and 24 deterministic pairs.
A port equality inversion changes 43 of the 83 answers. The pinned base
005 ascii and radix files supply case folding. The standalone Rust timing
driver compiles the unchanged host_is_loopback body with rustc -O and
compares the generated native binding on identical inputs. Each pair
alternates order. Peak RSS from wait4 includes process launch. Neither
arm allocates in this loop. This measures no listener I/O.

## Parsing and effect planning

Address parsing and wire data use byte offsets. K performs UTF-8 validation,
lossy recovery, Unicode trimming, SHA-1 and base64, last-wins header insertion,
duplicate query refusal, constant-work comparison for equal-length nonces
and response assembly. The SHA-256 constructor in Rust discards its value.
The K handshake computes only the digest that contributes bytes. Base 006
supplies scalar validation, whitespace, comparison, radix and base64.
Sorted offset rows avoid per-field allocation inside K, at the cost of
quadratic shifts on reverse-sorted queries. No claim of timing resistance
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

The query change makes an extra empty pass as detailed in
mutation-survivors.tsv. The two response changes were real misses.
The general responder has its own status writer, separate from OAuth.
Adding exact 200, 400, 404 and fallback lines rejected both changes
in the repeated five-fault sample. Sampling is limited to five faults
per implementation file or all available faults for shorter files.
The adapter skip control substitutes false for its Host call and
requires the named Rust test to fail at runtime.

## Timing and memory

See baseline.json for the eight alternating pairs of 800,000 Host checks
on the same eight inputs. Every arm accepted 500,000. Median elapsed
time per call was 129.52 ns for optimized Rust and 73.07 ns for native
K including the generated binding. Rust peak RSS was 1,872 KiB and K
measured 1,888 KiB. K lost one pair. Large scheduling noise and
the absence of an integrated timing control preclude a performance
claim. Peak RSS here says little about the head buffer, ordered maps
or worker stacks. K requests the entire head budget plus one chunk
up front. Rust starts with one chunk and grows as needed.

## Evidence boundary

The final split run combined the per-file mutation scans using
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
were run again against base 006. The final sampled faults are recorded
in oracle/mutations.tsv. This is a sample, leaving untested faults.

The shared fixed-width record support does not carry a callback, a
borrowed Rust resource, a generic serializer or the caller's live
ModuleDoor. The K controllers therefore pass scalar effects and slices.
The generated ABI cannot present the original C or JNI pointer signatures.
The driver also retains the host's locks and storage for error values.
No shared record was duplicated to join these programs. The unmodified
schema snapshot includes a trailing blank line in fields.lsrk. This is
the one warning from git diff --check against the coordinator branch.

The native Lean run on base 006 approved 395 sites and kept 320
run-time checks. The generated library source and compiler binary
digests match evidence.json. The post-merge npm run check exceeded
its 60-second budget. Running its components separately passed the
seven budget categories, 22 cap tests, issue format and all 1,673
references in 271 LLP documents. No whole-server timing or independent
review was performed.
