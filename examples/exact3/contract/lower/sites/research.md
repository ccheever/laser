# Contract sites study

## Region counts

The [baseline](oracle/baseline.csv) uses the rule in the README and the
original check_regions method with projected fields. Nine rounds each do
30,000 checks after warmup. The caller collects identical ID and message
bytes in both arms. K writes into lent space, while Rust formats a String
on failure. The Rust control repeats the same Rust loop. The process peak
includes both implementations. Variation on the shared machine and the
isolated workload rule out an integrated performance conclusion.

The parent join supplies base and foundation, including decimal and
bounded byte writers. The diagnostic ID has a static lifetime in Rust.
The adapter verifies it at the boundary. The last append returns CL_NONE
on capacity failure, so an unpublished prefix must be dropped.
The first 12 count cases match in both native arms, Pilot and wasm32. Inverting either equality is detected. That first slice still used Rust to record sites.

## Site map

A nested loop over two resource passes failed Lean at cl_sites_declared.
Extracting the row operation and passing an editable cursor verifies.
The caller lends storage for two rows per declaration. K owns cursor
advancement, the last @ split, conditional #else names, state and action
zip limits, tool filtering and region defaults. Node, span and instance
references stay in the producer's generation. K computes the binding
updates and last-writer order using plan projections of event IDs and
literal status. The adapter supplies the plan and syntax API results
and materializes the Rust collections. The public Rust types still
determine their field layout.

## Selection choices and authored arms

K receives result subtrees in postorder. The condition, lexical names,
subjects and opaque expression identities stay attached to their syntax
rows. K checks tree depth, turns written leaves into candidate zero,
offsets right-hand candidates, concatenates inputs in preorder, and
produces a separate Boolean tree for each guard. A single ID-copy helper
fixed a Lean cutpoint refusal on four consecutive copies. A flat open
addressed table stores the last authored ordinal per coordinate tuple.
An absent attribute bypasses lookup. The next-step functions order
builder and expression calls. Scope switching, state folding, expression
assembly, style and anatomy lookups and PlanBuilder are separate crate
operations. The hosted adapter calls their original APIs.

The arm writer validates framing before committing 34 bytes. A short
parameter load expands to a double negation and a Boolean load compares
against true. The number payloads use raw bits. The schema projections
are local to this group. No other module's types are redefined.

## Differential results

The initial region measurement gave median elapsed times of 3,076,024 ns
for Rust, 1,675,028 ns for K and 2,877,245 ns for the Rust control.
Each produced 3,220,000 diagnostic bytes per round. Peak RSS was
1,536 KiB for the combined process. The samples predate the final
compiler update and measure a small writer in isolation. For paired K
minus Rust times, the median was −1,395,167 ns and the middle half ran
from −1,584,092 to −932,272 ns using inclusive quartiles. Two rounds
were slower in K. The control minus Rust ranged from −539,992 to
272,630 ns. The measurement combines a binding call with the difference
between a borrowed byte buffer and allocation on the refusal path.
It excludes the hosted AST conversion, index storage and Plan cloning.

The first arm replay reported `24/29 passed`. Cases 0, 8, 16, 40 and
56 disagreed on a condition endpoint. The fixture numbered two uses of
one token separately on input and used Span equality on output. Interning
the input references under the same equality left all 61 original
expected arm results unchanged. The final projection supplies separate
outer and child syntax tags. K tests the admissible pairs. Five more
inputs cover a negated name with the wrong operator, a negated number
as condition, Boolean negation in a number arm, a negated identifier
in a number arm and nested negation.

The first integrated replay had 136 vectors in 25 groups plus eight private
state, capacity and invalid projection checks. All 33 passed on
optimized native, checked sanitizer, Pilot and wasm32. The production
join verified 551 of 814 Lean sites on compiler 2f0700f0. The remaining
263 keep runtime checks. The foundation and base helpers are included
in these counts. No private copy of a shared declaration is needed.
The parent join is retained for the aggregate and the exact same
library prefix runs on every target.

The vector checks inspect bytes and span references. Some vectors are
projections of larger pipeline tests. For example, the lazy-index check
compares counts and dispatch on a synthetic stream of unrelated rows.
The hosted tests supply the full syntax and check the actual lazy map,
the complete condition ranges and the region owners. The arm inputs
and hosted adapter share a serializer. Full Rust tests provide an
independent check on the resulting public records.

## Fault isolation

The targeted run copies each changed function and its transitive callers
under private names. Its failure must name that fault's test. The tests
of the original functions must still pass in the same module. All 49
faults were refused. The separate kmutate pass changes one production
file at a time in a fresh directory. It uses seed 1243, up to eight
attempts per file and the complete unmodified replay.

The initial pass missed a forced row conversion on nonnumeric results
and a missing condition endpoint. New tests distinguish a nonnumeric
leaf during rebasing and each half of a missing range. A targeted edit
keeps the original endpoint fault in the suite after adding the unary
syntax cases changed kmutate's sample. The equivalent input-length
comparison is explained in [the survivor list](mutation-survivors.tsv).
The samples are finite. A kmutate refusal can include compile rejection.
For example changing the exclusive range spelling in the style loop
does not produce valid K. The targeted checks require test failures.

Results of the initial `./check.sh mutations` steps, also runnable
individually with `python3 -B oracle/mutate.py FILE.lsrk` after the join,
were 31 refusals, one equivalent survivor and zero timeouts. The updated audit records are in [regions](oracle/regions.tsv), [sites](oracle/sites.tsv),
[choices](oracle/choices.tsv) and [arms](oracle/arms.tsv).

## Additional dependent failures

An exploratory run of `cargo test --offline --locked --no-fail-fast -p contract`
on the earlier adapter (before raw unary tags) failed. It reported
2,272 passes, 119 failures and four ignored tests, plus a failed
doctest build. This extra CLI suite is outside the rung 3 pass count.
The [case list](oracle/cli-failures.tsv) records panic locations. The
five failed test binaries reported the following totals.

| Target | Passed | Failed | Ignored |
|---|---:|---:|---:|
| it | 1817 | 111 | 1 |
| llp1248_wave1 | 1 | 1 | 0 |
| pages | 11 | 1 | 0 |
| ported | 7 | 2 | 0 |
| vnext | 17 | 4 | 0 |

For example, alert_parts reported `Refusal { reason: Table, detail: "regions.container"`
and ported reported `apps/frame/app.contract: the plan bytes differ`.
On stock Rust, selecting those exact 119 names in the same targets
with a separate target directory reproduced 117 failures, 116 at the
same location. The write-budget case failed its passing-write timing
on the adapter (10.112782 ms) and its breaking-write timing on stock
Rust (12.227556 ms). It also missed the latter budget on adapter retry.

The gallery test expects a scratch directory with no path component
named target. With the original TMPDIR under the Cargo target both
builds failed at gallery.rs:296 with `the gallery can't reach the app's packages`.
Both passed with a separate TMPDIR. Action inference reported
`action parameter inference did not terminate: [a{i}]` on the first
run, exceeding its five-second deadline. It passed on stock Rust and
on the original adapter executable rerun with EXACT_ROOT set to its
scratch checkout. An intervening direct invocation without Cargo's
environment returned `this binary is outside an exact3 checkout`.
These comparisons account for the observed test names. They do not
establish CLI parity on the final revision.

The CLI doctest reported `E0463: can't find crate for contract_lower`
and a missing exact_kernel_style rlib. On stock Rust the doc target
built and ran zero tests. In a separate preliminary run the origin
dependent passed 176 ordinary tests but rustdoc failed with
`E0463: can't find crate for exact_core_engine`. In each case another
Cargo invocation had begun rebuilding the same target from a different
source copy. The final gate runs the reference and the two adapter
suites in sequence. The supplemental CLI check uses a separate target.

## Repeat measurement

A [second set of nine rounds](oracle/final.csv) on 2f0700f0 gave
6,466,677 ns median for Rust, 1,366,892 ns for K and 4,633,796 ns for
the Rust control. The shared process peaked at 2,304 KiB. Median paired
K minus Rust time was −5,265,614 ns, with inclusive quartiles of
−7,373,117 and −4,199,024 ns. A single round was 1,935,897 ns slower
in K. The Rust control alone varied from 6,847,287 ns faster to
2,864,831 ns slower than its pair. The workload and byte counts stayed
fixed. Neither sample separates compiler effects from shared load.

## Integrated result

The [current evidence](evidence.json) covers the three assigned paths in the
parent plan's synchronous storage model. The adapter replaces both
implementation sections in the scratch tree. Comparison with the pin
confirmed the test suffixes, region test file, lower integration tests
and origin dependent sources remained unchanged. The reference copy
kept all implementation bodies. It appended two test-only module
declarations for private access.

With Cargo running sequentially, contract-lower passed 205 default
tests, including the three inline selection cases and the three region
cases. The three ignored operand-limit cases passed in a separate run.
The real dev dependent exact-engine-origin passed 177 default tests
including the compile-fail doctest. Traces created after successful
ABI returns record cl_capture_sites_is_mapped and cl_selection_program
for each package. A trace proves reachability. It does not show that
the dependent exercises every branch of either module.

These results apply to the assigned operations. The enclosing Rust job
in the adapter still owns backing allocations for public fields, lookup
sources such as expansion tags and extents, and the final Rust objects.
Other groups supply producer responses. Whole-pipeline K allocation,
performance and integration with every other group remain unmeasured.

Both ignored origin model cases passed separately. The single session
used seed 1243 and the full model exercised its 200 generated sessions.
The final total is 387 tests across both suites and both ignored runs.
For the first run the core and mutation steps ran separately. The model
extension ran on the same origin test executable after its default
suite. The default script now includes all steps in one invocation.

## Independent audit preparation

The compiler and toolchain identities in the [run record](evidence.json)
come from the environment and rustc. The script hashes the compiler
before and after the check. The production group contains no f32
arithmetic or reported silent finding. There is no serde codec in the
adapter. The helper for u64 decimal output uses the existing base
writer, which emits at least one digit. The region totals can reach
usize::MAX without truncating the diagnostic. Each expected diagnostic
is replayed with exactly enough space and every shorter destination.

The pre-audit host read Plan bodies for non-props and competing arms.
A malformed range could therefore panic before the reference accessed
it. K now requests a literal query only for a prop in a capture mode
that needs the query. Arm admission takes the full Plan byte store and
checks the binding range after all exclusion tests. The adapter recovers
the Rust Plan panic for refused accesses. The Rust harness catches this
panic and checks the corresponding K refusal. New vectors include a
nonzero code start, a valid empty range at the end of the store, an
overrun, offset addition overflow and a competing gap that skips the
bad range. The last case would have failed in the old adapter.

The updated replay has 154 vectors in 28 groups and eleven private
tests. The 138 answers from before the range fix did not change.
The native, sanitizer, Pilot and Wasm runs each passed 39 groups,
and all 57 targeted changes failed their assigned tests. Lean certified
553 of 825 sites, leaving 272 runtime checks in the complete join.
The first version of the precedence test used the reserved name
`out` and failed with LSR0002. Renaming that local to candidates fixed
the parse without changing the assertions.

Initially, skipping cl_selection_guard removed its trace but did not
change any harvested output. The reference and adapter now also compare
the compiled winner, guard and input bodies. The skip check requires
every bypass to affect an answer or fail the harvest. Counting absent
trace markers alone would leave the guard regression undetected.

The earlier clean run at ad076b60f was stopped after its mutation pass
when the Plan range handling changed. The next archive at f5a61c229
included the range checks and their Rust outcomes. Its mutation pass
failed with five unexpected survivors in arms.lsrk. The two conflict
edits admitted an unrelated class row as a conflict or changed the
effect of a non-style binding. The other three weakened the check for
the ordered gap axes and spelling. The tests now distinguish matches
from unrelated rows and supply a bad first axis, second axis or name
with a short output. A malformed pair must decline before checking the
capacity of an accepted record. All five edits are also isolated in
faults 52 through 56. The clean archive rerun uses eeb70c83b.

The separate run with RUST_TREE unset passed all 39 groups, all 57
targeted faults and the Wasm replay. I also applied the lead's
`join.import_records` to the final joined modules and staged types.lsrk
beside them. The generated imports were ClDiagnostic and ClOperand.
The result verified with the same 553 certificates and passed 39 groups
on each of the four builds. The standalone join remains available to
consumers of the parent driver.

The adapter probe observes 25 operations including the literal request.
All were reached. Each individual bypass produced a mismatch or failed
the harvest. The independent Rust answers include ten compiled bodies
in addition to the fixed vectors.

## Audit measurement

The [u64 count benchmark](oracle/audit.csv) uses the same workload and
3,220,000 diagnostic bytes per round. Nine rounds gave 5,439,856 ns
median for Rust, 2,481,174 ns for K and 4,158,082 ns for the Rust
control. Median paired K minus Rust time was −1,783,297 ns. The middle
half ran from −3,415,316 to −1,346,021 ns using inclusive quartiles.
The control ranged from −3,449,799 to 3,699,944 ns relative to the
first Rust run. Process peak RSS was 11,520 KiB using a dedicated
Python parent and getrusage on Linux. That figure can include the
launcher footprint before exec. The earlier external time samples and
this measurement use different instrumentation.

## Mutation rerun

The updated [arm results](oracle/arms.tsv) show all eight sampled edits
refused. The rerun tried the same edits as the failed run on each file,
including both positions on line 131. Of the 32 samples, 30 were
refused and none timed out. The [survivors](mutation-survivors.tsv)
affect the unreachable zero end of a decimal write and an input
capacity test whose second condition rejects the equality case.

## Archive result

The default `./check.sh` completed in one invocation from a Git archive
of eeb70c83b on Linux x86-64 in a directory with a space in its name.
The lists and SHA-256 digests of all 40 group files matched before and
after. The test suffixes in both modules, the region test, 20 lower
test files and 62 origin files matched the pinned Rust tree. The check
left existing evidence untouched. The new [run record](evidence.json)
was copied from scratch after completion. macOS arm64 was unavailable.

The seeded reference run compared one million text cases, including
338,118 written origins. An additional one-byte check rejected 31,232
invalid UTF-8 samples. One million bytecode cases gave 316,308 accepted
programs and 683,692 omissions. The full run matched all fixed vectors
and ten compiled outputs. It refused all 25 bypasses and passed 387
integrated tests, including the three operand limits and both model
tests. The 119 earlier supplemental CLI failures remain outside that
count.

## Independent review and compiler update 4

See [the response](AUDIT-RESPONSE.md) for all five findings. Before the
production edit the E13 replay failed at `test_cl_sites_body_0` on all
three engines (40/41). The old binding loop failed the new size check
with `per-row cost grew by 15.996119679812573x`. The updated join under
9d7587d8 includes base 006. Both the standalone join and the lead's
import_records path verified 557/833 sites and passed all 44 groups on
native, sanitizer, Pilot and Wasm. There are 169 Rust vectors in 29
groups and 15 private tests. A repeat with RUST_TREE unset rejected
all 68 targeted faults. The new binding pass retains checks on ID
arithmetic, page offsets, available capacity and indexed output writes.

The first Wasm binding-page test reported `undefined !== 1` after the
arena grew guest memory. A new JS view of the same result byte read
the correct value. The harness now grows memory by one host page for
the result and refreshes the byte view at each access. The first
empty-placeholder test failed at `test_cl_sites_declaration_limits`
(43/44) because its fixture included an additional action in a loan
sized for the resource and its placeholder. Lending just the resource
row preserved the exact size assertion and the original broader tests.

A [new region sample](oracle/update4.csv) kept all nine rounds and
3,220,000 diagnostic bytes per round. Median times were 5,860,458 ns
Rust, 1,599,682 ns K and 5,900,479 ns Rust control. The median paired
difference was −1,369,956 ns with inclusive quartiles −4,260,776 and
−1,117,968 ns. Control minus Rust spanned −3,012,842 to 3,136,459 ns.
The combined peak RSS was 12,288 KiB. These are elapsed times on the
shared machine. The binding size check uses process CPU time instead.

The full archive rerun of 98b1d8081 passed in one invocation and left
all 41 group files unchanged. The [audit response](AUDIT-RESPONSE.md)
gives the updated counts, timing regression and both mutation samples.
The recorded source hash includes the lead's current base files. The
adapter harvest matched the original test crate's 169 vectors and ten
compiled bodies. It failed each of the 26 bypass trials, including
the maximum-parent check. The integrated suites again passed 387
tests. The earlier exploratory CLI failures were outside this rerun.
