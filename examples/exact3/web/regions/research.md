# Web regions port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop, Verification
**Author:** Codex, web regions lane
**Date:** 2026-12-16

## Decision

[inferred] Keep Rust in production. The loader has a K counterpart for every item.
Seven other source files share work with the pinned Rust build. The
[coverage table](coverage.csv) names the portion compared in each file.
No row has passed integrated acceptance. This is the author's assessment.
The lane bars agents, reviewers and remote calls. The Astra 6.3, Fable
and Neon seats were left open. The coordinator later supplied an independent audit of the previous
revision. See [the response](AUDIT-RESPONSE.md).

## What changed as the experiment grew

1. Start with ordered loader substitution. Marker counts must include
   the already consumed prefix. Looking for the next slot after inserting
   authored code would count a marker that came from the author. K scans
   the immutable template and advances one source offset. The Rust
   diagnostic is represented by the first bad marker and rendered by K.
   The first baseline below justified keeping the experiment separate
   while continuing the other sections.
2. Add route guard recognition, sorted candidate merge, sharing thresholds,
   literal path conflicts, SRI and boot code. Template selection needs
   two variants. A bit stack selects and trims the known nested templates.
   Five ordered passes implement the general Rust helper on supplied
   strings. The frozen JS is program data in templates.lsrk. K selects
   the alternatives and fills the holes at runtime.
3. Continuation edits need stable ordering at equal offsets. Arena
   insertion order preserves ties, including adjacent replacements and
   empty insertion points. K checks ranges and source bytes before the
   caller accepts the resulting prefix. The first combined function
   failed the Lean cutpoint check. Separating the copy loop into
   web_regions_splice allowed the same program to certify. The original
   diagnostic reported 284 residual sites without naming a loop.
4. Scalar output and cold scripts have different owners. The scalar
   writer inserts opaque lowered expressions once. A placeholder inside
   an expression cannot trigger another substitution. The timer closure
   propagates through writers to a fixed point and emits in plan order.
   Later changes moved capture, stack assembly, module hashes, map
   attachment and scalar admission into K. The caller still provides
   active code, values and canonical paths. One early test used a zero
   program counter for two successive instructions. The scanner correctly
   treated the second as a new body. A positive second counter now tests
   the allowed case while a separate witness tests the boundary.
5. The last loader section takes values in preorder, with an explicit
   stack for containers. No Rust JSON formatter sits under this writer.
   It covers three-cell rows, empty and nested collections, signed and
   unsigned limits, finite binary64, script delimiters and invalid
   spans. An invalid container or partial row refuses the whole prefix.

6. Compiler update 4 removed the need for borrowed arena copies. On
   this pin an explicit comparison also makes the offset and remaining
   capacity checks visible. A mismatch at the last byte, end-of-input
   empty needle and maximum offset all have witnesses. The new staging
   scan caught a second definition of web_regions_press during the
   draft work. Both meanings now have distinct names.
7. The guard cache uses indices and tags instead of stored loans. K
   issues a direct recognition request and, only when necessary, an
   indirect walk. The VM completion distinguishes failure from a valid
   non-Boolean. Snapshot handles provide LIFO scalar view scheduling.
   Indexed gates follow shared derive bodies at most once. A name
   projection can skip an alias at one use without losing a different
   use that consumes the whole entry. All of these tests still depend
   on accurate host facts. The seven [small examples](BLOCKERS.md)
   isolate the missing inputs.
8. Eligibility now projects frame ancestry, stack subjects, resource
   reads and validation writes. The first adapter passed all private
   observations but failed an unchanged data-split test. Applying
   the request exclusion twice masked the test's injected address
   decision. The fixed adapter honors the returned fact. The original
   seeded test and a direct K regression exercise that distinction.
   The cold module and roots now take string pairs. K emits and escapes
   the JSON. The adapter no longer turns these tables into JSON values.

## Dependencies and ownership

The shared WebSpan is imported from the unmodified web types module.
There is no duplicate definition. Use the nine unchanged base 007
modules in vendor/base for UTF-8, conversion, JSON, radix, SHA-256
and base64. The private stage adds imports in front of the unchanged
chunks policy module. The combined web build resolves that import
against chunks. The sanitize sibling provides script escaping. The final integration
merge supplied routing's web_routing_select. It replaced the local
general selection pass. The compact selector still recognizes the
specific fixed boot and capture markers. All three dependency copies
are unchanged and excluded from the regions count.

The fixed-width operation, event and field tags are the subset used
from the plan wire format. eligibility.lsrk, literal.lsrk, graph.lsrk
and name_guards.lsrk consume those decoded rows. Directory and graph
examples informed the layout. The local helpers are byte append,
unique nonoverlapping match, span bounds, decimal insert and escaped
JSON quoting in bytes.lsrk, ordered slot selection and compacting in
loader.lsrk, formatting in scalar.lsrk and stable edit insertion in
continuation.lsrk. No external crate is called from production K.
Records with local invariants stay private. No caller loan survives
a return. Arena scratch is released at call exit. Import map digests
cover only the inner script, and insertion offsets are published only
after a complete installation. Capacity failures require a fresh retry.

The remaining joint boundary is substantial. K cannot yet run a full
projection or commit a set of files. The Rust plan and VM provide settled views, control and timer
gate facts. The active K owner supplies transitive operations. Pages and routing must provide the view and activation
descriptors and route helpers. Full ECMAScript closure, the Oxc check on omitted
references, lowering, publication, census accounting, asset lifetime
and the outer fallback transaction remain in the Rust build. See
[the interface request](NOTES.md). Owners outside this group must
coordinate those boundaries before an end-to-end replacement.

## Evidence and limitations

The 108 substitution rows include the original authored marker text,
missing and repeated slots, seeded order permutations and shared slashes. The private
harness appends a test to a scratch copy of the original module. It
records 565 observations, including three plan summaries and three
guard-cache snapshots. Two snapshots have regions to replay directly.
The adapter compares all three, including capture and own-selection
results. Two scalar rows compare the writer suffix from the lowered
fixture expressions. The [evidence](evidence.json) records the independent K
checks, Lean accounting and generated comparisons. A residual site
retains a runtime check. This is not a proof of the entire application.

An additional seeded native program compares one million inputs each
for loader substitution, ordered template alternatives, template
offsets, SRI and overlap. The alternatives include nested choices and
malformed endings. A Rust panic on a malformed choice maps to the
K refusal class -3. The panic itself is private. Numeric JSON cells
cannot carry NaN or infinity, so there is no NaN equality oracle. Its Rust
functions are extracted unchanged except for visibility. It does not
certify a million plans or a million browser sessions. Full client
behavior needs the browser. The ignored typed navigation test published
its inputs and failed at launch, and the loading fixture passed. The
52-case run recorded 208 successful default/full builds across both
modes, 16 stock builds and 31 accepted route fixtures out of 32. The
remaining fixture, visit-resource.contract, produced a credential-field
diagnostic. This is recorded without classifying its expectedness.

[Two route predicates and a name index](paths.json) each have a further million generated
comparisons. The harness slices out the pinned Rust path predicate
and parameter scan, supplying the borrowed strings and notfound flag.
It adds one test-only K export that calls the private pattern scan.
The corpus includes long segments, reserved paths, digits in initial
and later positions, control characters, repeated slashes and Unicode.
The raw single-byte checks include invalid UTF-8 only at the K byte
boundary. Rust str cannot represent those inputs.

The first isolated run used the sibling sources at b6a8643bd. All nine
vendored base files also match snapshot 007 byte for byte. The next
integration merge changed pages and added multipart entry points to
sanitize. The six-group run at e8e8008207 picked up
those changes, exposing 68 region functions, 56 pages functions and
53 routing functions. The embed smoke test made 189 calls on the
490,787-byte Wasm module. Both targets recorded 4,021 approvals and
1,852 residual checks under 3214567e. I also copied the
updated sanitizer unchanged into the isolated build and restarted the
full check to exercise it against Rust.

The initial kmutate pass used seed 41 and two sites per mutable source.
The JS constant file had no candidate operators. Nine surviving sites
in the wider pass led to focused tests for continuation tails, semicolon
copy, paths, projection boundaries, access, press shapes, direct guards
and href insertion. Earlier cold module capacity and activation length
mutants led to two additional tests. One loader mask inversion made no
progress and was stopped. The implementation now refuses a zero-width
marker. The deterministic suite repeats the inversion and requires an
actual test failure. A timeout, compiler error or exhausted fuel cannot
count as a witness. The sample does not cover every possible mutation.

The new loader pass sampled twelve changes each in bytes, loader and
loader_values. The script constants offered no operators. The first
byte sample motivated explicit checks for allocation budget, failed
push and negative quote length. After factoring those decisions the
next sample exposed a missing decimal buffer refusal. The compact
whitespace and partial value-cell changes have focused witnesses too.
On update 5 the 36-site sample had three equivalent survivors. The new
[sample](oracle/mutation) on update 6 covers every implementation file.
[Witnesses](oracle/refusals.tsv) and [equivalence arguments](mutation-survivors.tsv)
account for accepted changes. For an ambiguous operator column the
deterministic check tries every position on that line. A bounded copy
of the graph walker tests pending-list allocation failure without trying
to exhaust the machine.

## Paired timing and memory

The primary microbenchmark is loader-five in [oracle/bench.rs](oracle/bench.rs).
One batch contains 10,000 calls. Both paths construct and return an
owned UTF-8 string from the same five-slot input. Verify equality before
measuring. Drop the first pair, alternate which path goes first, repeat
Rust as a noise control and retain every measured pair in
[baseline.csv](baseline.csv). The rerun used the expanded production library
on 3214567e. The previous update 5 median paired ratio was 1.676.
Rust uses the shipping loader body compiled with rustc -O. K uses the
release static library with a caller-owned zeroed vector and checked
UTF-8 conversion. The latter adds initialization, ABI and validation
work. The comparison measures that boundary together with the algorithm.

The second audit rerun used 11 pairs. The median batch on the direct
ABI was 11.365 ms for optimized shipping Rust, 23.728 ms for K and
10.279 ms on the repeated Rust control. Median paired K/Rust was 1.659
and the second and tenth ordered ratios were 0.672 and 4.935. Rust won
eight pairs. For 293 bytes of payload, retained capacity was 512 in Rust
and 377 for the ABI caller.

[The adapter comparison](paged-baseline.csv) includes paging, UTF-8
assembly and dispatch. [The driver](oracle/bench_pages.py) compiles the
submitted Rust adapter body together with the shipping body and links
the release K library. Equivalent and shipping Rust coincide here.

| Input | Calls per batch | Rust / adapter / control median ms | Median paired ratio | Second to tenth | Retained bytes Rust / adapter |
|---|---:|---|---:|---|---|
| Five slots, 293 output bytes | 10,000 | 10.054 / 20.611 / 10.056 | 2.057 | 1.459 to 5.439 | 512 / 293 |
| Large field, 131,109 bytes | 500 | 1.417 / 1.174 / 1.422 | 0.813 | 0.804 to 0.833 | 262,144 / 262,144 |
| Split marker, 65,824 bytes | 64 | 0.709 / 12.648 / 0.714 | 15.971 | 6.290 to 26.166 | 131,062 / 131,062 |

The order interval has 98.8% nominal coverage for an independent
continuous median. Shared-host load and serial dependence weaken that
interpretation. Capacities exclude temporaries, allocator overhead,
stack and peak resident memory. Passing a large borrowed field is
cheap when K scans only a short source. A split marker on a long source
requires a scan for each slot. Profile a single traversal recording all
five match positions and overlap counts in a separate optimization
pass. Keep the overlapping-slash corpus and compare end-to-end memory
and publication time. The current measurements cannot support adoption.

### Interop proposal for paged writers

The input side can lend slices across calls, but assembling output
currently requires scratch, a length, cursor state and another copy.
Evaluate a bounded writer callback with an explicit error return and
no escaping page loan. Check that failure leaves the published output
untouched, including when allocation fails mid-scalar. A prototype
must compare copy volume, peak bytes and throughput with the current
caller-owned buffer. This is a research question for the compiler team.
No language change was needed for this experiment.

Before refreshing the sibling sanitizer the paired ratio was 1.493
with second and tenth ratios of 0.414 and 4.128. Eight of eleven
pairs favored Rust then. After that refresh on 335a4d45 the median
was 1.654, with all eleven favoring Rust. Machine load varied between
runs and the five-slot workload calls loader_from directly. The timing
change cannot be attributed to the sanitizer.

Profile repeated slot searches, validation and zero initialization
separately in the optimization pass. Test a single scan with counts for
every slot and compare error order before measuring it. Reusing an
already validated immutable span could avoid rescans if its lifetime
is tied to its owner. The current results do not isolate compiler cost.
No language change or sub-RFC is proposed. A clearer cutpoint location
and an example of lending an Arena of integers would help authoring.
Keep bounds, alias and UTF-8 checks intact.

## Earlier misses

On the intermediate 268-case replay, eight template comparisons failed.
Redirect selection was consuming the else branch of an embedded literal
choice. Preserving the literal block until the literal pass restored
268 of 268. The fixed boot scratch of 4,900 bytes applies only to the
known templates. General callers supply the input length for allocation.
An early test retained a slice loan across initialization of its backing
array (LSR1003). Initializing first made the loan valid. Stable insertion
can take quadratic time on reverse-ordered edits. Neither this case nor
the wider cost of the activation owner has been profiled.

## Integration history

The earlier results are available at 4ca27f8ba under integration.json,
integration-update4.json and session.json. The initial probe missed
17 of 42 bindings and a subsequent one missed 18. The form could
consume a false cover decision without changing published bytes. The
expanded probe copies the exact local statement from each implementation
and varies the joined, already covered and dynamic flags. It also
compares form publication, route and alias decisions, timer settlements
and stack variants. On update 5 the broad record was stale relative to
the focused probe, which caught all 61 skipped bindings. Returning zero
for a pending VM request would ask for node zero again. That binding
returns the terminal -1 when skipped.

Earlier web and session runs each had 43 and 74 failures respectively.
The session socket name includes a PID and a timestamp. A shorter
directory on macOS restored the reader A7 relaunch test. The other
73 names occurred in the stock log. Missing Playwright still blocked
browser launches. The first broad runs also failed to link documentation
tests until the adapter supplied the library search path and extern
to rustdoc. The new command compares live Rust with the adapter in one
isolated workspace and records both outcomes.

## Updates 6 and 7

This study belongs to [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md#how-the-work-is-organized)
and uses the [shared schema](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).
Update 6 permits borrowed rows and edits across files. In the draft path
the host used to build two ordered maps for route names and link targets.
K now builds an open-addressed name index and compares complete byte
spans on a hash collision. It stores the last duplicate, just as Rust
collects into a BTreeMap. The host passes the matched target rows for
each file to K. That revision kept plan pattern lookup in Rust and could repeat
the lookup for every reference to a link. Probe length and this extra work
need measurement on large plans before adoption. The comparison against
an ordered map covers duplicate entries, missing keys and non-ASCII
names. A forced cluster tests wraparound. Shared records and function
parameters cannot replace a missing Plan, VM or activation producer.

The overlap defect showed that counting from the beginning and splitting
a suffix are different operations even with a single non-overlapping
match. A proposed single scan would need to preserve both cursors. See
[the audit response](AUDIT-RESPONSE.md) for the failing examples.
At this stage, u32 slice size and recursive host value traversal limited
the loader. The second audit led to bounded transfers and an iterative
cursor. Arithmetic tests cannot establish that a multi-GiB allocation
will succeed. No cross-host speed or memory claim
follows from this run.


On update 7 the isolated module had 2,239 approved and 1,052 residual
sites. The route probe had 2,240 and 1,052. The sanitizer also changed
between the two full checks, so the increase cannot be attributed to
the compiler alone. The new bounded local record arrays cannot store a
variable-size VM graph or the 4,900-byte boot scratch. The draft name
index continues to borrow storage proportional to the actual route count.
Private cases with unsigned payloads still cannot cross the exported
interface. The existing count and refusal convention therefore remains.

The checker stages each test entry individually. Version 2 reports must
list that entry as complete. The harness checks both the per-test and
aggregate statuses and rejects invalidation and fuel exhaustion. The
first real use of the compiler comes after stock Rust, so the path
comparison reads the running compiler revision and preserves a different
launch pin when a rollout occurs during Cargo.

## Shared view and publication experiment

The six requested source rows still share work with Rust. The active
group supplies the code walk, including derive expansion and the ordered
resource spans. We use its decoder directly for a six-instruction guard.
A transitive walk there would incorrectly treat a derive body as part of
the guard. The action view distinguishes raw handlers used for literal
admission from the route-input presses seen in the projected plan.
Component carriers are omitted only on the region side of a children
query. A baked-out arm has no children.

The route owner supplies the index and lookup. The snapshot under
vendor/route follows route/oracle/join.sh in source order, importing
base_validate from the same text module as web. Literal links use the
unindexed matcher without a fallback. Drafts use a published pattern
index and a separate fallback. The draft hash table also removes
duplicate hrefs before lookup. The first differential found 21 visits
where stock reported 18. The adapter had to publish a second copy of
an index already built by another Rust caller. Each lookup is charged
to the plan. Initial construction is charged once, and the three
conversion visits are logged separately. They still cost time. A
single retained image across the whole publication would avoid this
work. A test counter cannot establish performance parity.

The file boundary uses the lead's flat encoding. K loads the shared map
for each operation, applies an edit and stores the result. This restores
the caller's map after each crossing but still copies all file bytes.
With m edits to n bytes the conversion alone can cost O(mn). Query
rewrites keep original field bytes until base_json sorts and applies
last-write-wins. Each source row currently scans the shell list for a
match. The publication report is assembled in K and converted back to
the census owner's serde value. Only malformed source diagnostics still
use serde's parser for the original error string. Raw nested plan values
take a separate path through base_display in display mode and a string
writer that preserves the plan's two longer control escapes. Options
are transparent and both lists and records are positional.

### Language questions

**Borrowed imports and effects.** Local validation proves no_alloc for
the plan reader. The same body imported as base_validate did not.
Before proposing a new effect annotation, check whether the module
interface can carry the existing verified effect. A useful regression
pair would accept the local and imported validator and reject an
allocating replacement in both cases.

**Loop verification.** A parser loop followed by a counted writer
failed Lean's cutpoint check. Splitting the two traversals kept the
capacity checks and passed both builds. A smaller test should determine
whether independent loop invariants could avoid the split. Neither
experiment requires relaxing ownership or trusting a caller's length.
No syntax change is required by the port.

**Adoption.** Profile the flat-map conversions, route-image copies,
query scan and repeated code-table conversion in an integrated
publication. Compare the same inputs with an equivalent Rust bridge and
with shipping Rust, including peak allocation. A retained map and route
image should be evaluated together with their lifetime checks. No
production decision follows from the loader-only baseline.

### Verification after the shared imports

The [full comparison](evidence.json) found no additional failing test
names. The earlier matrix discrepancy did not recur. Stock Rust and the
adapter still have broad failures. [The report](REPORT.md) gives each
suite separately. The publication-only loading case passed while the
browser-dependent cases stopped before launch. A passing comparison is
insufficient for rung 3 or adoption.

The earlier dependency build at aa4e82d684 succeeded
on both targets. An additional join of all 42 groups failed before
compilation on ten name conflicts. Repeating assembly without regions
reported all ten again. The lead has since resolved the collisions. The [combined dependency
build](combined.json) on 31a620780c included 85 region functions and
passed 189 embed calls. The isolated module has 4,640 approved and
1,818 residual sites. The [route probe](paths.json) has 4,641 and 1,818.
The [lead requests](NOTES.md) identify the remaining providers.

### Second audit implementation

Paging exposed a difference between representing the data and emitting
the syntax. The host can lend a tree as row and child events without
choosing JSON text. K can format each event, preserving the last two
dashes between pages. For the fixed boot templates, K builds the frame
before inserting user strings, so even a field containing all the frame
codes cannot introduce a second insertion. A 64 KiB page keeps expansion
and byte offsets inside the existing ABI. This size is a tuning choice.
The 2^32 offset tests, page splits and mutation checks are listed in
[the response](AUDIT-RESPONSE.md).

The scalar adapter now issues three walks and five access queries to K.
The host still unions sets and supplies the live VM and the expression
printer. A borrowed slice across a call does not give the group ownership
of the snapshot or helper registry. Timing those transitions in a full
application remains a separate experiment.
