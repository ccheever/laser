# Graphics lowering research

**Status** Experimental. Keep shipping Rust. The six-path assignment
covers 2,415 source and test lines at Exact3 fa6a2bcc. The K group has
1,910 production lines before vendors, probes and adapters. See
[ownership and interfaces](README.md), [evidence](evidence.json) and
[the lowering plan](../PLAN.md). The local research record stays in
this group to respect the lane's write boundary.

## What was measured

[Observed] The Rust driver compiles the original private predicates
against the fixture and table vocabulary, malformed boundaries and
seeded prefixes. Four answers per word give 1,760 predicate results.
The scratch Cargo harness keeps the Rust bodies and adds probes for
private functions. It visits the expanded input of all four condition
tests, including the modified owner set. Its 2,684 rows comprise 347
tree traces, 448 ink rows, 144 tint rows, 188 schema and symbol cases,
1,232 placement and conversion cases, 144 expression walks, 15 visit
budget boundaries and 166 motion and keyframe cases. Repeated contexts
stay in the corpus. The driver shares identical replay calls for the
2,391 distinct JSON rows.
It compares emitted bytes, ordering, mask, first failure and indices
where present. Stock Cargo tests remain separate.

[Observed] On compiler 3214567e native optimized, forced sanitizer,
Pilot and Wasm passed 504 grouped tests. The production Lean build
approved 3,720 of 6,039 sites, leaving 2,319 residual checks. That
program now includes styles' K fold traversal and the shared occurrence
rows, which its adapter calls. Before that addition the same graphics
source gave 3,692 of 5,964 on 3214567e, against 3,685 of 5,961 on
335a4d45. Approvals rose by seven and residual checks fell by four.
The nine local base modules match snapshot 007. The pinned
adapter invokes styles' fold modes 0 and 3 using its own projection
service, with the original callback boundary for shared memoization.

[Observed] The sample mutates each of the 13 implementation files
three times with seed 1254. Two additional edits change the enclosing
SVG condition and the 32-arm limit. After adding cases, 39 faults were
refused. Two observationally equivalent faults remain in
[the register](mutation-survivors.tsv). Removing UTF-8 validation cannot
produce a byte match with a valid Apple spelling. Running the press
payload check for all targets still matches only the press handler
in the frozen tables. Revisit both if the schema changes.

[Limit] Sampling does not establish exhaustive branch coverage. The
Rust probes include generated inputs as well as observed fixtures.
The timeline and declaration checks use small catalogues. The private
length-choice probes check message text at a shared source position.
Untrusted projections, the full expression compiler, allocation failure
of the host and every possible tree depth are outside this comparison.

## Audit regressions

[Observed] A malformed child offset of 17 in an 18-word symbol
expression or 11 in a 12-word choice exposed an unchecked second
word. Both new tests trapped in Pilot before the repair. The validators
now require six-word or four-word alignment before reading that word.
The replay includes a legal adjacent child, a one-byte overrun,
offsets near the u32 limit, malformed UTF-8 and short or exact output
and stack storage. A native adapter uses checked conversions before
publishing offsets or lengths. Packed result lengths are low words.

[Observed] Resampling the two changed modules exposed two gaps.
One mutation treated text after an empty template as its first part.
Another accepted a typed expression with a missing or truncated child.
The new tests include both valid and invalid layouts. Both resampled
files now reject three of three trials. The other eleven files retain
their original pin and outcomes.

## Allocation, syntax and correctness

[Observed] A condition walk stages six u32 words per input node. It
keeps two words per nested fold, one pair per emitted node and one
reply per occurrence. The hoist work stack has 128 bytes for pending
else arms. A capturing caller can preserve the memo across requests.
A named private K visitor cannot close over that state. The explicit
request protocol also lets the harness assert order and charge once.
The directory and layout examples informed the ID and loan design.
No code from those examples was required.

[Observed] A separate plane for attribute and expression rows lets the
symbol pass report source sites without storing Rust objects. Ink needs
two words per emitted attribute. Tint needs three words per node plus
three per warning and message storage. The UI strings, role lookup and
choice of repair come from K. The adapter rebuilds the Contract syntax
variants, retains static schema borrows and applies returned effects
to the lowerer's icon and diagnostic sinks.

[Observed] Composition streams one animation at a time and retains
the lowest failing longhand index across entries. This preserves
attribute-major error order without allocating a rectangular list of
all easing stops. Explicit cursors handle comma lists, repeated items,
computed defaults and a reduced-motion wrapper. The pinned motion
parser needs a 104,448-byte f64 value buffer per active keyframe parse.
The test passes it from a fixed array. Wasm's default 64 KiB frame
budget refused the 115,296-byte test frame. A 256 KiB test stack works.
Production borrows that storage from the caller.

[Observed] The motion and color sources are unchanged copies from the
Exact3 motion dependency closure. The lead supplies num, base, plan,
schema and shared lowerer groups. The local algorithms cover projected
preorder walks, lexical lookup, decimal and unit fragments, comma
boundaries, status ordering and text assembly. No external Rust parser,
number formatter or color resolver is linked into the K library.

[Inferred] A single loop with an explicit frame-open bit was easier to
certify than a nested frame and attribute loop. Passing fixed arrays
as slices to comparison helpers also removed two failed cutpoints.
Improving diagnostics for these loops would help more than new syntax.
No language change is proposed. The Astra 6.3, Fable and Neon review
seats stayed open under the explicit prohibition on other reviewers.

## Visit budgets on 3214567e

[Observed] Rust stops `each_literal` after 4,096 visits and the length
checks after 4,096 shared charges. No earlier case reached either bound,
so an off-by-one in the K budget went undetected. Six Rust vectors nest
nine or ten shared `let` choices under zero to four ascriptions. They
reach 1,024 literals at nine levels and 1,357 to 1,359 at ten. Nine
vectors wrap 2 or 1,362 to 1,365 template parts in up to two
ascriptions. The `refX` refusal appears up to 1,364 parts with no
wrapper and disappears at 1,364 with one wrapper or at 1,365. The
harness checks the adapter's template rows against the regular layout,
then K rebuilds them in a 5,472-word local array. Changing the K bound
to 4,095 visits failed three of these cases. Setting the length budget
to 4,097 failed one. All 504 tests pass with the true bounds. The
resampled choices file rejected three of three faults.

[Observed] The first full run on the merged tree failed to build the
integration crate with `error[E0425]: cannot find function
cl_styles_fold_next in crate cl_ffi`. The styles adapter now drives its
fold traversal in K over `shared/occurrences.lsrk`. The dependency
selector had a fixed list of styles entries and took only top-level
styles files. Adding the entry gave `[LSR0101] unknown type
ClOccurrence`. The selector now exports every `cl_ffi` call made by
the installed styles adapter. It also takes the shared modules that the
dependency groups import, keeping only reachable definitions.

## Performance and adoption

[Observed] `bash check.sh bench` runs optimized Rust and K in alternating
order on the same 440 words, 100 passes per arm. On 3214567e all six
pairs returned 4,500 hits. [Raw samples](baseline.txt) give medians of
77,750 ns for Rust and 3,472,854 ns for K. The median paired K/Rust
ratio was 44.90. Every pair lost, with ratios from 42.32 to 52.54. On
335a4d45 the ratio was 43.99. Peak RSS for the combined process was
2,113,536 bytes. `oracle/rss.py` ran each arm in its own process. Both
arms showed 2,129,920 bytes in all six pairs. That is the process
floor and does not resolve the lookup tables.

[Inferred] The comparison includes a checked ABI call and linear word
scans for each K lookup. It measures this boundary, with no isolated
whole-lowering timing or per-arm memory attribution. A profiling pass
should separate that call cost from lookup, batch lookups and test a
length-indexed table. Profile repeated fold prefixes, class scans and
place deduplication on large views. These are candidates for future
work. No integrated parity or adoption claim follows from the sample.

## Independent failure in the additional consumer

[Observed] The full optional `exact-explore-engine` run passed 94 tests,
ignored one and failed all six `census` tests. Running just that target
on a fresh unmodified Rust copy failed all six. After sorting lines
and normalizing thread IDs both failure blocks had SHA-256
`7e4d0375c1f508643df335781980a3de49c1bd45070b762e69248d580ed3e386`.
The failures include `unexpected content, expected nothing` at
`tests/census.rs:551:58` and `EnvViewport::resize_with_sample: missing
step mapping or named exception`. This extra suite is not counted as
a passing dependent. Its `findings` target is counted separately.

[Observed] The same full run's rustdoc invocation failed with
`error[E0463]: can't find crate for exact_core_engine` while Cargo
artifacts were being rebuilt. A separate scratch replay with
`cargo test --offline --locked -p exact-explore-engine --doc`
passed the one compile-fail test in host.rs. That rerun does not
change the census result.

## Runtime evidence

[Observed] The default integration ran 205 lower tests, including the
four unchanged SVG cases. Cargo ignored three full-width operand tests.
All 25 exact-core-eval tests and all 18 tests in the separate explorer
findings target passed. A fresh marker after `cl_svg_in_svg` confirmed
at least one successful K return in each run. Fourteen private probes
on each side then produced 2,684 identical JSON lines, including the
order in which the SVG conditions were requested. Re-reading the logs,
the original test file, the joined programs, and all recorded checksums
confirmed the evidence. A zsh wrapper assignment to the reserved name
`status` failed after `check.sh` wrote the file. No such assignment is
in the checked-in launcher.

[Observed] The repository's combined `npm run check` timed out three
times, most recently with `Gate exceeded its 60-second budget.` and
`4 check(s) failed in 60.14s.`. The budget scan passed seven categories.
The remaining commands passed separately with 22/22 regression tests,
a successful issue format check and zero errors or unchecked references
across 328 LLP documents and 2,177 references. The time limit is unchanged.
