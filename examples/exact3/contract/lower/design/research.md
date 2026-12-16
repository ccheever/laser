# Contract lowering, design

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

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

## Shared design records on Laser 3214567e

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
