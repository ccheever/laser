# Admission experiments

The first comparison calls the unmodified contract library with three
paths extracted from the two assigned test files, four boundary cases
and 32 seeded byte vectors. K reserves the complete path before any
write. The Rust input can be an OS string that cannot be represented
as UTF-8. Comparing bytes caught a one-byte suffix mutation on all 39
cases. The reference links using all Cargo artifact directories because
the same library name can occur in two build contexts. Selecting just
the last artifact produced rustc E0460 for exact_num. The release
reference and K builds now use both instances where required.

The named baseline is repeated construction of admission paths over
that corpus. Measure alternating optimized Rust and K batches, include
output allocation and destruction on each side, compare every result
before timing and report raw wall times and output capacities. This
does not measure manifest loading or prove a performance result for
the CLI.

## Package requirements

The transport reuses the Exact3 module schema frame reader, slug
validator and debug printer and the Contract syntax spelling step. These
are vendored unchanged. Base 007 supplies text, decimal and hex support.
The join expands tabs in scratch because the spelling port uses spaces
and the schema uses tabs. A mixed join was rejected at line 430. The
first implementation file imports the shared records directly.

The two Rust test modules produced 504 observed calls. The capture inserts
probes in a disposable copy around the original bodies and compares
ordered results including repeated findings. Independent stock tests use
an uninstrumented copy. The extra Rust driver varies missing properties,
duplicate names, nested settings, aliases, scoped grants, unicode blanks,
unavailable targets and active slices. A short buffer is retried in K
tests for nonempty results. Nonzero package counts with zero output also
matter. The checking adapter makes a second copy of strings for Rust
and can be expensive. Timing this pass is still open.

For paths, [raw pairs](oracle/bench.txt) show that the K call used 1,132
bytes of output capacity summed over 39 calls versus Rust's 1,271.
The K harness allocated exactly enough zeroed bytes and Rust grew the
path on append. Counts exclude process and allocator overhead. The
Rust repeat moved substantially on this shared machine. These samples
include foreign-call costs and cannot establish integrated parity.

## Selection and reachability

A two-call target check walks the immutable plan twice. The first call
emits distinct (package, digest) requests in reached-slice order, so
the same package and digest can recur for a different slice. The
second consumes exactly one response per request, checks declaration
identity, prefers package refusals, and publishes shared diagnostic
rows. Diagnostic spans initially name the use by module index. Location
lookup and the lazy map still live in the Rust caller. The K graph walk
keeps one queue, marks on enqueue and reads the ordered component table
to publish roots and the transitive closure. The adapter exposes all
use edges, even in unreachable components. Its cost and a linear
backwards name lookup can dominate large inputs.

With the plan and graph phases instrumented the 22 cases made 665
calls. Five supplemental Rust cases include a plan with duplicate
requests and empty slices. The first 249 K tests passed on native,
forced checks, Pilot and wasm32. The earlier smaller adapter had the
same 116 failed test names as stock. A first mutation sweep missed
overflow, invalid tags, refusal prefixes and three propagation paths
on short output. Direct helper inputs, private-state tests and more
Rust examples now exercise those paths.
