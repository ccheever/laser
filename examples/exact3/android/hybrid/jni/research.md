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
Add that input to the actual VM query.

## Baseline

The first cold `/usr/bin/time -l ./check.sh bench` reported 985300992
bytes maximum RSS including build processes. That number does not
measure conversion allocation alone. See oracle/bench.tsv for paired
raw timings, rotated after one warmup. The bare ABI reuses 256 bytes.
The allocating adapter lends twice the UTF-8 chunk size and grows a
result vector. Rust collects directly into a vector. The adapter adds
copying and calls across the ABI. Timing is exploratory.

The added SDK minimum killed the surviving comparison change.
The follow-up mechanical sample rejected all 120 edits.

Median times per 200,000 inputs were 7,668,542 ns for Rust, 3,757,083 ns
for the reused ABI loan and 8,209,542 ns through the allocating adapter.
All produced 1,450,000 units per sample. The allocating comparison
was slower. These observations do not establish parity.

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
