# Contract lowering, design

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-16

Group supplement to LLP 0042#how-the-work-is-organized. Scope and
constraints follow the lead PLAN and the working-set studies
LLP 0041#decision and LLP 0041.004#one-decision-before-verification.
The assignment excludes independent reviewers. Astra, Fable and Neon
seats are open.

## Package diagnostics

The named workload is 10,000 repetitions of five unband inputs. Compare
the median of 13 alternating paired elapsed-time ratios, report range
and a second Rust sample as a noise control. Each arm returns a fresh
String and checks outputs before timing. K uses the generated ABI with
UTF-8 validation, a zeroed destination and a checked String conversion.
Rust takes a validated str. Measure peak process RSS separately. A noisy
tie gives no evidence of parity. Keep shipping Rust.

[observed] The scalar inverse packs source index and line in a u64.
UTF-8 text is validated by shared base 006. A digit run can exceed u32
even though each in-band line fits. Saturating at the exclusive bound
preserves those bytes and still consumes all digits. The caller supplies
the maximum length, and K never needs a second allocation. Explicit
edit arguments and a checked output prefix fit this API. No language
change proposed.

[observed] On arm64 the first 13 [pairs](oracle/bench.csv) gave a median
K/Rust ratio of 1.162 (range 0.861–1.356). Peak RSS was 2,621,440 bytes
for K and 2,637,824 for Rust, measured by time -l on the same executable.
The control varies substantially. No speed or memory win is established.
The original 99-vector set missed the removal of decimal saturation.
Input 4563402752 closes that hole. The enlarged 100-vector check rejects
all four sampled faults.

[observed] Repeating the same command after widening the library gave
[another thirteen pairs](oracle/bench-second.csv). The environment
selected rustc 1.100.1 and Laser 335a4d45. Cargo used release with LTO
disabled. The Rust body is the shipping package_unband. No faster
separate Rust baseline was substituted. Across a batch of 50,000 inputs
the second medians were 3,883,333 ns for Rust, 4,695,500 ns for K and
3,629,125 ns for the second Rust run. The median paired ratio was
1.215, with quartiles 1.127 and 1.482 and range 0.874 to 4.787. The
control ratio ranged from 0.441 to 1.984. The same RSS figures recurred.
The two runs include concurrent work on the shared machine. The raw
order and tails matter. These observations do not identify a stable
estimate of the size of a regression. They fail the parity requirement.

[interpretation] Fresh output is part of the contract. K's caller
touches the whole output before writing it, rechecks UTF-8 on return,
and crosses a binding for each short string. The input was already a
valid Rust string. A grouped pass that lends many validated ranges over
one buffer and publishes a set of lengths is worth measuring in the
integrated job. It must preserve failure, allow a refused prefix to be
discarded, and include any copying required to return owned strings.
Measure the same batching on Rust. RSS is for the entire process and
includes the shared benchmark image. The difference is one 16 KiB page.

## Implementation and ownership

[observed] The standalone join uses the lower lead's vendor snapshot
of base 006, the kernel schema image with its original row helpers,
Forma name grammar, the assets copy of kernel style words and the
params word classifier. The full assembly supplies these once. The
local helpers are the capped decimal scanner, packed axis and string
readers, schema resolver with a bare-name fallback, reverse alias lists,
ordinal heap and lexical work stack. The resolver searches alias and
bare spellings together. A direct system name or alias wins. The role
constants and fallback names stay in the shared schema. No external
Rust library is linked to produce the K library.

[observed] The ordinary profile pass seeds a ready set and can discover
an earlier definition after a later one. Replacing the set with a FIFO
changes the order of refusals. A binary min-heap of ordinals and a
reverse list per value let K keep the reference order. Deduplication
must use role identity. The second definition of one role can be ready
under another spelling. The profile pass needs two words per key and two
per token plus two result words per token. The scheme pass can consume
a stack in any order because it publishes only after closure, in token
order. Its temporary storage is two words per key and three per token,
with another three per token for the answer. CSS equality is tested on
interned IDs in one invocation. The K index interns the packed
strings. Rust still supplies the CSS and checked Forma values.

[observed] A measure expression follows a lexical binding in its
definition environment, including outer shadowed names. A literal scan
visits only the body of that same let. A postorder tree permits both
walks without a recursive K call. The former uses two words per pending
visit and three per retained binding. It can revisit the same definition.
The latter takes at most one stack word and one result word per node.
K checks capacity, backward edges and the relevant text and range
bounds. On refusal the caller discards all unpublished storage. The
adapter keeps original typed nodes for the ordinals it receives. An
expensive shared expression can still need a larger retry buffer.

[observed] Keeping offer, current generation and newly created read
separate is necessary. The lite path must avoid both typing and
snapshot construction. A full visit types even on reuse. A stale offer
is consumed and publication is suppressed in stop mode, but the scan
is still retained and rebound. The K decision uses ClDesignScan.
Equality over opaque font, default and attribute payloads, grouped
reads, actual reference counts
and transfer of the capture are outside that decision. No retention
performance claim follows.

## Syntax and verification

[observed] The explicit edit loans fit caller-sized output well. A
sliced byte view cannot be rebound and a returned view needs a project
root. Using offsets and a fresh immutable view at the point of use kept
the lifetime obvious. Import the frozen records before joined source.
Packed u64 counts make a convenient ABI but a caller must distinguish
an absent result, fatal diagnostic, short buffer and empty success.
The checked helper approach suffices here. No change to K's borrowing
rules or syntax is proposed. A new RFC would require a language change
to test.

[observed] The fixture harness reruns the original bodies in a private
copy and compares public and private streams separately. It then runs
the original lower and dependent suites before attaching any private
tests to the adapter tree. Each native wrapper records only its first
hit per process. Cross-check the names in evidence.json, not the suite
size alone. The cases include copied regression inputs, table entries,
seeded lines, malformed byte ranges, exact capacity, duplicate normalized
roles and synthetic retry order. They cover projections of the supplied
tests. They are not a complete extraction of every AST and job.

[observed] The Rust scanner can panic on a non-ASCII separator before
a nested color expression. The helper catches and checks that panic.
K uses a dedicated refusal and the adapter reproduces the failure.
There is no change to the pinned source. Earlier mutations exposed
missing bounds, empty storage, saturation and duplicate aliases.
The return checks copy one function at a time under a new name and
invert its final return bit. At least one unchanged caller assertion
must reject each copy on all three arms. A separate kmutate sample
changes the actual source in a scratch tree. Neither sample proves
exhaustive coverage of all error branches.

## Earlier decision

This is a partial design-group experiment under the lower plan.
At that checkpoint entry and design_rows were absent. The current
snapshot includes design_rows. Forma has implementations of parsing and checking. Its public
pipeline drives separate stages, and the lower job still lacks a shared
owner for their full typed input and output across mutation and retry.
The same gap affects profile and measure scope, font and view snapshots,
and the Plan writer. See NOTES.md for the requested interfaces and
README.md for the remaining Rust bodies. The scalar timings do not
measure a retained scan, a complete declaration or a build. Integrated
timings, allocation and lifetime checks and any adoption decision need
those owners. No independent review took place in this lane.

## Checkpoint before the ownership changes

Lean certified 643 of 1,027 sites in the standalone join. The other
384 retain runtime checks. The combined lower library built with
16,047 of 25,747 sites certified across 296 sources. Both counts include
dependencies. The replay suite has 755 oracle inputs, 17 private K checks
and two shared schema checks. All 774 passed on three arms and Wasm.
The separate return-corruption suite passed 32 rejection checks plus
the same two schema checks.

In that adapter run, contract-lower passed 205 tests and kept its
three ignored tests. It called 22 design exports. exact-core-eval passed
25 and called cl_theme_design and cl_declare_theme. The adapted vector
run called 30. Together these runs reached all 32 exports. Only the
two dispatch operations have a direct trace in both ordinary suites.
No result here establishes independence from the typed providers.

That seed 1121 sweep refused all four sampled mutations in each
of the eight production files, 32 of 32 with no timeout. The empty
accent wrapper case is checked on the wrapper predicate itself.
It distinguishes a recognized wrapper with no payload from a lookup
of an ordinary variable named accent, even when neither identifies
a schema role.

## Ownership pass on Laser 335a4d45

[observed] The unchanged baseline on this compiler passed 774 replays
per target before the first implementation edit. The expanded join now
borrows five frozen records from types.lsrk. Its 1,261 production lines
include a four-word open-addressed bucket, a heap sort of distinct byte
ranges, a named comparator, synthetic origin slots and profile condition
matching. The table probes linearly with a wrap at capacity. Spelling
keys compare input bytes on a hash hit. Normalized roles instead compare
schema IDs. A collision between two different spellings cannot make them
equal. The ordered output of the read is ready before copying into the
Rust consumer's BTreeSet. Its insertion and allocation cost remains in
the adapter. Replacing the consumer is part of measuring the joined job.

[observed] A scheme value formerly used all ones to mark a tuple other
than One. That bit pattern is also a NaN. Conflating the cases changed
the every-tuple flag when another tuple was opaque. A separate u64 tag
costs eight additional bytes per value. It preserves every alpha payload
including both zeros, infinities, subnormals and NaNs. The generated
test supplies raw bits to K and compares the ordinal and flag against
the Rust threshold, including a neighbor on each side. The result is
an integer selection. No float value is returned by this operation.
The full scheme comparison additionally uses checked Rust designs.

[observed] Seed 1121 produced one million iterations. Each runs the
original Rust word scan, dotted-name, role, Read::bind, package inverse,
namespace and pin checks in a private build with no replaced body.
The generator also checks the alpha predicate and invalid UTF-8.
There are 256 distinct two-byte malformed strings cycled over the
million trials. The other inputs include nested parentheses, repeated
literals, role spellings and ASCII separators. Rust answered 998,216
reads. All matched. The other 1,784 hit the reference UTF-8 slicing
panic at scan.rs line 1240. K returned its designated value on each.
These checks do not establish general equivalence of the six files.
The typed jobs and error branches outside the projections remain open.

[observed] The production join certified 793 of 1,312 sites. The
519 residual checks stay live. The lower assembly with 302 sources
certified 16,293 of 26,032. The live corpus has 100 public and 732
private answers. Those plus 24 K tests and two schema tests gave
858 passing native three-arm and 858 passing Node Wasm tests.
A descending-ends control found by mutation was added to an existing
test and the two replays and return checks were repeated. All 38
return corruptions were caught. Across 14 files there are 56 sampled
refusals, four per file. oracle/mutations.json preserves the pin,
command and input digests for each receipt. The sweep samples only
a subset of possible faults.

[interpretation] The scalar operations fit the current named-function
subset. A row callback over ClRead and a locally allocated array of
imported ClThemeEntry are still rejected. The examples in repro/ show
the limits independently of the missing owner APIs. Flat scalar storage
works here. There is no measured reason to change the language or
relax borrowing guarantees. A profile of the integrated job should
separate the cost of packing and materializing the Rust consumer,
table probing, comparison, generation retention and actual Forma
execution. The zeroed read table alone uses 32 bytes per declaration
and per literal byte under this conservative adapter sizing. That
upper bound warrants a tighter allocation study before adoption.

[observed] The unmodified contract-lower suites passed 205 with three
ignored. exact-core-eval passed 25 with none ignored. The lower crate
reached 23 exports. Its dependent reached only cl_declare_theme and
cl_theme_design. Adapted inputs matched all 832 answers and reached
36 exports. The combined set has 38. For each one the driver replays
a real caller with a substitute answer before the ABI call. It checks
that the substitute ran and that the missing trace fails the same gate
used for normal coverage. All 38 skips were rejected. This detects
a removed call even if the substitute happens to agree on the example.
It does not prove that every consumer uses every field of the answer.
Only theme.rs gets partial rung 3 credit for its two dispatches.
The other five files have partial rung 2 credit.

[observed] With the revised library the same package message workload
gave [13 more pairs](oracle/bench-update6.csv). The median elapsed
times per 50,000 rewrites were 4,686,750 ns for optimized shipping
Rust, 5,395,166 ns for K and 4,596,833 ns for the Rust repeat. The
median of the individual K/Rust ratios was 1.222. The middle half
spanned 1.111 to 1.301 and the range was 0.905 to 1.605. The control
ratios ranged from 0.602 to 1.683 with a median of 0.998. Peak process
RSS was 2,654,208 bytes for K and 2,621,440 bytes for Rust. The shared
host and interleaving leave substantial uncertainty. There is no
evidence of parity or a memory advantage. Keep Rust. No integrated
performance comparison was attempted while the shared owners are open.

## Earlier shared design records at e8e8008207

[observed] At e8e8008207 the four published modules can be imported
together. The standalone driver stages the lead's files unchanged.
The root and the shared design module need different sibling names.
Importing base functions from the existing params module removed a
second definition of base_Decimal. The inventory in evidence.json
fingerprints all eight imports as well as the design source. The
lead's aggregate stops before compilation on an unreviewed difference
between controls/vendor/color/common.lsrk and vendor/color/common.lsrk.
No aggregate result carries forward.

[observed] The changes follow the Rust files in descending size.

* Scan records a fresh ClOccurrence at each visit. At the two literal
  collection boundaries the first ClExpansionOwner for a spelling
  and strictness keeps its original position. A loose literal and a
  strict one can share bytes. Keeping both until binding preserves
  the span selected by promotion. The name index uses a merged prefix
  in one ClDesignState. The standalone scan has no motion reply.
  It supplies CL_NONE and uses the declarations. Successful fold reuse,
  generation mismatch and expired backing are exercised separately.
* Theme keeps lexical visits separate and selects file and inline
  sources from ClNoted. A lint projection builds the tuple store and
  derives the eligible measures and their first distinct values.
* Packages retains the initial app names across package additions.
  K decides which rows survive and maps each selected name, value
  and conditional line to its source band. The adapter still creates
  the typed token or icon and reports the selected diagnostic.
* Bind builds a ClThemeStore from admitted entries. Names, roles,
  defaults and tuples share a text namespace. K reads defaults and
  ordered modes and routes measure and motion outputs. Rust still
  runs checked Forma attempts and owns the destination.
* Scheme uses the first package position to delimit the app. The
  public operation resolves the selected tuple to the declared name
  and rendered CSS IDs. Rust renders the text for the input table.
* Retention indexes old attributes by position and compares name,
  span equality, written bit and expression equality. The syntax
  provider still decides the two structural equalities. The current
  design source distinguishes jobs. Reusing a read also requires
  the independent typed snapshot and a bind against the current design.

[interpretation] One arena generation per projection bounds the
borrow. It also duplicates work. The literal owner adapter lends
eight u32 table words and four u64 slots per candidate, 64 bytes
before visits, owners, spelling bytes and output. Bind packs six u32
fields per entry and one u32 per tuple before the shared store makes
its own rows. Scheme currently renders unselected values as well.
Measure these allocations and rendering separately when entry can
lend one checked generation across consumers. The standalone calls
do not yet measure that lifetime. The imported row array in repro/
now builds. Input-dependent arena lengths still preclude a fixed
scratch size here. An operation taking ClRead by value still fails.
The ordinal interface suffices. No new language change is proposed.

[observed] The root certified 756 of 1,304 sites with 548 residual
checks. The nine-module library certified 2,159 of 3,679 with 1,520
residual. The changed root no longer contains the same base code.
Comparing the old root count alone cannot establish a prover change.
The additional four lint and six carried-row fixtures bring the
corpus to 100 public and 742 private answers. Native release,
ASan/UBSan, Pilot and Node Wasm passed 878 tests each, including
34 local checks and two shared schema checks. The full run used
the single-file text report. A separate replay and return-fault
run on the same source required version 2 JSON, an exact entry and
test name set, all three arms and complete status. Neither invocation
has a second implicit test file.

[observed] The generated comparison repeats the seed 1121 workload
with the first-owner mask and selected CSS identity. The million
iterations included 998,216 matching reads and 1,784 Rust Unicode
boundary panics at scan.rs line 1240. K returned the designated
refusal on all 1,784. The million malformed inputs cycle through
256 strings. The run is a sample of the scalar operations. It does
not establish equivalence for the missing traversal or other typed
jobs. The eight changed implementation files each refused four
seeded changes on 3214567e. Seven unchanged receipts at 335a4d45
matched their source, selected vectors and generated tests.
The 60 samples leave unsampled branches open.

[observed] The ordinary lower tests passed 205, ignored three and
reached 25 exports. The 25 dependent tests reached two. The adapted
harvest matched all 842 answers and reached 39. The union contains
41 exports. Each forced bypass failed the required trace check.
Separately, a private copy of each K function had its final return
bit inverted. Some witness rejected each corruption. The return
suite passed 41 checks plus two schema tests. Neither control proves
that every field of every output is consumed by every caller.
Only theme.rs retains partial rung 3 credit. All other rows remain
at partial rung 2. The exact missing loans are in NOTES.md.

[observed] The optimized package message workload produced
[13 pairs](oracle/bench-shared.csv) of 50,000 rewrites each. Batch
medians in ns were 3,628,667 for shipping Rust, 3,889,583 for K
and 3,632,750 for the Rust repeat. The median paired K/Rust ratio
was 1.144 with inclusive quartiles 1.069 and 1.236 and range
1.040 to 1.675. The repeat ratio had median 0.997 and range
0.750 to 1.539. Peak process RSS was 2,637,824 bytes for K and
2,654,208 for Rust. Both processes check both implementations
before timing. One RSS reading each gives little evidence about
per-operation allocation. All 13 pairs favored Rust. These results
measure package diagnostics alone. The integrated comparison awaits
the shared owners and a separate profiling pass. Keep Rust in place.

## Syntax and scan services at 03cc742837

[observed] The standalone graph now has 17 sibling modules. The
published classes, views, filters, syntax document, syntax index,
measures and scan services work together with the earlier stores.
The lead's selector keeps only the motion policy and reachable base
helpers from params. In scratch the scan sibling imports our policy
as cl_design_scan_policy to avoid exporting cl_theme_retained_scan
twice. The aggregate build uses the original name. No shared record
has a second declaration in design. Verify certified 799/1,432 root
sites. The release library certified 1,146/2,107 across 18 modules.
The respective residual counts are 633 and 961. This change in the
graph also changes which sites get counted. The parent join built
555 sources with 31,826/50,144 sites certified. That checks linkage
and verification. It does not run the aggregate pipeline.

[observed] The provider encodes node kinds and child widths in a
queue. Rust's child_lists pads fixed variants with empty lists.
The conversion drops padding while preserving every real empty arm.
K computes the parentage, subtree limits, visit order and element
subset. All three unscoped walk sites consume the resulting ordinals.
A declaration matched by a class name uses the pre-bind filter.
Two explicit copies of a name still suppress every matching row.
Repeated survivors stay in order. The filter returns original indices,
so no value or source span has to be rebuilt from the name. A class
choice, a missing class and a scoped expansion still use Rust.

[observed] The File projection passes the four relevant fields
through cs_ast_open and the published syntax index. The inline
theme consumes Attr and Expr views. The shadow set includes all
names, including later names and skipped nonstrings. Output lines
count skipped entries. K selects package source IDs and library
membership and supplies the same source view to scheme and retention.
The adapter still copies source text and constructs a short-lived
document on each call. Its expression handles are local. The span
projection lacks the original expression identity. Unsupported
expressions become opaque nonstrings. Applying these handles to
a checked expansion would produce a spurious match.

[observed] The bind step stores CSS IDs in declaration order through
cl_measures_add. The source pool must survive through Plan emission.
For a full retained visit the host lends an old read or groups a new
one. K checks the requested action against the three comparisons,
requires a new binding and validates the publication slots through
cl_scan_bind. A stopped visit publishes neither rows nor leftovers.
The temporary owner is then released. In the pinned Rust scan the
rows are copied before the infallible read binding. Here the adapter
copies them after binding. Binding borrows only the read and design.
The owner of live Rust payloads still controls their lifetime.

[observed] Two isolated tests use K storage for a checked generation
and declared font stack. Repeated visits to one node resolve through
the local and lexical directories to the same inferred type. The
checked region returns the actual scope for the capture. A stale
generation cannot read that capture or the font pair. A released
checked file fails the subsequent identity test. Both cases passed
the three native arms and Node Wasm. The live caller cannot obtain
the private file, scope and shape tables from rows::Typing and
rows::Declared. These cases provide no integrated coverage.

[observed] Four walks, four class inputs and five document cases
raise the corpus to 100 public and 755 private answers. The first
integrated trace check rejected a missing cl_theme_class_rows
call even though the values matched. The harness had searched for
a Rust signature without its lifetime. Selecting the adapted
fixture explicitly fixes that error. Only the reference fixture
retains the direct class::rows call.

[observed] The four changed production files each refused four
samples after adding checks for a short expansion index, malformed
projection lengths, IDs equal to capacity, a stale syntax revision
and a malformed library list. An extra list guard duplicated
cs_ast_open's required field check and was removed. The other
13 receipts match their implementation, vectors and selected test
source. Seven date to 335a4d45 and six to 3214567e. The 68 samples
leave the remaining candidate mutations untested.

[observed] The complete run passed 896 native release, sanitizer,
Pilot and Node Wasm tests per arm. The comparison with either live
harvest matched 855 answers. Seed 1121 repeated one million generated
cases and one million invalid byte trials over 256 distinct strings.
The read results split into 998,216 ordinary matches and 1,784 Rust
UTF-8 slicing panics at scan.rs line 1240. K returned the designated
refusal in those cases. The generated sample covers scalar paths.
The new document and traversal paths use the smaller fixtures above.

[observed] The lower tests passed 205, ignored three and reached
27 exports. The 25 passing exact-core-eval tests reached three,
cl_declare_theme, cl_theme_design and cl_theme_document. The adapted
harvest reached 43 including the class fixture. All 45 distinct
exports were observed. A forced skip of each one failed the trace
gate. In a separate suite all 45 inverted return bits were detected
alongside two passing shared schema cases. Neither control proves
consumption of every field. Only theme.rs keeps partial rung 3.
The other five rows keep partial rung 2. The checked job and before
generation remain the next integration step. See NOTES.md for each
owner's required inputs.

[proposal] The native linker rejected a public policy present in
both a root and a sibling selected from the same group. A named
module interface that distinguishes K visibility from native ABI
visibility would avoid staging a qualified name. A test for such
a change should link two importing siblings, require one exported
ABI name and still reject a conflicting body. The existing imports
and arenas suffice for the measured paths. No compiler change was
made.

[observed] The [paired package timings](oracle/bench-inputs.csv)
cover 50,000 message rewrites per batch, including K's ABI call,
destination allocation and String conversion. The same optimized
shipping Rust function serves as the equivalent implementation and
the repeat control. In 13 alternating pairs the median times were
2,551,291 ns for Rust, 2,940,625 ns for K and 2,563,042 ns for the
repeat. The paired K/Rust median was 1.152 with inclusive quartiles
1.141 and 1.157 and range 1.115 to 1.400. Rust won every pair. The
repeat ratio had median 1.003 and range 0.790 to 1.045. The first
four batches were slower for both arms and were kept. Process peak
RSS was 2,588,672 bytes for K and 2,637,824 for Rust. Each process
checked both answers before timing. One observation per arm gives
no reliable allocation comparison. This narrow baseline provides
no integrated timing or evidence of parity. Keep shipping Rust.
Profile the integrated job once the owners can provide the same
generation throughout. Measure text copying and repeated document
indexing separately before considering a cross-call index.

## Independent audit follow-up on Laser 3214567e

[observed] The audit tested design at 20a8bbf59e and the integration
tree at 03cc742837. It found no wrong answers on its generated sample.
It identified an integration failure, untested limits and control
runs that proved less than the previous summary claimed. The
[audit response](AUDIT-RESPONSE.md) and current evidence supersede
the older mutation and bypass counts above.

[observed] A compiler error is distinguishable from a failing K
test in the version 2 report, even when the two processes both
return 1. The mutation tool writes results in source order. Its
child processes can run in another order. Matching them by position
assigned a range syntax error to the wrong expression during driver
development. Matching the hash of the actual modified input fixes
this, including multiple occurrences of an operator on one line.
The revised driver separates compiler rejections, complete failing
tests and infrastructure errors. It also recompiles the mutated
function, its callers and a failed witness for every compiled
sample on every full check. Replay of a witness avoids resampling
identical inputs. It cannot establish that an unsampled branch is
covered.

[observed] The common boundary suite changed for all 17 files.
New sweeps produced 66 test refusals and two invalid range edits
among 68 mutations. The new scheme sample was also forced in a
separate checkout without the lane variables. It produced three
test refusals and one compiler rejection. The independent audit's
opacity threshold, omitted folded role and changed integer operators
all survived the previous parity suite. With the new cases the
three edits failed the initial run, including an overflow trap.
The additional saturation edit has the same observable output
for all decimal runs, as explained in mutation-survivors.tsv.

[observed] The Rust package helper can panic while multiplying or
adding. Results 2^32 and 2^32 + 1 distinguish those errors from
every legitimate u32 value, including all ones. The K function
checks the two operations in order when checks are enabled.
Otherwise it uses wrapping arithmetic. The Rust adapter translates
the two statuses to the original panic messages. A comparison with
the original Rust body under all four combinations of overflow
checks and debug assertions matched 224 outcomes. Each checked
configuration panicked on 40 of the 56 inputs. Changing debug
assertions alone did not alter a single result. No state survives
a call to this pure function. The three new verification sites
keep runtime checks. No earlier Lean approval was lost.

[observed] During a negative control an empty selection produced
the expected empty output even though the literal owner function
was skipped. A new view fixture uses the same ink twice and expects
the first span in both strict and loose collections. The Plan
fixture compares the emitted length kind. A replacement of zero
for a successful scan binding also preserved the real answer
because the adapter uses slot zero. The live control now replaces
it with slot one. This is why execution markers alone were weak
evidence. The Rust suite and private fixtures cover different
answers.

[observed] No serializer, network operation or thread in the adapter
implements a claimed operation. Trace files record the executable
and the fault site. The Rust projection still owns JSON default
comparisons and packs borrowed names, expressions, axes and rows.
The generator tests the text paths listed in oracle/generated.rs,
including order, full public refusal messages and a designated
sentinel for the Rust string slicing panic. The one-axis pin grammar
and 256 distinct malformed inputs leave broader grammars open.
The four File fields and checked jobs are not complete parsers.
This evidence says nothing about a logical field exceeding the
u32 ABI. The adapter uses exact or conservative buffer sizes. It
does not implement chunked multi-gigabyte documents.

[observed] The first integrated run exposed one more ineffective
control. Replacing the inline count with zero preserved the correct
answer for external design files. The stock document skip remains.
The private inline fixture rejects the replacement at answer 133.
In the final run the 205 passing lower tests reached 27 calls and
ignored three tests. The 25 dependent tests reached three exports.
The live harvest reached all 45 exports. Both the early return and
the post-call replacement changed 23 answers and failed 22 Rust
tests. In each variant number_tokens changed answer 182. None of
these observations gives the other five files integrated coverage.

[observed] Both harvests matched the 855 answers. All 899 native
release, sanitizer, Pilot and Node Wasm tests passed. The two
isolated loan tests also passed on each target. The first-order
return suite passed 45 checks plus two schema tests. The distinct
live mutation run observed exactly 69 failed witnesses and two
passing schema tests. The million generated comparisons repeated
the 1,784 reference panics and corresponding K refusals. The
malformed byte trial count was one million. Lean certified 799
of 1,435 root sites and 1,146 of 2,110 linked sites, leaving 636
and 964 runtime checks. The 555-source assembly built with 31,826
of 50,147 certified. The aggregate result covers compilation only.

[observed] The [audit baseline](oracle/bench-audit.csv) repeats
the package diagnostics workload with 13 alternating pairs of
50,000 rewrites. Median elapsed times were 3,387,375 ns for the
optimized shipping Rust body, 4,040,167 ns for K and 2,971,125 ns
for the Rust control. Median paired K/Rust was 1.129, with inclusive
quartiles 0.963 and 1.349 and a range of 0.640 to 1.426. Nine pairs
favored Rust. The control ratio had median 0.996 and ranged from
0.599 to 1.135. Process peak RSS was 2,637,824 bytes for K and
2,654,208 for Rust. Both arms check both implementations before
measuring. Noise and one memory sample per arm preclude a parity
or memory advantage claim. Retain Rust and profile the integrated
job once the remaining generations and sinks can be lent together.

## Shared source maps, roles and Forma inputs at aa4e82d684

[observed] Laser 3214567e and Exact3 fa6a2bcc. The integration fetch
at 02:55 UTC on December 16 was already current. Six separate commits
cover the rows in descending Rust size. The group still covers 3,639
source lines in six partial files. No complete row or higher rung
follows from exercising an isolated service.

[observed] The scan now asks K for the original spellings that read an
alias and the canonical names used by Left. Registration occurs only
for admitted entries. K opens a fresh role store for that batch,
preserves duplicates and returns unprefixed rows with span ordinals.
The adapter retains the mapped spans and publishes the list to the
Rust context. No Rust strip_prefix or alias selection remains there.
The name index trims whole values before exact and role lookups. That
distinction matters for non-role names surrounded by Unicode space.
The retained view packet includes recursively typed defaults. JSON
objects use sorted keys, arrays preserve order and signed floating zero
compares equal. Integers and floats have separate tags.

[observed] The checked ABI reports multiplication and addition overflow
separately. The shared two-argument helper retains wrapping arithmetic.
cl_source_map_line checks the inverse before accepting a location for
a kept declaration. For parameter and inline locations the return
handle selects the whole original span. Rebuilding the visible fields
would lose the parser occurrence. The binding currently projects both
span arrays for each call. Keeping them once per declaration should
remove repeated copying when a checked owner is available.

[observed] The standalone service test merges an app and a package in
one FormaDesign arena. It keeps the source book for alias resolution,
materializes the override selection, verifies rollback on short output,
seals a refusal and maps it back to package source 27, line 4. A second
case passes two explicit CSS replies through a sealed FormaFolding,
then writes a Plan axis and token. It checks both deferred slices and
the default in order. The checked caller still needs to produce those
answers. These tests do not feed an empty Plan into a live Lowerer.

[observed] The release root certified 812 of 1,467 sites with 655
residuals. The 22-module link certified 1,354 of 2,452 with 1,098
residuals. The 590-source parent library compiled with 32,899 of
52,262 certified. Duplicate private cursor names required local
qualification in the sibling harness. A long Plan test exhausted
the Lean tracker's 32-container limit. Moving Plan installation to
a function of the folded slice and PlanText arena restored the
Wasm build without changing the assertions.

[observed] Three first samples survived. The tests now supply a
decreasing and an oversized role end, a short package span and two
keys sharing a bucket and spelling across different namespaces.
All 16 fresh samples in role_rows, origins, packages and index then
failed in tests. The other 14 files keep their original draws. Each
original suite digest was checked against the earlier joined source
and tests before recording the current graph and witness digests in
oracle/replays.json. The shared overflow test now spells the checked
helper cl_theme_banded. Its inputs and expected results are unchanged.

[observed] The full run matched 858 Rust vectors on both harvests.
All 903 parity cases and four service tests passed on all three
native arms and Node Wasm. The 48 inverted-return checks and two
schema tests passed. The live witness run rejected 70 compiled
samples and the three audit faults. Two compiler rejections are
excluded. One million generated comparisons included 1,784 expected
Rust slice panics, each with its corresponding K refusal. One
million invalid byte trials ran. All 224 overflow results agreed,
including 80 panics.

[observed] The first integration attempt reached neither raw helper
through Rust after moving both calls behind their K services. Tests
now check the raw ABI against all 42 location cases and 30 band cases.
Both the skipped call and replaced answer controls detected all 48
public bindings, with 25 failed tests and 23 changed answers in each
sweep. The unmodified lower suite reached 28 bindings with 205 tests
passing and three ignored. The dependent reached three with 25 passing.
The adapted harvest reached all 48. These controls establish the
executed subset only. See NOTES.md for the missing owners by file.

[observed] The [paired baseline](oracle/bench-services.csv) uses 13
alternating batches of 50,000 package message rewrites. Median times
were 3,658,750 ns for optimized shipping Rust, 3,860,875 ns for K
and 3,663,542 ns for the Rust repeat. The median paired K/Rust ratio
was 1.071, with inclusive quartiles 1.045 and 1.108 and range 1.014
to 1.226. Rust won all 13 pairs. The repeat ratio ranged from 0.855
to 1.195 with median 0.999. Peak process RSS was 2,605,056 bytes for
K and 2,654,208 for Rust. Both processes check both implementations.
These single RSS samples cannot establish a memory advantage.

[decision] Keep shipping Rust. This experiment measures diagnostic
rewriting only. It does not measure the cost of lending spans and
names per call or the complete binding. Profile the whole job once
the source book, checker and builder share one lifetime. Measure
the effect of retaining a source map and reusing byte buffers there
before making a performance or adoption decision.

## Scan and declaration ownership at 9103dc16d5

[observed] The Rust scan records prospective rows before grouping or
checking a design. The row service owns the later preview request order.
Giving that service an empty checked context during scan would change
the point at which a row is deferred. Instead the scan consumes the
design_rows font predicates. It lends class attributes followed by the
node's written ones and retains their original positions. A missing
class leaves the enclosing chain intact. An available family extends
it. Both loops ask K whether a row receives a snapshot, gets no font
context or must be left to the build.

[observed] The row_preview test consumes two K scan results and stages
ClRowCheck using the parent helper. It defers unreadable enclosing and
own fonts independently. A successful lookup must keep the element's
use list, then ask for the numeric leaves and publish the original
failed span and error. The replies are explicit fixtures. Only the
live design_rows caller can supply a checked design and observed files.

[observed] Declared equality includes more than the spelling lookup.
The adapter lends sorted family entries, stack ordinals, all face
weights and italic bits in order, both path component sequences, u64
lengths and optional modification times with nanoseconds. A path
spelled with repeated separators or a redundant interior dot should
retain the same scan. A symlink destination change should invalidate
it. Before and current catalogs have separate generations and disjoint
slot ranges. K preserves exact family names even when two keys fold
to the same spelling. This matters when a later case variant changes
its stack. The current declaration projection does not contain icons.

[observed] The first combined decoder and comparator failed the Lean
cutpoint check. Extracting the comparison into cl_design_compare_stacks
kept the two arenas and face ranges borrowed. The release build then
verified 848 of 1,530 root sites and 1,433 of 2,562 linked sites,
leaving 682 and 1,129 residuals. The standalone library has 24 modules.

[observed] Seed 1121 disabled the end-of-packet guard in declared.lsrk.
All valid packets used their complete name and face buffers. A short
buffer and an end past the buffer already failed, but an unused suffix
passed. The new cases reduce just the final name end and then just the
final face end. Both prefixes still decode. The guard must refuse each
unused suffix. All four declared samples and all four scan_fonts samples
now fail tests. Only those two files received fresh draws.

[observed] The integrated parent at this revision cannot resolve eight
collections calls. Staging the collections API and qualifying its two
scale functions in scratch let the 638-source build finish. See
[the parent assembly request](NOTES.md#parent-join-at-9103dc16d5).

[observed] The unmodified lower suite reached 28 calls and passed 205
tests with three ignored. The dependent reached three calls and passed
25 tests. Neither suite exercised the new entry points. The adapted
harvest reached all 51 and matched 100 public and 786 private vectors.
For both skipping and replacing, the two scan calls changed private
answer 697 and the declaration call failed a test. Across all bindings
each control caused 26 failed tests and 25 changed answers. This gives
direct evidence for the helpers. Rust still owns the typed expansion,
the persistent offer and the syntax comparison.

[observed] The native three-arm and Wasm runs passed 931 replay tests
and five separate service checks. All 51 return inversions were detected.
The live challenge rejected 78 executable samples and three audit faults.
Two compiler rejections receive no test credit. The generated run made
one million reference comparisons and one million invalid byte trials.
The read oracle panicked on 1,784 UTF-8 boundaries. K returned the
corresponding refusal. Four overflow settings agreed on 224 outcomes
including 80 panics. The generated workload covers existing scan, package,
role, scheme, pin and interning operations. New font behavior has
separate, focused cases.

### Font comparison protocol

[observed] The font benchmark appends the release bindings and scan
helpers only to the scratch Rust crate. It runs both arms in one
binary. A frame takes four own rows including a family and style,
children present and no class. Rust uses its family check and Fonts::of.
K takes the same input through design_fonts. The declaration workload
alternates equal file observations and a changed length. The two maps
are independently allocated with three family keys and six faces each.
Rust uses Arc equality on those distinct objects. K receives new
conversion buffers, stacks and catalog slots for each comparison.
Both arms must give identical answers before timing begins. Each
workload has 13 alternating pairs of 50,000 calls with a Rust repeat.
Peak process RSS comes from separate invocations of that same binary
running both workloads for one arm. It includes binary and allocator
costs. It does not isolate per-snapshot storage.

[observed] [Raw pairs](oracle/bench-fonts.csv) give the following
batch medians in nanoseconds. Ratios summarize individual pairs,
using the fourth and tenth ordered ratios for the quartiles.

| Workload | Optimized Rust | K through adapter | Rust repeat | K/Rust median | Quartiles | Range |
|---|---:|---:|---:|---:|---|---|
| Select snapshot | 4,673,459 | 15,214,750 | 4,638,625 | 3.248 | 3.219–3.273 | 2.324–3.396 |
| Compare declarations | 1,113,375 | 55,064,084 | 1,097,750 | 48.447 | 44.773–49.792 | 36.564–59.423 |

Rust won all 13 pairs in each case. The Rust repeat ratios ranged from
0.529 to 1.071 for frames and 0.664 to 1.331 for declarations. Their
medians were 0.973 and 0.995. The K process peaked at 3,112,960 bytes
RSS and Rust at 2,801,664. One process measurement per arm gives no
estimate of memory variance. The release build reported unused helper
warnings in the disposable projection module.

[inference] Reconstructing two catalogs, copying each path twice per
comparison across the two snapshots, and folding names on every offer
are plausible contributors to the declaration cost. Profile separately
after the caller can retain immutable snapshot owners. Measure building
each catalog once per generation and lending its key table to successive
checks. Preserve exact case, separate slot lifetimes and fresh file
observations even on a cache hit. Frame collection currently allocates
an attribute list, byte pool, ends and selection buffer. Measure a
borrow from the typed attribute store with a reusable selection buffer.
These comparisons do not measure the full retained read or row preview.
Keep shipping Rust.

[observed] The [package diagnostic control](oracle/bench-catalog.csv)
again used 13 alternating pairs of 50,000 rewrites. Median batch times
were 3,846,750 ns for Rust, 4,387,083 ns for K and 4,290,375 ns for
the Rust repeat. K took longer in all 13 pairs. K/Rust had median
1.090, quartiles 1.075 and 1.197 and range 1.043 to 1.306. Rust repeat
ratios had median 1.040 and range 0.846 to 2.373. Peak RSS was
2,621,440 bytes for K and 2,605,056 for Rust. The repeat spread and
single RSS readings limit the precision of this comparison.

## Lexical lookup, kernel theme conversion and scale batches at 6af607bf61

[observed] The steering identifies three Rust files. Only the scan
consumes an expression in a lexical scope. Its five typing sites cover
own and applied rows, an each list, a match subject and a let value.
The frame directory is private to contract-types. A read-only iterator
in the scratch copy lends push order, region flags and the complete
declarations. K interns the spellings, imports the frames through
ct_component_child, checks the load kind and asks ct_infer_occurrence.
It returns the selected ordinal to the borrowed type table. Frame
zero remains empty. First declaration wins inside a frame and an
inner frame hides an outer one. Props, actions and action parameters
defer. All eleven reference kinds appear in the 44 Rust cases.

[observed] The project also tests an original component directory with
the six declaration counts and both synthetic slots, before receiving
region frames. This is an independent entry to cl_design_scope. The
current caller already holds elaborated frames. Importing those as
raw declarations would assign new group and action indices. The caller
still needs the original typed expansion for members, templates,
conditionals and nested lets. A scoped type for a single identifier
cannot establish the result of an arbitrary checked expression.

[observed] The unbound parses call is used to admit a profile candidate
before binding. A private accessor in scratch lends the names of the
active thread's declarations. K keeps the limited-host flag and checks
the raw color using ks_theme_color. For scan roles, the canonical and
alias paths call the kernel's ks_theme_role_named. The installer checks
all 216 declarations reachable from the eight kernel roots before using
the flat parent's qualified symbols. The scoped test exercises a local
token, a missing profile, the original byte range, first reason, wrong
thread and restoration of the outer binding. The 22 raw Rust comparisons
include valid and invalid declarations with and without an active profile.
The ordinal of a registered profile does not represent the host's
process-wide interned color ID or its capacity. The installed kernel
table for the rest of a lowering job is still outside this loan.

[observed] Scale names retain order and duplicates when imported by
cl_scale_declare. cl_scale_lookup suppresses a base shadowed by the
app. For a binding, the entire sequence of the default and subsequent
slices enters one K batch. A failed length preserves its written tuple.
A failed shadow fold omits the failed columns. A folded shadow whose
codec refuses it keeps its text for the location and error. K chooses
the first failing tuple and column, the diagnostic ID and exact message.
On the measure side, K selects distinct ranges in first appearance
order and locates the first tuple that drew a given pixel string. The
23 new Rust cases include repeated values, a later tuple failing,
negative shadow lengths, empty inputs and original whitespace.

[observed] The production parent now builds without a local workaround.
The lead stages the collections API and checks its scale definitions
against the params provider before sharing them. The unmodified join
compiled 723 inputs on Laser 3214567e with 45,219 of 73,540 sites
certified. The earlier missing calls and shadowed names are resolved.

### Release measurements for the three shared services

[observed] `./check.sh bench-lookups` uses the pinned Rust functions
and the same K adapters used by the scratch integration. Each arm
takes the same inputs and must match before the timer starts. The
identifier test looks through an inner iteration frame for slot15 in
a 16-slot outer frame. The unbound color test has one active profile
and reads `color(--brand 0.25 0 0.75)`. Expansion receives the length
strings `calc(space.xs + 1px)` and `4px`. Release LTO is off for both
arms. The [raw data](oracle/bench-lookups.csv) contain 13 alternating
pairs per operation, 5,000 calls per batch and one Rust repeat per
pair. The times below are batch medians in nanoseconds. The ratios
use the individual pairs, with the fourth and tenth ordered values
as quartiles.

| Operation | Rust | K via adapter | Rust repeat | Median K/Rust | Quartiles | Range | K slower |
|---|---:|---:|---:|---:|---|---|---:|
| Identifier | 190,958 | 8,101,709 | 220,209 | 40.087 | 37.135–42.293 | 34.651–45.941 | 13/13 |
| Profile | 1,627,333 | 4,349,458 | 1,630,375 | 2.670 | 2.486–2.686 | 1.965–2.695 | 13/13 |
| Columns | 14,228,791 | 14,691,709 | 13,997,917 | 1.048 | 1.022–1.108 | 0.892–1.261 | 11/13 |

Rust repeat ratios had medians of 0.986, 0.999 and 0.964. Ranges
were 0.872–1.459, 0.760–1.221 and 0.767–1.169, respectively. Peak
RSS from a separate process per arm running all three operations
was 3,915,776 bytes for K and 3,751,936 for Rust. These single
readings include the executable and allocator. They cannot show
memory variance or storage per lookup.

[inference] Each identifier crosses the ABI with a freshly encoded
stack, name pool, type rows and workspace. Rust reuses the existing
scope. Profile admission also copies the declarations. Measure a
generation-scoped loan once per immutable input, then profile repeated
queries separately. Check shadowing, first match, stale generation
refusal and thread restoration before timing the integrated scan.
The column comparison overlaps repeat variation. None of the three
establishes parity or measures an entire lowering job. Keep Rust.

### Evidence for the shared services

[observed] The reference supplied 100 public and 875 private vectors.
The 1,020 K tests passed in all three native configurations and on
WebAssembly. The six additional loan and provider tests also passed
on those targets. The 57 native fault tests cover 55 altered returns
and two schema tests. Four combinations of debug assertions and
overflow checks matched for 224 calls including 80 panics. Lean
certified 868 of 1,564 sites in the root and 3,318 of 5,464 across
the linked build. The remaining 696 and 2,146 sites keep runtime
checks.

[observed] The existing generator ran one million seeded comparisons
and one million invalid byte trials with 1,784 caught Rust read
panics. It exercises word scanning, dotted names, roles, scheme,
read, package messages and namespaces, pins and literal owners.
Its malformed byte trials cycle over 256 strings. It does not give
each new color and scale reader a million independent grammar cases.
The additional 44 scope, 22 color and 23 scale cases are fixed vectors.
The caller still needs equivalence at the profile intern limit, at
deeply nested type shapes and at packet and scratch lengths near the
binding limit. R11 and R12 remain open.

[observed] The four edited implementations each refused four fresh
mutations. For the other 19, the replay records bind unchanged draws
to this build and its current tests. Of the 92 samples, the compiler
rejected two. The 90 executable samples, three earlier audit faults
and two scope regressions yielded exactly 95 failing witnesses in
the live negative run. The extra checks cover an invalid frame and
a checked type that disagrees with the lexical type. They caught two
changes that the first scope run missed.

[observed] The adapted lower suite passed 205 tests with three ignored
and reached 31 entries. The dependent exact-core-eval passed all 25
and reached four. The lower tests called the color reader and both
scale functions. The dependent called the declaration reader. The
adapted vector run reached all 55 entries and reproduced the 975
reference answers, including direct identifier lookup. For each of
skip and replacement, 28 controls broke a test and 27 changed an
answer. The extra lower document skip also failed as expected.
The new color and declaration controls failed tests, the tuple
controls changed answer 654 and the identifier controls changed
answer 752 in the private harvest. These controls establish that
the adapter depends on K for those results. The six source files
remain partial at their previous rungs.
