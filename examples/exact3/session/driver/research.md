# Driver comparison

The layout slice extracts the two private match expressions verbatim from
the pinned Rust driver. Its miniature input types let incomplete measurements
reach the same error paths. This alone does not exercise the resident.
The comparison uses 16 fixed and 24 seeded cases with exact f64 bit inputs.
The point and box predicates need no heap in K. The input vector in the
Rust harness models an existing answer and must be prepared before timing.

The layout run in bench.json alternates the order of 350,000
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
The replay ran 255 tests per target. Lean approved 136 sites and
retained 44 checks per target. All 120 targeted mutations failed
their designated cases, including one for each of 40 messages. The operator
sample covers four mutations per file
and is not exhaustive. One of the text mutations changes a range
operator and can fail compilation. The targeted set separately requires
completed tests with failing assertions. The distinct binding count
comes from the projection's call sites.

[observed] The median of the 11 paired layout samples was
700,583 ns for Rust and 912,250 ns for K. The median of the paired
changes was +30.2%. The second Rust arm had a median of 720,500 ns and
an outlier over 45 ms. Keep the raw samples in bench.json. This
comparison does not measure heap pressure in the resident or the
allocation cost of hint generation.

The focused native Cargo runs executed all 19 cases in the unchanged
test file. Both passed 18. Both failed the Notes CLI count at line
734, with four successful tests where the assertion expects three.
This covers the input of each test. The portable replay covers the
decision logic and recorded vectors. It does not run a resident in
Pilot or Wasm. The Rust projection still owns opaque service handles,
the reader, formatting inputs and collection of owned results. The
claim is partial at rung 2.

The aggregate repository check reached its 60-second limit. These
were the final errors.

    caps tests: spawnSync /opt/homebrew/Cellar/node/26.15.0/bin/node ETIMEDOUT
    issues: spawnSync /opt/homebrew/Cellar/node/26.15.0/bin/node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    4 check(s) failed in 60.18s.

A retry ended with the same three ETIMEDOUT messages and
`4 check(s) failed in 60.06s.` Run separately, all four checks passed.
Budgets covered seven
categories and 22 of 22 cap tests passed. Issue format passed.
The reference check found zero errors and zero unchecked references
across 337 LLP documents, 2,307 references and 60,905 files.

The final operator sample was rerun across all six files after the
three extra checks for malformed text, exhausted operation serials and
short programs. All 24 changes were rejected with no timeouts.

The Cargo stages used separate copies of the pinned tree and a common
build target. These stages ran separately from the portable check.
The original and projected inputs and example matched a fresh extraction.
Rebuilding the joined driver and checks library yielded the identical
archive. Generated Rust differed only in a comment recording the
scratch build path. Use the default check for a fresh sequential run.

## Integrated results

| Rust package | Run | Passed | Failed | Ignored | Cargo status |
|---|---|---:|---:|---:|---:|
| exact-session | Reference | 427 | 16 | 76 | 101 |
| exact-session | K driver and checks | 427 | 16 | 76 | 101 |
| exact-session-verify | Reference | 114 | 6 | 16 | 101 |
| exact-session-verify | K driver and checks | 114 | 6 | 16 | 101 |

The dependent declares exact-session at session/verify/Cargo.toml
line 30. The command used --test-threads=1 on each top-level test
binary. Excluding the two filtered child summaries in each session
run removes one pass and one failure from the raw totals. The 19
driver cases belong to the session totals. The package comparisons
report no missing or added failure names. I compared the failure
blocks and found differences in process and thread numbers, elapsed
times and the numeric suffix of a temporary app name. The two sets
of outputs are retained in evidence.json. The comparison returned 1.

Five host cases could not launch Bun. Neither Bun nor playwright-core
1.65.2 was available. The other session failures cover two compiled
argument selections, the Notes count, a diagnostic fixture, two Notes
walks, a launcher wait and four record expectations. The dependent
failed two CLI replay cases, a static inventory, a property parse, a
save guard and a route count. No fixtures or test assertions changed.
The native linker warned that the exact CLI unwind section exceeded
16 MB. The build succeeded. The reported timings use separate optimized
layout binaries.

No full K launch provider was present. The command protocol hands the
client, Contract and Core effects to the existing APIs. Rust still
owns their payloads and the caller's result type. Closing this gap
requires typed representations for the remaining payloads and
storage, along with the launch integration and passing upstream tests.

The later aggregate npm run check passed in 17.46 seconds. It
reported 22 of 22 cap tests, valid issues and 2,307 references in 337
LLP documents, with zero errors and zero unchecked references.
