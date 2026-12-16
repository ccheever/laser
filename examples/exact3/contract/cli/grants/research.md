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

## Committing file ranges

The original adapter materialized every Lit as a Rust String and appended
its bytes to another Rust vector. The new K collector lexes raw bytes
directly into the unused output suffix and packs literal contents in a
second loan. It advances the two counts only on complete success. The
adapter truncates both loans to the returned prefix, including after
invalid UTF-8, unknown syntax or a short loan. The per-call arrays follow
the synchronous storage examples in directory.lsrk and layout_graph.lsrk.
No directory or lifetime graph implementation was needed.

A first collector run passed 218 of 252 tests. The test driver expected
a short-loan refusal for unknown syntax even though no output size was
known. The short-loan probes now use valid results. Unknown syntax and
invalid bytes must return their original status and preserve the prefix.
All 252 cases passed. The first 40 seeded changes left one survivor. For
a zero-word append, skipping two self-assignments makes no difference.

The unmodified Rust implementation supplies the expected literal rows.
The app check also exercises a separate control where the adapter skips
collection or clears the returned rows. The lexer and app controls check
both an early return and an exact Rust substitution. Only scratch bindings
record successful K returns. No test hooks enter the integration adapter.

## Expanded Wasm check

The first group refresh stopped at build_wasm_literals. The single-case
reproduction and the subsequent use-table failure are recorded in the
lane blocker log. Moving the comparisons into slice helpers lets the caller
retain the exact count and one-word-short checks. This changes test code
for tokens, keywords, literals and uses, so all four samples are rerun.
The existing CLI runner supplies the content hashes for retaining other
unchanged mutation samples. Retained samples retain their original pin.

## Compiler change

The original 13 modules had 527 approved sites and 383 residual sites
on 335a4d45. Under 3214567e the escape reader gained seven approvals.
No module lost approvals. The new collector contributed 12 approvals
and 14 residual sites, bringing the totals to 546 and 390. The counts
come from one verify command per production module. Static library builds
and Wasm test builds include overlapping imports.

## Dependency and storage boundaries

The shared CLI join supplies the base text and number operations, JSON
value reader, grant and seam parsers, plan analysis, lower tables and
diagnostic representation. The K snapshot of contract syntax also
provides the lexer. This group copied its source order, Rust vector
helper and K comparison helper into vendor/syntax. The scratch join
enlarges the replay buffers for the notebook fixture. No new external
library implementation was needed. Rust still converts the syntax tree
and tables into rows, executes requested OS operations, allocates backing
memory and constructs public owned results. The grant algorithms use
call-local loans, with u32 indexing and no persistent cache.

## Smaller lexer loans

Every emitted row requires at least two input bytes for delimiters, including
an empty template fragment. Reserving two u32 words per source byte suffices
for four words per literal. The [second run](oracle/bench-final.csv) with
that bound reduced extra peak live heap through the adapter to 3,604 bytes
from 4,756. Rust still used 827 bytes. The paired median time ratio was 1.58.
The separate medians were 46.44 ms for Rust, 85.57 ms through K and 47.49 ms
for the Rust control. Load averages were 150.19, 168.90 and 184.59. Even
the control varied from 24.43 to 76.24 ms. These measurements establish
the heap improvement on this corpus. Timing remains too noisy to attribute
a speed change to the allocation bound.

Across the eleven pairs, the first and third quartiles of K time divided
by Rust time were 1.57 and 1.68 in the baseline and 1.50 and 2.33 after
the change. The matching Rust control ratios ranged between quartiles
of 0.93 and 1.01, then 0.88 and 1.16. These are sample spreads on the
owned lexer call. This run measures neither whole-command latency nor
allocation costs inside other CLI groups.

## Differential results before the source list change

The runner regenerates 914 reader rows and 505 application rows from
Rust. Additional tests exercise store state and short loans. All 1,950
named cases passed on each of optimized native, ASan/UBSan, Pilot and
Wasm. The two revised comparison helpers passed 252 literal and 208
use cases on Wasm. The publication and statement tests share one Wasm
instance. The 18 negative controls caught six early returns, six calls
returning the correct Rust result without invoking K, and six skipped
or altered intermediate operations.

| Seed | Inputs | Extra observations |
|---|---:|---|
| 9aa8ede7 | 1,000,000 per reader | 528,620 uncertain lexes, 748,725 uncertain decodes, 399,457 uncertain key results and 100,000 extra malformed byte probes |
| fc1da8e2 | 1,000,000 application inputs | 93,807 dependency cases, 350,021 lists, 167,571 malformed byte inputs, 295,049 imports and 303,245 kept cases |
| 1435e009 | 1,000,000 directory entries | 544,683 skipped, 363,681 directories, 91,636 sources and 99,982 invalid UTF-8 names |

The entry categories partition the inputs except for the overlapping
invalid names. The real filesystem comparison matched 1,138 cases and
2,246 warnings. Each seeded lexer result also checked the accumulated
prefix, including the 100,000 malformed attempts.

The mutation audit tried 40 changes with seed 1 for each of 14 modules.
Of 560, the tests rejected 546. The [ledger](mutation-survivors.tsv)
explains all 14 equivalent survivors. There were no timeouts. The five
new or changed test programs for tokens, keywords, literals, uses and
collect rejected 196 of 200 on 3214567e. The nine unchanged samples
retain the older 335a4d45 pin and rejected 350 of 360. Their previous
evidence comes from revision 03cc742837. The check compares the current
input hashes to that revision's staged hashes, retaining any distinction
between a previously sampled and a refreshed import closure.

## Account builds

The observer captured all seven original cases in order. The eleven
command rows span both watch entry targets, refused and successful web
builds, two external app fixtures and two TypeScript flag combinations.
There were three successful builds and eight refusals including the two
unavailable-driver responses. Original assertions check preservation
of existing bytes, absence of unwanted publications, diagnostic IDs and
a successful plan decode. The observer separately checks stdout, stderr,
exit status, publication, unchanged bytes and map presence. It does not
compare all bytes of newly generated plans.

Thirteen main and watch inputs produced matching raw and cooked token
streams. The stock parser refused one standalone document. K scanned
the other twelve parsed files under comparison, with 16 source lookups
and no grant warnings. All eleven builds reached the independent
kept-name comparison. The CLI still owns argument parsing, target
selection, lowering and plan publication outside this group.

The TypeScript test prints a missing-driver diagnostic and returns before
its export check. The observer also tried the development flag with the
same input. Both attempts failed with `contract-ts-tools-missing`. The
native driver requires esbuild and tsc under the configured tools root.
No successful bundle exports were checked here.

## Source list and published interfaces

After merging aa4e82d684 the three operations in SEAMS.tsv were already
marked adopted. They all refer to the same 401-line file. The lead
publishes the shared CliCompileError and CliDiagnosticBatch definitions.
The K publisher imports both, creates diagnostics in a private arena and
writes the six shared words followed by the two message coordinates.
The syntax adapter supplies breadth-first child ends. The K walk owns
the stack, visits nested statements and returns their ordered indices.

The remaining duplication was a Rust Vec of PathBufs beside a packed
path table. On request 11 the new K append now validates space for both
the exact Unix bytes and a range, selects the next ID, and commits
both lengths. The adapter supplies the buffers and borrows the path
selected by K for each read or diagnostic. OS handles stay in the host
at K-selected depths. A short byte or range loan fails before any write.
Tests cover exact capacity, one-short backing, invalid bytes, cursor
values near 2^32 and stale offsets. They do not allocate a 4 GiB store.

Seed 1435e009 now also compares all 3,997,222 appends in the million
generated lists, including byte strings that are invalid UTF-8. Two
files importing child-process operations give different observable
diagnostic paths. Four additional controls skip or overwrite insertion
and sorting. Each must produce `mismatch sources`.

Only files.lsrk changed in this follow-up. Its first sample refused 37
changes. Three survivors removed the sort range check, changed the
no-use branch and treated a Rust file as TypeScript. Added direct tests
for those observations. The same 40 changes are now refused, with no
new equivalences. The other thirteen samples retain their pins.


The refreshed group command passed all 1,953 cases in each of native
O3, ASan/UBSan, Pilot and Wasm, with all 22 negative controls caught.
Lean approved 557 sites across 14 production verifies. The other 399
retain runtime checks. The six samples on 3214567e rejected 236 of
240 changes and the eight on 335a4d45 rejected 310 of 320. The same
14 equivalent changes remain. The prior evidence for this refresh is
in 33ddce604a. The scoped group check used a second scratch directory
to verify relative path handling. The full command repeats that work
and runs Cargo against both trees.

## Unfiltered integration before the adapter refresh

Both stages of the final `./check.sh` used the unmodified tests with
`cargo test --offline --locked --no-fail-fast -p contract -p exact-agent-mcp -- --test-threads=2`.
The two original grant bodies were replaced only for the second build.
The inventory of 2,414 test names and results agreed across both stages.
All 51 required tests reported success, including six literal, seven
account and five MIDI tests. The account observer also matched all 11
command results against the installed CLI, with the TypeScript limitation
above. All 19 exact-agent-mcp tests passed on each run.

Each Contract result was 2,274 passed, 117 failed and 4 ignored. The
first pair before the new path store had 2,275 passed, 116 failed and
4 ignored. The only difference was
`regressions::interrupted_publication_recovers_before_retrying`.
Both final runs failed in `inotify_init1` at
`tests/preflight/regressions.rs:766` with `Too many open files (os error 24)`.
That test failed on its own with the original debug binaries too.
Each of the other 116 failures appeared in all four logs.

Both Cargo commands exited 101. The evidence at 5bf7871124 records
every failing name and the empty failure-set differences. At that
revision the group check exited 0 and the unfiltered command exited 1. All three rows
remain at rung 2 until the unmodified suites pass.

## Adapter and check refresh on 3214567e

The starting inventory already had two complete source rows and one
replayed test row at rung 2. The compiler pin was unchanged. The full
pre-edit run at 5d622d4113 reproduced the reader and application vectors
and both unfiltered suites. The watcher passed in both. Each Contract
run reported 2,275 passes, 116 failures and four ignored tests. The
previous group gate failed on those common failures.

The directory shim used a BTreeMap to access open ReadDir values.
The key was already the depth chosen by K. Now it indexes the iterator
slots directly. K controls opening, advancing, dropping deeper handles
and closing them all. The other Rust vectors are either the public
interface, borrowed tables and span handles, or backing memory for the
wire representation. No floating-point arguments cross these entries.

Each of the six adapter entries now has two exact-answer controls. The
first bypasses K. The second calls the real adapter and replaces its
result with the Rust answer. The scratch binding records that K returned
and on a second invocation changes a nonempty result to empty. Equality
on that second invocation exposes the discarded result. These controls
run alongside six early returns and ten changes to intermediate work.
The exported signatures are enumerated from the two adapter sources.
A new public entry without a probe fails the comparison.

Growth calculations use saturating arithmetic capped at u32::MAX. We
checked 56 capacity calculations against u128, first in the linked
adapter and then with overflow checks enabled and debug assertions
disabled and vice versa. The Rust escape decoder already uses explicit
checked arithmetic. Wide intermediate estimates no longer force a loan
larger than the binding accepts. This does not make the lexer resumable.
The [extent probe](repro/extent.lsrk) accepted 4,294,967,295 bytes and
the generated binding returned OverflowTrap for one more. Two pieces
gave the correct total length. The probe never scans the bytes. A
complete lexer also needs token, stack and offset state across pieces.
The aggregate row and byte limits in the README still apply.

The refreshed [lexer samples](oracle/bench-refresh.csv) used the same
251 inputs, 25,100 calls per sample and eleven pairs. Median Rust time
was 24.38 ms, K time 41.19 ms and the repeated Rust control 23.91 ms.
The median paired K/Rust ratio was 1.69. Extra requested live heap was
827 bytes in Rust and 3,604 through K. Load averages at start were
161.79, 143.37 and 175.77. This measures the owned lexer entry only.

### Retained mutation evidence

No production K, generated test or fixed vector changed. The fleet
updated kmutate to add the fast stage. For the pre-edit refresh we
compared the previously staged sources, transitive imports, generated
tests, vector files and equivalence ledger byte for byte in scratch.
The retained records still identify six sample runs on 3214567e and
eight on 335a4d45. Their 546 refusals, 14 documented survivors and
zero timeouts describe those runs. No new fault sample was taken.

The refreshed runner checks a digest of those inputs, the original
pin and recorded sample data, including the joined dependency sources
where applicable. It separately reconciles the survivors with the
ledger. Scratch changes to each source, generated test and reachable
import, and to each command, pin, seeded count and refusal count
invalidated the digest in all 125 trials. Future changed modules use
kmutate with two jobs and at most 40 faults. The fast stage runs the
module's recorded Wasm tests alone. It ran successfully on the
unchanged file traversal tests. Faults that pass it continue to the
three laser test arms.

### Full refresh results

All 20 vendored base files matched 007. The 14 production modules
retained 557 approvals and 399 runtime checks. The three generated
sweeps reproduced the counts above, including the 3,997,222 path
appends. All 914 reader rows, 505 application rows, 1,138 filesystem
comparisons and 2,246 warnings matched. Each of the four execution
modes passed 1,953 cases. All 28 negative controls rejected their faults.

The group command now compares every test name and result with its
multiplicity. It checks per-crate totals, required cases, build success,
Cargo exits and the failure lists. Six scratch changes to the report
were caught, including renaming one failure and changing the dependent
count. The [full evidence](evidence.json) retains the Cargo failures
separately from the result of this comparison.

All 2,414 outcomes matched. Both Cargo commands exited 101 with 2,275
Contract passes, 116 failures, four ignored and 19 dependent passes.
The watcher passed on both sides. All 51 required tests reported ok.
Eleven account command transcripts matched, including two missing-driver
responses. The TypeScript export assertion remains untested. The group
command exited 0. No row advanced beyond rung 2.
