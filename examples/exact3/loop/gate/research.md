# Gate experiments

The first comparison takes the six CPU readings of the busy budget test
and adds exact boundaries, prefixes, overflow and seeded readings. The
original BudgetMiss method answers every case in a scratch copy of the
module. Laser test agrees on 42 inputs. Three altered predicates disagree.
Neither agreement nor Lean checks prove the surrounding receipt lifecycle.
The K predicate borrows bytes and allocates nothing.

The optimized test harness needed CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true.
The stock release test build fails with E0599 at checks/tests/apple_trace.rs:154
and six further uses of Work::counts, which only exists with debug assertions.
The unchanged predicate still runs optimized. In oracle/baseline.json the median
of nine pairs for 420000 calls was 195334 ns in Rust and 507625 ns through the
K ABI. The process peak was 2998272 bytes for both together. The loop includes
a Rust black box and an FFI call on the K arm. This cannot isolate the code
generation cost or establish gate parity.

The next 81 inputs combine both command tests in day_two with control
operators, comments, quotes, escaped newlines, and invalid step forms.
K checks whole steps before discarding harness flags. A nine-byte decoded
prefix suffices for shell keyword comparisons. The assignment detector
continues through the full word. Command output is scratch until the
length fits. The local parser replaces the gate uses of shlex and the
Cargo separator regex. UTF-8 validation uses base snapshot 007 unchanged.
