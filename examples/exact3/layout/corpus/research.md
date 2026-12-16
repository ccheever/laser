# Layout corpus port study

## Scope and evidence

Frames covers box_page, geometry, ranges and scroll_hosts, or 793 Rust
lines. The lead also owns the 13 [inline files](inline/coverage.csv)
with 2,468 Rust lines. [scope.tsv](scope.tsv) and [GROUPS.tsv](GROUPS.tsv)
track the published groups. The lead took all remaining groups in dependency
order. Only frames appears in the root coverage table. Each of the
other fifteen groups records its own results. The stock corpus is
a binary. The real cross-crate consumer includes box_page.rs by path
in layout/parity. See [README.md](README.md) for the ownership boundary.

## Geometry

The first slice checked unpublished indices. Reversing the expected
piece-count guard failed 19 of its 51 distinct cases. The full recorder
includes the pin's source and runs the four embedded geometry tests
with recording receivers. A second run uses the original comparator
to supply differences, exact comparison counts and omitted node lists.
The recorder includes empty and absent cases, signed extrema, individual
dimensions and deterministic combinations seeded with 1186. Its 130 calls
give 101 distinct inputs and answers. K checks construction and malformed
or short tapes separately.

K uses four passes. Inline boxes compare by ordered pieces. A nonempty
expected piece list with no published pieces increments an omission
counter and leaves later boxes eligible. The whole-list query keeps
scanning after the first mismatch. The adapter replays the reported
work count to the test callback. Production calls expose no per-edge
host callback. A borrowed tape replaces boxed vectors. The caller owns
the raw memory, K owns indexing, capacity checks and publication. The
diagnostic ABI uses the comparator's 23 edge names and u32 node IDs.

## Ranges and pages

The 14 corpus IDs and both sets yield 19,000 disjoint seeds. The recorder
walks each set through the Rust iterator, checks containment and selection
against the actual declarations, and stores family order, boundaries, UTF-8
paths and nine selection errors. Invalid ordinals have a sentinel. K owns
the bounds and name tables. The Rust view retains borrowed static variants.

The recorder calls the fractional-grid generator for all 50 pages and
reconstructs the corresponding response arrays from stored measurements.
It adds three markup cases and fourteen JSON inputs. K owns byte counts,
UTF-8 checks, the template, operation sequencing and validation of six
signed integers per row. A malformed suffix never publishes a row count.
The browser query script is literal content from the pinned source. Page
digests in the actual consumer exercise K at runtime. The pinned browser
could not be probed here. A scripted child checks process behavior only.

## Scroll hosts

The recorder wraps the stock activation and policy calls. It saves the
actual publication sequence, flags before and after the call and the next
bars. It follows the engine threshold test's stratum filter and paired
biases, runs the scroll-measure controls and adds 24 seeded batches of
40 publications. The 1,681 rounds include repeated publications and frozen
measurements. All 899 input trees are checked on regeneration. Replay
coalesces identical tree/answer pairs to 249. Separate cases cover all 25
axis pairs, both initial modes, direction, zero and large gutters, and 108
signed rounding comparisons. Arithmetic follows release Rust, including
wrapping the half-pixel addition.

The owner holds dense zero-based readings behind a one-based node API.
The operation rolls back partial growth before refusing capacity. A zero
payload and a missing reading have different meanings. Private tests cover
rollback, replacement, eligibility, malformed storage and the maximum
representable slot. Generated session tests cover per-round lifetime and
separate posts and reads. The host retains the live Exact3 solver. The
portable Wasm claim covers the frame, range, page and bar functions. The
measurement owner uses the separate native owner build.

## Dependencies and authoring

Base snapshot 007 supplies cursor, decimal, UTF-8 and JSON token routines.
The frames adapter sends JSON directly to K. Its local dependency
projection is the overflow part of document::computed in
frames/scroll_hosts.lsrk. It applies element defaults and the sorted
overflow declarations, then uses layout/api's vendored overflow pair
normalization. The styles group still lacks the live computed style
writer needed to replace this projection. The four files make no
SHA-256 calls. The surrounding tests keep their original digests.

The shared integer records compiled as native imports in geometry and
ranges. The combined ABI joins sources in fixed order. Building a Wasm
test wrapper reported Lean cutpoint failures in the long frame and
scroll refusal tests. Extracting display and single-field validation
preserved the checks and certified both. Darwin's bundled lld rejected
the SDK stubs. A scratch clang driver drops just -fuse-ld=lld for tests.
The compiler and reference remain unchanged.

## Timing and limitations

[bench.json](bench.json) contains nine alternating blocks. After 1,000
warmups each path compares 64 equal boxes with ports and two text rectangles
12,000 times. The checksums match. Compiler 3214567e produced these medians.

| Path | Time | Median process peak, bytes | Paired time relative to Rust, ranks 2, 5, 8 |
|---|---:|---:|---|
| Stock Rust | 13.19 ms | 2,260,992 | 1.00, 1.00, 1.00 |
| Repeat Rust | 14.72 ms | 2,260,992 | 0.49, 0.95, 3.03 |
| K with prepacked frames | 93.55 ms | 2,260,992 | 3.81, 5.31, 16.77 |
| K through the adapter | 121.01 ms | 2,310,144 | 4.31, 8.61, 24.16 |

The prepacked path includes validation and ABI calls. The integrated
adapter allocates and fills two tapes per invocation. Process peaks include
all starting representations. The repeat control measures noise on the
same Rust path. The wide spread under heavy shared-machine load precludes
a stable speed ratio or attribution of the entire difference to packing.
K was slower on this workload. Keep shipping Rust.

## Misses during verification

Reusing one Cargo target with several copies of the package can let an
instrumented test executable stand in for the original. One development
run reported 174 failures including the two recording tests. Its panic
named scroll_tap.rs, which does not exist in the stock tree. Stock builds
now use a separate target. The gate checks the number of test executables,
rejects recording-only names and checks page calls in each direction.
The adapter links against freshly generated K archives. Replacing either
archive also rewrites its Rust include, so Cargo sees logic-only changes
even when the ABI stays stable.

The first fault sample exposed an unobserved owner counter, a zero-filled
hole that could appear to be a real measurement, a maximal index check,
gutter range and parsing branches, and an out-of-range JSON integer. Added
tests distinguish these cases. The large node limit uses a checked slot
calculation so the last legal index can be exercised without allocating
gigabytes. A mutation that removed the only growing operation in a loop
had to be stopped. Each sample now has a per-process CPU limit. The two
behavior-preserving changes are explained in mutation-survivors.tsv.

The [full sample](oracle/mutation-sample.tsv) records 40 faults in each
of five files with seed 1186. Of 200 faults, 198 were rejected and none
timed out. The two survivors change the ignored Boolean result of a
short-circuiting helper or compute the same iterator end sentinel by a
different branch. This is sampling. The checks do not show that every
possible edit will be caught.

## Integrated results

The isolated stock and adapter suites produced identical totals and
diagnostics. layout/parity passed 161 tests and ignored 39. The adapter
reported three K page calls. layout/corpus passed 304, failed one and
ignored 130 across its three targets, with 50 page calls through K.
The failing test is
`controls::paragraph_edges::paragraph_edges_match_the_browser`. Its eight
unretained rows concern nested levels 2 and 3 at 30, 40, 50 and 80 pixels
under RTL BreakSpaces. The gate leaves the list and assertions untouched.
See evidence.json for the complete diagnostic. This prevents rung 3.

The extra test of child traces compares the untouched read function and
the adapter in one executable. It supplies only the process under test
with a local command in place of Bun. The six scenarios check spawn failure,
early close, unsuccessful exit, malformed rows, empty rows and two published
rows. The debug-only solver test passed the original 12 work observations,
including 128 posts and 128 lookups for two rounds with 64 grid scrollers.
Repeating those layouts increased posts to 256 while lookups stayed at 128.

All 26 named behavioral mutations in the gate produced a test failure.
The full command exited 3 after writing [evidence.json](evidence.json).
It preserves the upstream regression even when both diagnostics match.

## Integration after the group split

The native and Wasm probes import all 28 shared records as scratch siblings,
pass each record to a different module and back, and check all 159 fields.
Imports can replace concatenation for these declarations. The owner build
requires a standalone module and the shared layout helpers reference private
constants. Those boundaries still need a scratch join. The aggregate also
joins the portable sources to expose duplicate definitions before integration.

[Inline research](inline/research.md) describes the two independent
tree projections, external job callbacks and omitted-rule comparisons.
The additional debug-only failure concerns the same eight BreakSpaces
cases. With every rule enabled they already differ from the capture.
Consequently the omitted-rule witness excludes them and reports them
gone from the kept list. Both diagnostics come from the unmodified tests.
The base 006 SHA-256 implementation is used unchanged by inline. Only
the temporary build normalizes indentation.

## Styles and generated reader audit

The declaration and HTML layer passed all 57,000 seed renderings, 948,740
property edits and comparisons, and 549 three-arm and Wasm tests. Eleven
individually compiled faults were detected. The rendering bypass failed as
required. See styles/research.md for the remaining live style dependency.

Seed 0x11860003 exercises page rows, gutter JSON and range selection.
Seed 0x11860004 exercises row counts, field matching and ordered kept
differences. Each program compares one million inputs per entry. The
first inline run differed on trial 13. For a row containing only the
expected name, the missing digest must fail at the second field. This
was corrected and the complete run passed. The Rust string comparisons
use str::lines, split on tab and BTreeSet differences. The JSON comparisons
use the same serde_json types as the reference, only in the oracle.

## Generator and dependency checks

The generation adapter now passes all 19,000 Node equality checks. All
84 counts for the three variety keys in 14 corpora and two sets agree
with Rust. The test compares refusal precedence on additional synthetic
trees. All 233 tests passed on three arms and in Wasm. Ten faults and the
adapter bypass failed. The integrated release result is tracked separately.

The 05:07 read of WORKAROUNDS.md added R13. The integration scan had listed
old number, pull and radix files for corpus. Every one of the eight local
copies already matches snapshot 006, including those three. oracle/vendor.py
now prints every matching snapshot and rejects missing or stale copies.

## Integrated groups

The [style writer](styles/research.md) and [seeded generator](generator/research.md)
now run before [fragment projection](engine/research.md) and
[capture comparison](captures/research.md) in the scratch suite.
K uses one frame representation across the three groups that read it.
The Rust ABI adapters make temporary copies of that representation. The
original benchmark measures frame comparison, so it does not establish
the cost of rendering and generating a complete capture set.

The [computed group](computed/research.md) normalizes 72 comparison
rows with four additional border styles. In the reference suite the
computed module is test-only. The comparison harness supplies raw values,
including malformed repetitions, to exercise that boundary without a
running browser. The single-repetition fault exposed an empty-only case
in the first vectors. The replay now distinguishes it from an omitted
nonempty track.

Root checks of different commits use separate output slots, including
the integrated Cargo target for each slot. The original scratch root
shared Cargo's build lock with unrelated recorder builds. Each slot
keeps the same two-job limit, test selections and locked dependency tree.

[Ledgers and reductions](ledger/research.md) share a K traversal with
the shape-key builder. The matched-seed floor uses flags relative to the
corpus seed interval. It accepts out-of-order development rows, while the
held-out format rejects overlapping ranges. The offline reducer harness
tests the original ledger and source binding against the original inputs.

[Control markup](controls/research.md) and [block controls](blocks/research.md)
use separate Rust representations. Control markup counts boxes while
rendering interleaved text. Block cases use the generated document tree.
The block sweep check records numeric coordinates and typed choice
ordinals from the original loops. Replacing the loops in a scratch copy
allows a second comparison on the complete ordered vectors of names
and nodes. This catches changes to a choice as well as an error in the
product order. Fully materialized trees have a second oracle on the
ordered property tape.

[Column controls](columns/research.md) exposed a limitation of the
tree-only differential. The native adapter originally named a length
variable n and shadowed a column count used in the label. Comparing
the whole ordered list caught that change. The repeated negative trials
now verify an omission from each parameter stream and each tree builder
against an unchanged copy of the reference function.

## Compiler 9d7587d8

On the first full rerun, the eight-group joined library including inline
had 4,869 approved checks of 6,894 on each target. The remaining 2,025
sites retain guards. Comparing native approvals at the same site totals
to the previous compiler gave one fewer for inline, two fewer in styles,
three fewer in generator, two fewer in captures and two fewer in computed.
The engine and ledger counts stayed constant. The measurement owner
still had 9 of 21 approved. The larger capture Wasm test total includes
new suffix checks. These numbers distinguish Lean approvals from the
backend count of emitted checks, which is a separate statistic. The
new limits on equal-at-offset probes are tested on short suffixes. The
port keeps the checked indexing and arithmetic paths. Regenerating
every corpus observation left the stock and integrated diagnostics
unchanged.

[Grid controls](grid/research.md) also use signed division in the
rectangle-only alignment seed. End placement leaves the vertical value
alone, so tests initialize it with a nonzero value. The template ABI now
names the temporary coordinate array lc_params to avoid shadowing a
track, row label or node in the original Rust scope.

## Final control groups

[Flex](flex/research.md) compares both the typed templates and control
replays from stored draws. One sampled mutation skipped an allocation
error while parsing an opening brace. The new case leaves room for
only the root. The missing span must report an allocation failure
before the parser can diagnose unbalanced input. The sample then
rejected the same mutation.
The solver removal tests have a separate workspace and their own
[results](flex/removals.json). The original test stops at the first
source pattern it cannot find. The supplementary `./flex/check.sh named`
uses the original script's rule arguments to resume with each untested
suffix. It records failures and exits unsuccessfully if any rule fails.

[Position](position/research.md) uses an independently tested pattern
parser and typed placement tables. The final suffix of the RTL sweep
changes the set of admissible directions depending on whether the next
box is inline. A single rectangular product would include extra cases.

[Replaced elements](replaced/research.md) exercise both tree encodings.
SVG cases have to distinguish omitted intrinsic dimensions from a view
box. The adapter now accepts a test-only SVG without a view box.

[Equivalence](equivalence/research.md) compares the intermediate span
map, text owners and properties before asking the engine for geometry.
Symmetric padding originally produced extra edits even though both trees
rendered alike. The new implementation reuses the destination property
when the transferred value matches it. Malformed frame maps are checked
against the original panic text. Rust still applies the edits, runs the
solver and reports differences.

## Shared operations on compiler 335a4d45

The first inventory in 508ab9185 covers 82 partially ported Rust files.
A source line can depend on more than one type. Summing the per-interface
line counts would overstate coverage. The separate 12-line ignored test
requires changes in the pinned solver sources. It has no local type to
publish. [NEEDS.md](NEEDS.md) gives the transfer to each external owner.

The original 28 records, including all 159 fields, retain their layout.
The [export list](EXPORTS.md) gives the six new declarations in their own
modules and the 81 public operations. One caller owns each invocation.
Arenas reserve bytes, use row indices and can be borrowed across a K call.
Spans refer to sibling storage and never outlive it. A caller drops the
draft if a multi-row append fails. A successful publication copies the
complete representation into the caller buffer. No host retains an arena
handle. The function parameter in visitors.lsrk chooses a named predicate
at its call site. Stored behavior uses tags and matches, for example in
builders.lsrk. The job controller calls the existing K poll logic and
validates full-width tickets. External solvers still supply polls.

Each publication ran the sibling consumer and the full native and Wasm
library builds. [The per-module gate log](shared/gates.tsv) records hashes
and Lean counts in publication order. The actual sibling graph tests the
public calls. A monolithic copy would turn every public arena loan into
a host export, which Wasm refuses. The flat build only makes those shared
functions private. No public entry ABI is rewritten. The private owner
measurement test remains a separate native executable.

The [sample manifest](mutation-pins.tsv) retains a pin and digest per K
file. Replaying a file with an edited source or stale mutation line fails
the reporting check. The 26 new modules and two edited constructors were
sampled under Update 6. The reader dispatch test checks all 72 fields.
Its two equivalent changes concern an unreachable index and an index
always assigned to the other branch. See [the reasons](mutation-survivors.tsv).
This sample is separate from the behavioral faults in the main checks.

After merging 549c1a092f, all 24 base dependencies matched snapshot 007
without a local edit. The four layout API files match the owner. The
compiled overflow declarations and routines still have SHA-256
`9d6e262238eb6150701f0cdfa248ee4d6d961d2ec0cd4314a2e731d59db979bf`.
The accepted-root declaration and session accounting still belong to
layout/api. No additional coverage follows from copying those definitions.

## Publication checks and layout API integration

The full command on 33fccc41a4 took the first adoption through all 15
group scripts alongside frames. Each group returned zero. The 126-source
library verified 8,400 sites and retained 2,700 on both targets. Its
joined hash matched the properties entry in [the log](shared/gates.tsv).
The command exited 3 on the paired paragraph failures. Each of the 26
publication commits retains the actual joined proof. A history audit
checked every build hash, both targets' counts, replay arms and Wasm
totals against the table. The log now includes each source commit and
the digest of its sibling tests. The reporting check ties retained
samples to unchanged implementation and test bytes on their original pin.

The merge of e8e8008207 supplied the [layout job API](../api/EXPORTS.md).
`./check.sh providers` uses its four unchanged modules. The API's
frames.lsrk and the corpus frames.lsrk have different owners, so the
driver stages a separate sibling directory. Both paths exercise two
ordered requests, a rejected out-of-order reply, a rejected stale job,
delivery to the suspended frame and resumption of its continuation.
The accepted path walks published fragment zero. The refusal retains
the provider's error and denies the walk. A scripted reply supplies each
solver outcome. This tests the protocol and earns no new file credit.
See [NEEDS.md](NEEDS.md) for the exact-coordinate requirement.

The compiler moved from 335a4d45 to 3214567e during the full rerun.
The first paired suites had already reproduced the reference failures.
I stopped that aggregate in the engine group and restarted the full
command on the new pin. No mixed-compiler aggregate is used as evidence.

## First check on compiler 3214567e

The joined library gained one Lean approval on each target, from 8,590
to 8,591 of 11,405. The root producer gained the same site, from 7,325
to 7,326 of 9,596. The standalone ranges import moved from 128 to 129
of 195. The 28-record probe still checks all 159 fields. The shared
sibling graph verifies 359 of 558 sites. The separate layout API consumer
verifies 99 of 147. Both counts agree across targets.

All `laser test` calls use one explicit file. The runner now checks
version 2, the requested path, the complete entry status, the individual
case states and both totals. It requires a successful command and a true
`ok` result for the unmodified code. A mutant must run to completion
and fail at least one test. A rejected file with no selected tests was
refused in a separate smoke check. Native executables have a one-hour
timeout on the shared host.

The initial root checks on this pin started before the report validator
was updated. A separate rerun of `builds`, `replay_all` and `challenge`
in a fresh output directory checked all 32 root test entries with the new
validator. Every count and every fault result agreed with evidence.json.
The separate counter fault uses the native owner ABI. The sibling checks,
layout API tests and group scripts ran with the new validator too.

The standalone styles, engine, captures, computed, ledger, controls and
equivalence builds each gained one approval on native and Wasm. None
of the other standalone builds lost an approval. The comparison uses
the completed viewport producer for blocks and the 33fccc41a4 archive
for the other group producers. All 15 group scripts returned zero.
The full command retained exit 3 for the paired paragraph failures.
See [the final comparison](REPORT.md) and [combined.json](combined.json).

## Population generation on Update 7

The first generator differential exercised a K set with Rust keys.
The integrated generator now takes only a corpus, a set and caller-owned
buffers. The same K call produces each ordered tree and renders all three
keys before inserting them into the shared byte map. A one-seed comparison
checks exact bytes per family before the population totals can conceal
a projection error. The recorder keeps the previous vector prefix and
adds 19 single trees, 19 prefixes and all 28 sets. See
[generator findings](generator/research.md) for retry and ownership rules.

## Block margin cases on Update 7

The Rust recorder produced 138 complete names and trees from the two
original functions. The K path derives both the label and each typed
property from the same table of signed pairs. The bridge unpacks a
length-prefixed name and the returned preorder tree. Separate bypasses
target the two calls. The 452 tests per arm and in Wasm now include both
streams, exact and short destinations, family names and end markers.
See [the block checks](blocks/research.md).

## Group ownership and verification after the staffing change

The earlier group ports remained in place when the staffing list reopened.
No other group implementation arrived in a merge. The lead resumed each
open group in dependency order. Frames already had four complete rows.
The generator closed its last partial row through the population check.
Blocks retained its lead and completed a second row. The other groups
retain the boundaries in their coverage tables and the reproducers in
the lane's BLOCKERS.md.

For the twelve unchanged groups the check compared each group's paths
with the pinned scope, its source with the earlier port at d243d871d2,
its evidence with both pins, and its differential counts with Wasm.
After each ownership commit and merge, the crate's `./check.sh joined`
ran on an archive of that commit. To repeat a particular build, use the
corresponding revision below in `git archive` from the repository root.
Extract `examples/exact3/layout/corpus` and `examples/exact3/base/snapshot`
together under scratch. Run the joined command in the extracted corpus
directory with the lane environment. Each compiled the same 152 sources
and verified 28 record imports. The [joined result](shared/joined.json)
includes the source digest and both targets.

| Group | Revision |
|---|---|
| engine | `e24c6e7593` |
| captures | `723d27d03d` |
| computed | `bdb135870f` |
| ledger | `ebdb7a7d93` |
| controls | `76e205043e` |
| inline | `15212ac2d2` |
| columns | `74ad25e9c3` |
| grid | `85e73fca6d` |
| flex | `e19e2869f2` |
| position | `deaf59d313` |
| replaced | `c86c8ca8da` |
| equivalence | `0c4ca03443` |

## Final check with population and margin generation

The full root run ended on December 15 at 19:29 Pacific. The integrated
library verified 7,507 of 9,863 sites. The joined build covered all 152
portable sources, verified 8,770 of 11,663 sites and retained 2,893
runtime checks on each target. Both counts increased with the additional
code. The compiler stayed at 3214567e through the merge of aa4e82d684.
The merge supplied no new corpus changes. All 15 group scripts passed.
The root returned 3 for the paired paragraph failures. The package and
parity suites, the debug checks, counts by target and the timing sample
are in [REPORT.md](REPORT.md).

The two removal runs used the integrated library's source digest.
The 12 draw removals passed. The separate named run reached 54 rules.
It matched 42 with 2,046 edges and found exactly the 12 stale source
anchors from the preflight scan. The original control target and both
removal commands still fail. The corpus oracle and fixture files
were left unchanged.

## Staffing and shared records at aa4e82d684

The coordinator can assign thirteen published groups. The lead retains
inline, the most requested unfinished group with six direct clients.
Frames and generator are done at the file level. All paths and dependency
columns remain unchanged. The latest merge brought no new group source or
type request.

The import test now discovers public records in the 26 published shared
modules alongside the 28 frozen records. It names the defining sibling
directly in both the caller and round-trip helper. All 34 records and
195 fields arrived unchanged on native and Wasm. An import avoids a join
for these types. The owner, private constant and path reproducers in
BLOCKERS.md still describe the remaining build boundaries.

## Owner qualification and returning the K answer on 3214567e

The old owner result on 2f0700f0 no longer describes the frozen records.
I compiled a native owner for each of the seven source modules that publish
records. The 28 records in shared.lsrk imported directly. Three calls
interleaved across two instances checked each field and independent state.
The other six source modules contain operations. Each owner build refused
the dependency even when the import named only the record. Adding an unused
function to a declaration-only publisher reproduced this result. The
[owner evidence](shared/owner-imports.json) records the split. The ordinary
native and Wasm sibling probes still cover all 34 records and 195 fields.

The digest choice in [inline](inline/research.md) is now a production
caller of shared/digests.lsrk. The K function receives both page inputs
and discards the unused pair. Three fixed K tests and the live adapter
exercise it. The 19 scratch substitutions check that K output reaches the
15 original case producers and four other return paths. Browser I/O,
external style conversion, original solver handles and frame retrieval
remain open in the inline group.

## Replaying unchanged faults

The last complete isolated run recorded the compiler pin, binary digest,
the Exact3 pin and individual failing counts. The generated programs
remained in the isolated build directory.
I indexed the evidence at b3c13542cb against the retained translation units,
verifying the original evidence bytes and the final changed unit for each
group. The [index](oracle/seeded.json) covers 254 independent refusals on
3214567e. The positive replays, Rust answers and integration checks always
run. The fast selector test rejected five of five generated changes. It
also rejected three explicit substitutions, including swapped source pairs.
[The selector record](inline/oracle/selector.json) hashes both commands'
inputs. Earlier supplementary samples retain their original compiler pins.
They do not establish results on a different compiler.

The paired gate compares named failures, totals, diagnostics and exits.
An empty suite, missing test name, build error or different outcome is a
failure. The stock paragraph discrepancy still blocks rung 3 even when
the paired check passes. Strict mode additionally requires green suites.

The full paired check on 061e9739e5 finished at 20:13 Pacific with exit
zero. A separate replay of the ledger and controls group scripts confirmed
that their offline transcripts do not grow on subsequent checks. The
19:54 and 20:13 integration checks still found aa4e82d684 and no incoming
corpus requests. The [report](REPORT.md) retains the earlier launcher
failure, the exact test counts, the reference failures and the prerequisites
for further coverage.

## Fleet build scope on 3214567e

The build-only command used the integration harness's input list. That
harness links inline separately for its Rust tests, so a successful
build could miss a broken inline or shared module. The old source had
SHA-256 `4bba5c44dec327c5875e9ce7d67214d3cf044da7a853764ee856d36de9a2d582`.
The build-only command now uses the full gate's ordered, deduplicated
source list. It compiles the measurement owner as a separate native
library and retains the standalone geometry and ranges import builds.
The adapter and the removal probes continue using their existing linkage.

I cloned the local integration repository at aa4e82d684f. The existing
command passed in 19.64 seconds. After a local fast-forward to e2fed9d722,
`./check.sh build` passed in 25.86 seconds on a clean checkout with a
separate output directory and a nonexistent Rust tree. The five commands
were all `laser build --release --lean` invocations. The source SHA-256
was `2aaed0fe5511efbb95e100c60fd1395de7213f4f27f0455f51f51cca24106e37`.
It agrees with [combined.json](combined.json) and the independent
[joined run](shared/joined.json). Their group lists, shared modules and
Lean counts agree too. The 586,178-byte Wasm result matched byte for byte.
The clone remained clean.

I checked both failure paths on a disposable copy. A new manifest row
whose K entry called an undefined function failed the native build with
a `[LSR0102]` diagnostic for the unknown function `missing_group_symbol`.
With the original
manifest and `LASER_WASM_CC=/usr/bin/false`, native compilation succeeded
and wasm32 failed. Both commands exited 1 and removed the prior scratch
`build.json`. No group file or shared declaration changed in the port.

## Source list completeness

A clean clone of the integration repository fast-forwarded locally to
d32679de0a passed the build in 15.98 seconds. Then I added a file only
in a disposable copy, leaving the checked-in sources alone. Put this
in inline/extra.lsrk to reproduce the missing-entry case.

```
pub fn lc_control_added_to_inline() -> u32:
	return missing_layout_implementation()
```

The old command returned zero because inline/join.txt did not name the
new file. The joined source contained no lc_control_added_to_inline.
With d0dd113b23 the same command exits 1 and identifies both paths.

```
inline/join.txt omits portable K: inline/extra.lsrk
```

After adding extra.lsrk to the scratch list, compilation fails with
LSR0102 for the unknown function missing_layout_implementation. Neither
failure leaves a successful build.json. The production scan also checks
the frames source list. Separate checks covered nested directories,
manifest comments and ordering, an explicitly selected vendor, discovery
without a list, a standalone owner, test and fixture exclusions and a
path outside the group.

On d0dd113b23 the clean clone built all 16 groups in 19.24 seconds.
Its five compiler commands, manifest, joined source and Wasm binary
matched the first run. No production K or vector changed.

## Three-group integration

On December 15 the integration branch advanced to 9103dc16d5. Captures,
computed and ledger changed 209 files. The old build omitted the shared
modules now needed by the adapter. Its clean checkout failed in 0.73
seconds with LSR0101 for LcCounts and LSR0102 for lc_capture_relocate,
lc_browser_session and other canonical helpers. The fleet build uses the
same manifest collector as the portable joined check. The separate
combined adapter also includes shared/*.lsrk through the adapter entry
in oracle/aggregate.py. Private imports are resolved in each overlay's
own directory. The combined workspace selects the captures Browser.
The computed group's own test exercises its session instrumentation.

I fast-forwarded the same disposable checkout locally from 9103dc16d5
to 7d92e6f7d8. With a new output directory and RUST_TREE pointing to
a nonexistent path, `./check.sh build` took 44.30 seconds wall time,
35.62 user and 1.34 system. Git stayed clean. The five commands were
Lean builds. No Rust or test command ran. All 190 sources, 27 shared
modules, 16 group lists, build counts and the joined source hash matched
the independent [joined evidence](shared/joined.json). Direct byte
comparisons of the joined K and Wasm artifacts also passed.

### Capture length and page budgets

The old shared helper accepted a 64-byte digest. The pinned captures.rs
takes 16 SHA-256 bytes as lowercase hexadecimal text and checks 32
characters. The corrected test failed on all three K arms before changing
the helper. It now accepts 32, rejects 31, 33 and 64, rejects a span one
byte past the end, and exercises relocation at the exact bound. The
producer retains character validation. A fourth generated change from
lo<hi to lo<=hi stalled the native binary search on an absent seed.
I terminated that trial and credited no refusal. Repeating the original
three-change sample for this edited file refused all three in the fast
stage. No fallback ran.

The computed group needs row indices beyond one arena's u32 byte
capacity. [The page module](shared/pages.lsrk) uses row bases and a
separate global publication bound without widening LcNode or LcProperty.
[Three tests](shared/tests/pages.lsrk) use small allocations with global
indices of 100,000,000 nodes and 200,000,000 properties, and an additional
case at the missing-ID sentinel. They exercise address arithmetic and
cross-page publication. They do not allocate that many rows. The four
generated changes failed the fast stage. Both focused sweeps used one
job with seed 1186. [Their inputs](shared/audit/inputs.json) retain
the script, test, compiled dependency and binary hashes.

### Integration failures assigned to group owners

The new captures, computed and ledger reports were produced on Linux
at the same compiler revision. Their binary hashes differ from this Mac.
I kept the committed reports intact and ran each group's script in a
disposable copy. The sample ledger now keys survivors by path, line
and both expressions. The ledger group has two different changes on
line 133 of ledger_batch.lsrk. Its three 40-change tables are counted
separately from the two-change samples in its original index.

* The captures check ran 441 tests per target before pins.py reported
  `mutation inputs changed, inspect affected units`. Comparing the
  fingerprints identified changed drivers oracle/check.py and
  oracle/group.py, and changed units for documents, flow, rows and
  transfer. No stale entry earned a local refusal.
* The ledger provenance check reported `stale mutation sample: ledger_batch`.
  The binary, joined dependencies and input inventories also differ
  for representative_rows and witness_context. The old inventory includes
  unrelated vendors on disk, including neither of the two new computed
  base files nor its two corpus dependencies.
* A separate call to ledger/oracle/connected.py failed with
  `[LSR0102] unknown K function lc_message_box`. In a disposable process
  I appended shared/messages.lsrk to inputs.shared and ran connected.build()
  again. The same five groups then built on both targets with 5,630 of
  8,210 sites approved. The shared source hash was
  `e0fc6a787b3a84fa6b55dce87a26378cf1ac2a76a0f66ae06b038880bf19e112`.
  The group retains ownership of its launcher and source list.
* The isolated ledger replay rejected its sole entry with two LSR0102
  diagnostics, unknown identifiers LC_CAPTURES_SAMPLE and
  LC_CAPTURES_ROTATIONS. No tests executed. I repeated the rejected
  translation unit with captures/paths.lsrk inserted immediately before
  captures/captures.lsrk using the ordinary join function. All 504 tests
  passed on all three K arms. The Wasm replay approved 3,991 of 5,356
  sites and passed all 504 tests. This isolated result does not clear
  the group's other failures.

### Final paired gate on 31a620780c

The next merge brought no new corpus files. At 21:58 Pacific a second
fetch was current. The clean local fast-forward to a2216042d0 completed
the fleet build in 32.40 seconds. Its build manifest, source and Wasm
binary matched the earlier run. The full command finished at 21:59
with status 1. The [aggregate](combined.json) names both failing scripts.
The other 13 scripts passed. The counts from those scripts, frames,
shared and the layout API borrower sum to 9,779 on each K arm and 9,777
on Wasm. This subtotal excludes captures and ledger. The compiler
hash matched the local executable on every included group report.
The full command's joined K and Wasm were byte-identical to the clean
build. The stock and adapter suite failures matched. No group evidence
was overwritten in the checkout.

## First broken integration merge

I replayed `./check.sh build` in first-parent order on compiler 3214567e.
Each revision used its own output directory, corpus tree and base files.
All timings below are wall seconds on December 15. Each row is one run.

| Integration revision | Change | Exit | Seconds | First missing definition |
|---|---|---:|---:|---|
| bc6e6f55e2 | Parent of the captures merge | 0 | 16.77 | None |
| 6b25f51216 | Captures | 1 | 0.54 | lc_capture_relocate |
| 0e20cfb00c | Computed | 1 | 0.66 | lc_capture_relocate |
| 4be39f6400 | Ledger | 1 | 0.94 | LcCounts |
| 8863ac3736 | Previous lead integration | 1 | 0.75 | LcCounts |
| 9103dc16d5 | Reported snapshot | 1 | 1.04 | LcCounts |

Holding bc6e6f55e2 fixed, I replaced only the captures directory in
two disposable copies. The parent 6c81c98e2a built in 23.51 seconds.
Its child 4c2f00fd7a failed in 0.42 seconds. That change dropped the
private session and file modules from captures/join.txt. The new callers
in rows.lsrk and operations.lsrk use lc_capture_relocate and
lc_browser_session from [captures](shared/captures.lsrk) and
[session](shared/session.lsrk). Ledger change 578f103853 then used
`Arena[LcCounts]` in [summary.lsrk](ledger/summary.lsrk). LSR0101 for
the absent record and LSR0102 for its arena appeared before the missing
function errors. The record already existed in [summaries](shared/summaries.lsrk).

The root driver stripped `from` lines after selecting only its adapter
sources and each group's join.txt. Those lists lacked the canonical
publishers. The build now uses [the aggregate collector](oracle/aggregate.py)
for both targets, including inline and every shared module. The adapter
adds the same publishers and keeps its separate inline linkage. In a
copy of 9103dc16d5 I applied only the changes to check.sh and
oracle/aggregate.py from 0376e23f04. All 16 groups, 189 portable files
and 26 shared modules built in 30.51 seconds. Both targets approved
11,110 of 15,136 sites. This control changed no K, group or vendor file.

A fresh integration clone at 31a620780c reproduced the failure in 0.51
seconds. On a second fresh 31a620780c clone the same two-file patch
built in 32.92 seconds. The manifest, joined K and Wasm matched the
patched 9103dc16d5 results byte for byte. I fast-forwarded only the
disposable integration copy to 0376e23f04 and cloned its port/exact3
branch again. With no Rust tree, the build took 28.69 seconds. The
extra source is [pages](shared/pages.lsrk).
The working tree stayed clean. All three fixed builds passed the
[offline build check](oracle/verify_build.py). It rejected nine changes
to copies of the output, covering four missing definitions with a
recomputed source hash, an omitted group, an omitted shared module,
each missing target command and a test command in the build log.

### Checking the contents of every joined source

At 23:25 Pacific on December 15 the integration branch was still at
31a620780c. A fresh clone failed in 0.89 seconds with the same missing
definitions. I fast-forwarded the disposable copy to 0189ea2d7a and
cloned its port/exact3 branch again. With RUST_TREE pointing to an
absent directory, the five Lean builds took 47.67 seconds wall time,
28.65 user and 1.10 system. The checkout remained clean. The manifest,
K and Wasm were byte-identical to the 8089894bc7 results.

In scratch I changed the output of that build and recomputed the source
hash after each change. The original offline check accepted four wrong
units. I changed the selector branch in inline/selector.lsrk, changed
the initial matched count in shared/summaries.lsrk, removed the selector
and duplicated it. Checking declaration names and the recorded hash
left the function bodies unverified.

The [offline verifier](oracle/verify_build.py) now reads each listed
file directly. It accounts for removed imports, internal shared functions
and indentation, then requires each body exactly once in order. It
rejected all four cases, a swap of the last two inline entries and the
nine earlier controls. It accepted the 190-source build and both patched
189-source builds. This extra check runs outside the fleet build.

## Clean integration after aaa6fbe2d5

At 00:39 Pacific on December 16 I fetched and fast-forwarded the lead to
2eb275736a. The coordinator had merged the repair in aaa6fbe2d5.
Three other merges changed captures (bd811c2917), computed (2bd9bff7df)
and ledger (2712efb2ca). The same root command that failed on 9103dc16d5
now exits zero in a fresh local clone of the actual port/exact3 branch.
No patch or additional merge was applied to that clone. I set RUST_TREE
to an absent path and used a new output directory. Git status was
clean before and after the build.

| Command | Wall seconds | User seconds | System seconds | Exit |
|---|---:|---:|---:|---:|
| `./check.sh build` | 38.14 | 34.51 | 1.42 | 0 |
| `./check.sh joined` | 69.09 | 48.92 | 5.38 | 0 |

The [offline verifier](oracle/verify_build.py) found 193 portable
sources including captures/stream.lsrk and computed's two layout/unit
modules. Both targets approved 11,467 of 15,665 sites. The native
owner approved 9 of 21. The build log contains five Lean compiler
commands and no Rust or test command. The [joined result](shared/joined.json)
agrees with build.json on every input, its order and both target
counts. The two joined K files and two Wasm modules matched byte for
byte. The digest of the K source was
`d2ce50efa151438845882161af78ee8bb4d003f75eeb2a0f1b276b5ed1bdd584`.

The 01:07 Pacific fetch advanced integration to 6af607bf61. No corpus,
layout/unit or base snapshot input changed. I repeated the clean clone
procedure. The five Lean builds took 38.93 seconds wall time, 30.52
user and 1.13 system. The verifier passed. Both the output manifest
and the joined K and Wasm matched the 2eb275736a build byte for byte.

The layout/unit files match their publishers. The four layout/api
modules in the provider probe also match byte for byte. The new
node journal and calculation pages store and restore tree state.
The [style row](../api/tree/coverage.csv) still borrows nested views.
The [job rows](../api/jobs/coverage.csv) and [provider list](../api/NEEDS.md)
still require the concrete solver callbacks. The mapped text columns
do not supply a shaped line. See [NEEDS.md](NEEDS.md) for the
parent-aware style, raw fragment, solver and host calls that remain.

### Separating replay from stale mutation inputs

The fixed captures replay passed 526 cases and ledger passed 538 on
optimized native, sanitizer and Pilot. I used each group's unchanged
`./check.sh replay` and compiled the same replay unit for Wasm with
the group's normal exported test entries and stack setting. Node
passed 526 and 538 respectively. Ledger's connected build approved
5,694 of 8,342 sites on each target. The path constants and message
owner now resolve without adding any files to either group.

I compared the four possible joins using the current and previous
digest guard and the two revisions of ledger/shape.lsrk. I changed
only the strings passed to captures/oracle/pins.py in memory. Each
comparison used the current scripts, tests, vectors and sample table.

| Digest length | Label width | Changed pruned units | Joined hash matches publication |
|---|---|---:|---|
| 32 | u64 | 4 | no |
| 32 | u32 | 4 | no |
| 64 | u64 | 0 | no |
| 64 | u32 | 0 | yes |

The four affected units are documents, flow, rows and transfer.
The old guard rejects the pin's 32-byte lowercase digest. A u32 label
would truncate a legitimate difference label. Preserve the new behavior.
No stored hashes were changed by this comparison.

For ledger all four sweep manifests add the same two inputs when
recomputed. The scan collects computed/vendor/layout/unit/lib.lsrk
and types.lsrk even though ledger imports neither. Every file common
to the saved and observed lists has the same digest. Replacing only
the 32-byte guard with the former guard in memory reproduces all four
old shared hashes. A different host binary is expected on this Mac.
The owner now checks native binary identity only on the recording
platform. The two group requests are in [LEAD-NOTES.md](LEAD-NOTES.md).

### Historical sample inventory

Ledger's original sample includes two shape edits at lines 79 and
84 of the old implementation. The later 40-fault shape sweep replaces
them. The aggregate had combined the tables, so it would have checked
old line numbers against a different implementation. It now validates
the original table, checks each replacement's table, K source and
counts against its manifest, and indexes only one sample per file.
The remaining 40 older ledger trials and the new 160 total 200
historical trials with 195 refusals. The group checks remain responsible
for validating all dependencies before any current claim.

In a private copy I changed the original table, the old floor source,
the new shape source, the shape sample table, the shape trial count
and the witness_context refusal count one at a time. All six changes
failed validation. The intact copy passed before and after. Across
the 180 indexed files, 1,017 of 1,031 historical trials have recorded
refusals. The other 14 have [domain arguments](mutation-survivors.tsv).
The lead changed no K or vectors and ran no new mutation sweep.

### Combined check on December 16

My first disposable archive contained the corpus and the base snapshots.
That omitted layout/unit. Computed correctly stopped at
`FileNotFoundError: [Errno 2] No such file or directory: '../unit/types.lsrk'`
when comparing its vendor with the publisher. That run took 1,107.23
seconds and exited 1. Captures and ledger also reported the stale
inputs described above. I discarded that aggregate result.

I cloned the whole lead checkout at de82332c22, checked its clean
status and compared both layout/unit files before running `./check.sh`
in a separate output directory. Computed passed 1,104 tests per target,
caught 38 targeted faults and verified all 12 samples. Its 47 refusals
and one equivalent change accounted for all 48 samples. Ledger
caught all 67 targeted changes before its sample check. Captures and
ledger both exited 1. All 13 other group scripts exited zero. The
[full command](combined.json) exited 1 after 1,610.30 seconds wall
time, 1,578.45 user and 87.19 system.

The two adapter reports agreed outside the Cargo binary identifiers
in the 38 inline substitution commands. I retained the second run's
[exact transcript](evidence.json). Stock and K tests matched on the
same failing paragraph cases. The [joined result](shared/joined.json)
and full result agree on every field other than mode, group statuses,
failure list and paired suite exit. The output K and Wasm matched both
clean integration builds byte for byte. I checked the compiler binary,
pins, three test arms, zero failures and Wasm counts for each passing
group before summing the 9,812 cases per K arm and 9,810 on Wasm.
The two failed group scripts contribute no tests to those totals.
