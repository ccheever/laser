# Grant scan experiment

The base revision 03cc742837 already contains both implementations and
their adapter. The group ledger uses physical lines throughout. The shared
CLI report describes the original lexer, scan-state and publication trials.

## Measurement protocol

Use every lexer input in the reader transcript in its original order.
Compare optimized Rust with the optimized K reader through its Rust
binding, including construction and destruction of the public result.
Check every result before timing. Warm both paths and alternate order
in repeated pairs, with a second Rust pass as a noise control. Report
elapsed nanoseconds and peak live requested heap bytes above each
pass's starting point. Keep raw samples. The shared host and a single
workload do not establish replacement parity.

## Reader baseline

On Linux x86-64, compiler 3214567e and rustc 1.100.1, the [eleven
pairs](oracle/bench.csv) each run 100 passes over 251 inputs. Median
time was 26.91 ms for Rust, 43.69 ms through K and 26.97 ms for the Rust
control. The median paired K/Rust ratio was 1.65. The host load averages
were 159.73, 164.69 and 168.78. One Rust batch took 51.03 ms. These are
shared-machine observations without an isolation or parity claim.

A separate allocator-instrumented run saw 827 bytes of extra live Rust
heap at peak for the reference and 4,756 for the K adapter. The reader
uses caller-provided arrays for scalar offsets, stacks, work bytes and
output ranges. The measurement includes these loans and owned strings.
It excludes stack, allocator overhead, the resident input and other
process memory. The initial benchmark build lacked the binding import
in its scratch module (E0433). The corrected harness checks every field,
including unknown versus empty, before either measurement.
