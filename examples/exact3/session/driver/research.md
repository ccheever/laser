# Driver comparison

The audit pass below supersedes the historical measurements and provider
inventory in the earlier experiment log.

## Initial experiment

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

Session commands now come from ses_driver_next. An open carries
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
The revised replay ran 264 tests per target. Lean approved 176 sites and
retained 68 checks per target. All 138 targeted mutations failed
their designated cases, including one for each of 40 messages. The operator
sample covers four mutations per file
and is not exhaustive. One of the text mutations changes a range
operator and can fail compilation. The targeted set separately requires
completed tests with failing assertions. The distinct binding count
comes from the projection's call sites.

[observed] The median of the 11 paired layout samples was
666,958 ns for Rust and 827,208 ns for K. The median of the paired
changes was +23.9%. The second Rust arm had a median of 667,416 ns. Keep the raw samples in bench.json. This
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

The original operator sample was rerun across all six files after the
three extra checks for malformed text, exhausted operation serials and
short programs. All 24 changes were rejected with no timeouts.

The first Cargo stages used separate copies of the pinned tree and a common
build target. These stages ran separately from the portable check.
The original and projected inputs and example matched a fresh extraction.
Rebuilding the joined driver and checks library yielded the identical
archive. Generated Rust differed only in a comment recording the
scratch build path. Use the default check for a fresh sequential run.

## Original integrated results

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
of outputs are retained in evidence.json. The original comparison returned 1 because it required green suites.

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

## Second pass on driver state

The unchanged whole check ran on 3214567e before the edits. It
reproduced 255 cases per target, 120 seeded faults, 29 missing bindings
and all 32 session vectors. Both packages reproduced the table above.
The comparison exited 1. The revised comparison requires equal named
failures, successful builds and harvests, nonempty runs, equal pass,
ignore and filtered-child counts and a complete driver roster. It
retains the two exit codes even when the failures match. A scratch
test against the original report accepted that pair and rejected nine
negative controls including a renamed failure, a lost test and an abort.

The driver now retains an operation cursor across client calls.
The collector used for the portable replay consumes the same cursor.
The Rust command vector, LazyCell of String IDs and independent input
state are gone. The K event retains the selected node across a field
read. The fault reader uses shared/hits.lsrk with one arena per page
of at most 256 new replies. The closed predicate is a named operation.
No reply is visited again after the observed position advances. A
zero-match page must advance it too. That last assertion caught a
targeted mutation that had survived the first witness.

The operator sample kept four unedited files at their original pin.
The rendered test bytes for them were compared with revision 09976108f1.
The new run, schedule and state samples used replay with the state
tests added. A change from >= to > at schedule.lsrk line 21 initially
survived. Repeating an exhausted cursor had no unread steps. The new
stopped test resumes immediately after a refused launch with an unread
Back action. The same schedule mutation then failed. The sample now
rejects all 28 changes. The per-file fingerprints identify the actual
test versions, inputs, compiler and vendored files. The additional
targeted set requires 138 completed failing tests.

The binding controls enumerate the driver's actual k:: calls and
require a Rust witness for every distinct binding. The ordinary build
must consume a changed successful native result. A skip returns a
default value. A second control executes the real native call, keeps
the output edits and errors, then substitutes the expected Rust return
on success. That control gives the expected answer on a normal run
and hides the changed native answer. The probe must reject it. These
are 35 individually selectable faults of each kind in one compiled
probe binary. They test propagation at the binding boundary. They do
not inject every fault into a full resident or prove all caller paths.

The seeded native comparison now includes each operand of the layout
predicate, the measured value and decimal rendering. Each float slot
receives negative and positive zero, both infinities, NaN, positive
and negative subnormals and random bit patterns. Only NaN results use
class equality. All other results use exact bits or exact rendered
bytes. The two HTTP paths compare with the Rust lossy formatter. The
chunk reader defers incomplete trailing scalars until the next loan.
Tests cross 2^32 using stream counters, without allocating a 4 GiB
fixture. The generator also exercises name lookup and suggestions,
field selection, joining, text equality, hints and settlement.
Generated cases do not cover every possible Contract or engine payload.

For the 623-line file, the remaining open reader is a real ABI limit.
The reduced example in repro/reader.lsrk fails with LSR0105. A private
operation with a known target cannot represent an arbitrary Rust
FnOnce returning T. The projection also keeps client and engine objects,
the retained source loans, large owned outputs and filesystem effects.
The launch group has published a target interface. Its K entry points
are pending. The extra streaming and loan code increased the Rust
projection from 775 to 859 lines even as the K code took over the
state transitions. The file remains partial.

The merged 16-group build passed 49 shared-record round trips and
stopped at the older call to ses_under_root in origin/policy.lsrk line
44. The transport operation requires an editable scan. The same
diagnostic occurred in a 15-group assembly with driver omitted.

    $BUILD/session.lsrk: K line 14540: ses_under_root mutates scan. Use `edit scan:` at the call
    $BUILD/session.lsrk: K line 14539: ses_under_root mutates scan. Use `edit scan:` at the call

## Revised integrated results

The default check ran sequentially to completion with rustc 1.100.1
and compiler 3214567e. The executable and exported pin agreed. During
this run the COMPILER.md heading named dc92ac9b while the lane still
supplied 3214567e. All counts refer to the executable that ran.

Each of the 14 comparisons passed one million generated inputs. The
32 ordered records matched exactly in both trees. The full native
package counts in the original table were reproduced in both arms,
including every failure name. The output blocks match after removing
times, thread identifiers and the suffix of a temporary app name.
All 19 driver cases ran. The Notes assertion is unchanged. The full
check returned 0 and left rung3_passed false. The differential result
cannot certify full source ownership.

The repository check passed in 27.63 seconds. It checked seven budget
categories, 22 cap tests, issue format and 2,371 references in 337
LLP documents with no errors or unchecked references.

## Independent audit pass

At integration revision 31a620780c the driver can use launch, checks
and the driver group in one archive. A scratch-only refresh of the
checks copy of Contract test_steps.lsrk restored the provider assertion.
The first new portable host ran direct control probes for 35 entries
and also detected both of the reviewer's precise bypasses. After adding
paged paths, removing the unbounded text writer and updating result
counts, it exercised 41 entries. The HTTP and layout bypasses were
repeated on this combined archive and each exited 101 at the corresponding
ignored-answer assertion. The first launch-enabled harvest returned
the same 32 records as the pinned oracle.

The small guard experiment, high counters and real page crossings are
described in AUDIT-RESPONSE.md. A generated comparison takes the same
paged Rust projection and forces five-byte loans. It uses the original
Rust did_you_mean on sorted unique words for comparison. A second
comparison sends each clock in fragments through the K decimal state.
It checks acceptance and exact binary64 bits against the harvested
Rust expression. Both passed one million cases. The quoted Unicode
test covers 1,112,064 values by appending one scalar to a fixed prefix.
The standalone K-only check ran with RUST_TREE removed.

| Measurement | Result |
|---|---:|
| Lean approved per target | 212 |
| Residual per target | 91 |
| Native and Wasm test functions | 284 |
| Targeted faults refused | 152 |
| Rust median for 350,000 layout calls | 393,292 ns |
| K median including the binding | 424,333 ns |
| Rust control median | 393,250 ns |
| Checksum in each of 11 samples | 160,000 |

K took 1.079 times the Rust median. The input data occupies 1,680
bytes. The predicate uses no extra heap on either side. This measures
only the predicate. No end-to-end speed or memory conclusion follows.

The seven implementation files contain 926 physical lines. Scaffolding
includes 1,062 lines in the installed Rust adapter, 829 other Rust
lines under oracle/adapter, 564 Rust oracle and timing lines, 864
Python lines, 15 JavaScript lines, five shell lines and 572 lines of
handwritten K tests. Vendored code and generated test functions are
excluded from port credit.

The lead's joined graph is separate from the three-group archive.
The direct 17-group run in oracle/joined.json passes 49 shared record
round trips before the stale Forma packet. Substituting the current
packet, declarations and roles in scratch reveals the duplicate
SesHostOffer. Qualifying the hosting record then reveals the duplicate
CliRange. Removing the duplicate schema import exposes missing Forma
wide helpers, a host argument signature mismatch and incompatible
origin and transport calls. NOTES.md identifies the upstream files.
No sibling group was edited.

The final sweep rejected 275 of 280 faults with no timeouts, up from
260 on the first pass. mutation-survivors.tsv explains the other five.
All seven records validate with their full script and input digests.

The clean local clone at bfaf2f1ea5 used the existing Cargo cache and
completed the whole comparison in 908 seconds. The driver test hash,
all 19 case names and all 32 harvest records agreed. Both package
counts and failure names reproduced the original table with the new
driver, checks and launch archive. The unfiltered test commands all
returned 101. No rung was raised. The first repository check exceeded
60 seconds at the reference stage. Its retry passed in 42.65 seconds
with 2,475 references, no errors and no unchecked references.
