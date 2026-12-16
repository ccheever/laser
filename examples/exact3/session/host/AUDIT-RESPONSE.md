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

## Replaying the evidence

The full command checks the compiler identity and the path, completion
status, test names and counts in the version 2 report. A timeout or
entry error cannot count as a rejected mutant. Each adapter caps
estimates and geometric growth at u32::MAX before borrowing storage.
The public bridge still needs each packed loan to fit a u32 length.

oracle/sweep-inputs.json records two historical inputs. Each key is the
compiler revision. The replay digest is SHA-256 over the compact JSON
array of the revision and the path-to-SHA-256 map, with sorted keys.
The map covers the implementations, vendors, vectors, tests and replay
code. The other map gives the SHA-256 of each raw sample. The earlier
inputs are in commit cdea6a9d7c. The new samples used the K and replay
inputs in 22c45d9e45. Later tests of remaining changes are identified
in oracle/rechecks.tsv. The check never uses cached samples to skip
its own mutation list.

## Results

The isolated rerun passed 365 cases on all three arms and Wasm, rejected
110 listed mutations including HM2, and matched 9,000,000 generated
inputs. The web file matched all 131,829 K bytes for 1,139 rows.
Suppressing start or finish eliminated the trace. All eight early
returns and all eight stock substitutions were detected.

An earlier run sharing a Cargo target directory with a different
workspace failed in the host-engine doctest step with E0463 for
exact_session. With isolated output, both host tests, all 14 host-engine
tests and the doctest step passed. The host check includes those steps
without a retry or an exclusion.
