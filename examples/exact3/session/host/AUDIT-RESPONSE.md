# Session host audit response

## H-1. Nonfinite clock values

Before changing K, the stock vectors in commit 7f4fb4e34a failed on
clock cases 0, 1, 2 and 4 in Pilot, native O3 and native ASan/UBSan.
The 1.8e305 second input overflows during multiplication. host_ms now
checks the exponent after multiplication and emits JSON null for either
nonfinite field. The test compares the entire row including the newline.
The generated comparison feeds the output of host_work into
host_timing_json. It varies the stage and both clocks independently,
including infinities, NaNs, subnormals, extrema and random bits.

## H-2. Work tags and output space

The private tag and stack test covers byte 12, a map with values in the
key position, and a zero-length output. The stock work vectors include
both signs of the largest finite double, the smallest normal, a subnormal
and negative zero. The separate mutation list includes H3, H4, H6 and H7
and also changes the new exponent check. The malformed work transport
is distinct from the JSON input to a real finish call.

## H-3. Web caller

oracle/adapter/integrate.py enables EXACT_WEB_EDIT_TIMING for the stock
exact-static-web test token_edit_publications, then runs the same test
over the host overlay. It compares ordered stage and work values, the
row shape and newline, and requires finite nonnegative live clock readings.
Skipping start or finish must independently remove the trace. The existing
host and host-engine suites and the fault-injected method replays remain
in the check. An exploratory run of the entire stock token_edits target
also found an unrelated assertion in resident_publications_select_optional_paint_helpers
about the text resident edit helper (0 instead of 1). The integration
claim covers token_edit_publications only. Both real runs produced
1,139 matching records. Both bypass runs produced none. The 315-vector
overlay and all eight separate replay bypass checks also passed.

## Remaining scope

K owns timing decisions and JSON encoding. Rust lends typed Value data,
reads clocks and environment, performs file operations and raises panics.
The six other source rows remain partial. Stored callbacks can capture
state and outlive the call. The compiler's direct function parameters do
neither. The public generic serde interfaces and permanent string storage
also remain outside this port. See coverage.csv for the split by file.

## H-4. Work string boundary

test_host_work_string_length sends one payload byte with declared
lengths two and one. The first must return -2 and the second must
emit exactly three bytes including the quotes. HM2 removes the
remaining-length check from the string decoder. This private test now
runs in all three native and interpreter arms as well as Wasm.

## E-1. Web output and integration

The check runs integration before the long mutation phase. In the
copied overlay a probe appends each completed host_timing_json output
to a separate file before the normal write. The web test's entire file
must match those bytes, including the clocks and final newline. Two
executions sample different clocks, so the comparison with the stock
web test uses stage and work, plus the clock type and range checks.
The paired generator compares exact bytes for shared clock inputs.

The eight early-return controls remain. A separate test build adds
the original entry bodies. Each probe first damages a K result and
requires a change in the caller's answer. Replacing that entry with
its Rust body must defeat this test of dependency on K. A marker
confirms the selected replacement executed. Only the test build
contains these alternatives.

## Third audit

### A-1. Missing Wasm linker

The driver builds the final Wasm suite after generation, integration
and mutation verification. The final link remains mandatory. The
evidence writer runs on failure too. A deliberately failed link in the
Slice driver exited 1 with 1,000,013 comparisons, four stock bypass
refusals and all 42 named fault witnesses still in the report. All
three ordinary checks completed the link and executed every Wasm case.

### A-3. Differential and integration evidence

All nine generators matched stock Rust on one million cases each.
These include host_timing_json and host_work. The splice generator
also compares the streamed range and positions to Rust on every pair.
The two crate and 14 host-engine tests passed. Stock and overlay
token_edit_publications matched on 1,139 rows and all 131,776 K output
bytes reached the file. Skipping either timing call removed the trace.
All eight early returns and eight stock substitutions were detected.
The six public source boundaries listed in coverage.csv remain partial.
K now emits the lease error wrapper around the flattened serde diagnostic.

### Large fields

The overlay uses handles for timing stages and work keys and values,
and for strings written to Stage and Stored. The K base_quote function
escapes each piece. K still chooses JSON layout and field order.
host_match accumulates a u64 offset across aligned windows, and
host_position continues the byte column across windows. Packed container
shapes, whole JSON parser inputs and unrelated host APIs still have u32
limits. The public serde interfaces remain partial.

oracle/loans.rs checks split scalars, escapes and literal handle-shaped
data. oracle/large.rs exercised 4,294,967,309 input bytes. The complete
payload matched, with the output size and peak RSS in oracle/large.json.
A whole structural frame still has to fit the K ABI.

### Replay and mutation evidence

The full check passed 315 Rust vectors and 55 additional cases on
each of the three arms and all 370 in Wasm. The runtime probe entered
all 103 local implementation functions. The named list refused
110 changes at the current pin. The compiler, joined suite, tests,
scripts and individual refusal witnesses are in oracle/faults.json.
The separate sampled runs retain their original pins and hashes in
oracle/sweep-inputs.json. Only the edited implementations were sampled
again, with a fixed-vector fast stage, two jobs and at most 40 faults.
oracle/rechecks.tsv lists follow-up tests and equivalent changes.
