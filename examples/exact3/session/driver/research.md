# Driver comparison

The layout slice extracts the two private match expressions verbatim from
the pinned Rust driver. Its miniature input types let incomplete measurements
reach the same error paths. This alone does not exercise the resident.
The comparison uses 16 fixed and 24 seeded cases with exact f64 bit inputs.
The point and box predicates need no heap in K. The input vector in the
Rust harness models an existing answer and must be prepared before timing.

The first layout run in bench.json alternates the order of 350,000
calls to each implementation and repeats Rust for a control. Both use
a 1,680-byte input set and need no per-call heap storage. Results have
large scheduling outliers, including in the control. The median K
time exceeded Rust. The experiment includes the generated binding.
It says nothing about end-to-end timing.

The driver uses base snapshot 007 for UTF-8 decoding, comparisons,
whitespace, binary64 parsing and formatting. Two K examples informed
the arena and publication pattern. No example bodies were copied.
Imported request and result descriptors come directly from types.lsrk.
The launch group has not yet published its entry points. START, CLOSE
and JOIN therefore request the existing session provider in the adapter.
Checks supplies its actual K implementation and Contract formatter through
the joined archive. The synchronous host retains the original payload
objects and the generic reader return across calls.

The initial HTTP writer needed untrimmed storage for six inputs even
when the final string fit. A streaming decoder now counts the untrimmed
position in u64 and remembers the last non-whitespace byte. All six
exact-size and short-loan cases passed. The comparison runs against
the original Rust functions extracted in scratch. The seeded native
run includes 897,989 lossy bodies and 554,925 accepted clocks.
The first targeted faults for gap subtraction and case priority were
undetected by their individual witnesses. A nonzero successful gap
and a target that sorts before its case variant distinguish both.

Session commands now come from ses_driver_schedule. An open carries
the last location, a refusal ends the program, and a request assertion
anywhere after launch enables a separate window drain before Tap, Type
and Back. Tests include an empty program and an undersized loan.
The adapter retains payloads for the duration of each synchronous call.
A copied generated binding with a success early return at one site
is compared with the site's non-default output. That detects a missing
binding. It does not establish that a full application reached every
error site. Only the unfiltered runs exercise the actual adapter.

The Cargo example extracts literal scripts, app sources, companion
TypeScript and manifests from the test file, the Notes fixture and the
spent-reply contract. Its 32 ordered rows include one syntax refusal,
31 parsed tests, counts, assertion and failure strings, hit order and
reply data. The replay checks the launch split, request flag and K
command order for the parsed rows. The native Cargo comparison checks
the complete serialized outcomes. Two standalone development runs
return format-7 style errors. Their corresponding CLI tests use authored
mode and passed in stock. Do not substitute one path for the other.
The dynamic edits, journal replay, wrong-session delivery and startup
checks are exercised by the original Rust tests, outside that example.

[observed] The 32 stock and linked rows have identical SHA-256 digests.
The replay ran 252 tests per target. Lean approved 136 sites and
retained 44 checks per target. Every targeted mutation failed its
designated case. The operator sample covers four mutations per file
and is not exhaustive. One of the text mutations changes a range
operator and can fail compilation. The targeted set separately requires
completed tests with failing assertions. The distinct binding count
comes from the projection's call sites.

[observed] The median of the first 11 paired layout samples was
673,459 ns for Rust and 882,708 ns for K. The median of the paired
changes was +31%. The second Rust arm had a median of 675,750 ns and
an outlier over 28 ms. Keep the raw samples in bench.json. This
comparison does not measure heap pressure in the resident or the
allocation cost of hint generation.
