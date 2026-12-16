# JNI port study

## SDK and shaper lookup

The reference is the Android-only module exposed under cfg(test) in
a disposable package. The table double records class and field lookups,
exception sampling, clearing, releases and the returned result. A null
field short-circuits sampling. For a shaper, delete the class before
sampling the field exception. For an SDK read, retain it until after the
value or failure. The caller keeps the returned shaper reference.

The first three-arm run failed test_ah_jni_trace (5/6). The replacement
also failed ah_vm_policy with left 9223372036854775808 and right 0.
The previous Linux x86-64 vectors chose the second argument on an equal
max. On this arm64 host Rust returns positive zero for opposite signs.
Trace tags 14 and 18 preserve the respective captures. Each run
checks the current host against Rust and imports the other capture.
The first 40 dispatch mutations left one survivor at SDK i32::MIN.
The new boundary input now goes through the VM query.

## Baseline

The first cold `/usr/bin/time -l ./check.sh bench` reported 985300992
bytes maximum RSS including build processes. That number does not
measure conversion allocation alone. See oracle/bench.tsv for paired
raw timings, rotated after one warmup. The bare ABI reuses 256 bytes.
The allocating adapter lends twice the UTF-8 chunk size and grows a
result vector. Rust collects directly into a vector. The adapter adds
copying and calls across the ABI. Timing is exploratory.

Median times per 200,000 inputs were 7,668,542 ns for Rust, 3,757,083 ns
for the reused ABI loan and 8,209,542 ns through the allocating adapter.
All produced 1,450,000 units per sample. The allocating comparison
was slower in all nine pairs. Its median paired time increase was
11.86%, ranging from 3.59% to 16.76%. These observations do not
establish parity.

The separate allocation run used the same 200,000 strings and
counted successful Rust global allocator calls, including reallocations
at their full new requested size. Rust requested 5,500,000 bytes over
350,000 calls with 36 peak live bytes. The K adapter requested
7,400,000 bytes over 400,000 calls with 74 peak live bytes. The
direct K ABI used a reusable 256-byte stack destination with no Rust
heap calls. Live Rust heap bytes returned to zero after each arm.
These results exclude stack use, allocator metadata, any foreign
allocator and VM allocations. See [raw counts](oracle/memory.tsv).

## Clipboard and palette

The static plan from deadlines.rs boots the real session. JNI tests
compare the active ticket before and after finish, the stamp write
including a pending ticket, allocation refusal, exception checks and
the first and repeated palette verdicts. The adapter also compares
refusal text. An initial control bypass_ah_handle_dispatch passed
because clipboard used the handle check inside K. The new control
exercises the direct ABI forwarding used by the session, gesture,
layout and window guards. Five admission patterns come from the
reference source, including sign extension for Java ints.

## VM lifetimes

The shared K guards and controllers now drive actual ScopedEnv, measurer
construction and drop, and wake lookup, call and release in the host
adapter. The 28 lifetime vectors include null replies with successful
status, a failed transient attachment and double exception sampling.
The first adapter build needed a JMethodId annotation (Rust E0282).
The rebuilt adapter passed 60 tests and all 28 bypass checks. The
borrowed VM addresses in the double cannot establish ART thread safety.

## Byte loans

The 23 byte-array vectors record null and negative lengths, allocation
and pin failure, exact region bytes and JNI_ABORT release. K owns the
generation, ticket, length and state of each loan. A private test
retries after a short allocation, injects four stale replies and
cancels after acquiring the pointer. The synchronous adapter allocates
one slot on the stack per call and never shares an outstanding pointer.
The VM still performs the pin, copy, release and exception operations.

## Strings and object arrays

Read loans now invoke the lead's strict UTF-16 decoder. The adapter
splits large loans between scalars before crossing the ABI. Outer
array and nested string requests have separate cursors. Replays cover
a null item, failure after allocation and failure after setting an
element, including the released local references. These doubles test
the call sequence and the region contents visible through the shim.

## Boot, dispatch and publication

The interface vectors cover optional kept, bytecode and navigation
state, required empty bytecode, back visit zero, deadline buffer
length, HTTP status truncation, failure kind clamping, height handles
and the order and widths of double and long regions. The harness
extracts predicates and slot counts from the pin. That is weaker
evidence than observing a real display update.

The first wider mechanical run printed “the command does not pass on
the unchanged copy” because the mutation workspace omitted lead/utf16.
The sweep now copies lead and requires a fresh nonempty result per
file. The next sample left four survivors. Tests now check that an
allocated array has zero committed bytes before the region write,
a second palette refusal is terminal, the unsigned sign boundary
clamps and an unknown output kind has no regions. All 240 sampled
faults were then refused.

## Runtime verification and limits

The control that changed `space<loan[2]` to `space<=loan[2]`
made the test driver repeat an exact-size reservation. The first run
was stopped with “RuntimeError: unconfirmed if space<loan[2]: return 1
-> if space<=loan[2]: return 1”. The replay now requires the next
status to be pending as soon as the exact space is provided. This
checks progress before issuing any further operation.

The separate JVM invocation returned “Android JVM test unavailable
(exit 77): javac >= 17 required (found None)”. The Kotlin compiler
and Android 36 jar were also absent from the test discovery paths.
Neither Android journey ran. No Java VM or platform equivalence is
claimed. A Cargo metadata scan of the pinned workspace found no
dependent to use for rung 3.

The scratch capture uses the pinned function bodies or extracted
expressions and the cfg(test) module arrangement in oracle/setup.py.
The highest-risk differences are handle lifetime across callbacks,
platform exceptions at unobserved points, unbounded foreign buffers
and interactions between feature-gated providers. The byte request
identity covers a single transfer slot. Host object lifetime remains
a precondition. UTF-16 conversion is the only measured timing workload.

The combined release linked 164 inputs from 14 groups. Both builds
reported 4,139 approved Lean sites and 3,088 residual. The combined
adapter kept the original integration test files unchanged and passed
178 tests with 12 ignored. This is an integration smoke test. Only
the separate JNI doubles cross the gated platform entry points.
No additional external crates or private implementations of sibling
providers were introduced. Shared K modules, the lead decoder and
the parent scene and base copies are reused through the join.

One proposed directed fault gave “unconfirmed if call.handle==0 or
call.mode>4 -> if call.mode>4” with 10/10 passing. That deletion is
equivalent for admitted modes. The shared function returns the input
handle or zero, so an input of zero cannot produce a nonzero result
through either branch. The replacement control removes the positive
sequence requirement on flight acknowledgement. It changes the
verdict for a live handle at sequence zero.

## Initial audit

The isolated check recorded 368 vectors. Six were the saved x86-64
maximum cases. Ten K tests passed on optimized native, checked native
and Pilot. The wasm32 replay also passed. Both release builds approved
212 of 289 sites with Lean, retaining 77 runtime checks. One million
seeded iterations compared each of UTF-16, refusal messages, aborted
frames and decimal conversion.

The reference suite passed 191 tests, the adapter passed 190 and
each ignored 12. The capture has one extra generator. The two suites
matched all original test names and outcomes. The 35 bypass checks
cover 27 exported boundaries, with additional operation-specific
controls. The final audit rejected 39 directed faults and all 240
mechanically selected mutations. The tests cannot qualify Android
entry points on this host. All eight source rows remain partial.


## Joined provider checks

The joined package uses the providers installed by the parent bridge.
Its original integration files are compared byte for byte with the
pin. A replacement answer must produce a failed test by name and
that same test must have passed in the positive run. The isolated
binding check also requires the original Rust case to pass with
the identical fault selection. The receipt lists provider exports
separately from directly exercised JNI bindings.

The first pass after adding the gesture test stopped with
`inspect changed trace`. The original emitted three new cases for
UTF-16 and decimal conversion of the wire ID 14 and the full unsigned
node ID. They are in oracle/added-vectors.txt and the full capture.
Removing those lines must recover the original 368-case SHA-256.
All subsequent checks compare the entire capture with the new corpus.
Only the new delivery unit required another mutation sample. Its
13 generated changes all failed. An earlier attempt to reinstall
navigation after the parent bridge failed on a missing flight marker
because the bridge already handles that replacement.

## App and window lifetime

The ready registration state corresponds to an AndroidApp carrying
the engine's Arc. Until the window adapter installs the shared
registration and hook controllers, oracle/window.py applies them to
the private host copy of the constructor. Both Android and host entry
points reach the same constructor. This adapter preserves the public
Arc and adds the constructor kind only to the private continuation.
The provider returns a borrowed engine to the requested hook once.
The failure fixture uses both hook kinds and observes a single call
and the original refusal. This exercises ordering on a host. The
Android-only installation of the Java shaper still needs a VM.

The joined run builds the engine registry and routing library on
both targets and copies the engine manifest and lockfile before the
registry is installed. No test depends on the scratch paths remaining
between runs.

## Four-word layout loan

The shared loan kinds cover strict and optional strings, bytes,
integers and object arrays. A layout sample requires four raw IEEE
words. Its own controller gates the length call, sampling and region
write. K now selects whether to request timing before observation.
The engine keeps its previous animation if transition lookup fails.
The rejecting curve test samples the previous transition at its
midpoint and inspects the exact four values. The generated rectangle
comparison uses the original Rust component order with no numeric
conversion, including signed zero and NaN payloads.

The first focused Wasm attempt reported that the requested trace
was not a function. The runner looks up test_ah_geometry_trace.
The exported test now has that name. Both focused cases passed
and the sweep rejected 40 of 40 sampled mutations. The only files
researched with new sweeps in this pass were delivery and geometry.
The earlier samples retain the exact source and historical vector
checks described above.
