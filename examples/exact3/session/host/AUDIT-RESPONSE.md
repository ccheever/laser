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
