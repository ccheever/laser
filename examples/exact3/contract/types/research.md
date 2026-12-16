# Contract types in K

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-15

## Current decision

Keep shipping Rust. The [current register](SEAMS.tsv) identifies the
remaining shared stores and operations. The sections below follow the work in time
order. See [the coverage report](REPORT.md) for current totals and
each group's research file for the isolated comparisons.

## Context

[observed] LLP 0000#purpose-and-current-state is in foundation.
LLP 0042#how-the-work-is-organized, LLP 0041#parallel-handoff and
LLP 0040.001.000#schema-only-revision guide the experiment.
LLP 0041.004#one-decision-before-verification motivates fixed widths.
The lane brief confines research to this directory and excludes
reviewers. Astra 6.3, Fable and Neon remain open. No independent
review, adoption decision or change to production Rust.

## URL admission

[observed] The first slice imports CtUrlSink and CtUrlRefusal without
joining shared.lsrk on native. The checked native graph includes the
unchanged base snapshot 002 text module. The Wasm build joins them
once. The staged test harvests all 28 admission calls in the original
test, adds boundary and seeded inputs and compares status and folded
payload bytes, including the byte after the result. Seven wrong rules
were rejected. See [evidence](evidence.json). The sink order includes
MediaSrc. Empty and malformed transport are distinct. K owns decisions,
validation, output cursor and failure. Caller storage stays borrowed.
No local Exact3 substitute. The remaining URL writers still run in Rust.

[inferred] The schema import pays for itself by keeping one source
of tags and fields. A field loop limit needed a local for Lean.
Keep scalar calls until the full checker measures the cost. No language
change proposed for this slice. The explicit errors are useful because
a failed call cannot safely export an edited cursor.

## Measurement plan

Measure mixed-url-admission, alternating optimized Rust, a repeat Rust
control and optimized K with the same Rust-facing ownership and full
result checks. Use warmups, then 21 triples. Report the median paired
change with a seeded bootstrap interval and allocations separately.
An interval spanning parity is inconclusive. No integration speed claim
without timing the full checker. Keep shipping Rust.

[observed] At baec0184 with the first Rust-facing admission adapter the
[21 paired samples](oracle/bench.txt) show +320.62% [+288.59, +355.25]
for K, control −0.28% [−0.68, +0.20]. Rust used six allocations and 55
requested bytes per eight calls. K's adapter used 24 and 411. The
algorithm takes loans. This cost includes flattening the scheme list,
validating text again and allocating output even when none is returned.
The Rust reference and shipping body coincide. The trace counts Rust
allocator requests, excluding C runtime, stack and peak process memory.

## URL policy and origins

[observed] The widened oracle runs the original admission test body
and contract-lower's origin test body with recording forwards. It checks
347 vectors, including ordered normalized lists, rendered JS and regex
text, static raster strings, all URL errors and origin text. A first
run reported `12/24 passed`. Two diagnostics printed escaped bytes
literally. Fixing the K literals restored all 24 cases without changing
the oracle. The unmodified suites run in a scratch overlay with every
URL function replaced. Rust retains the two public enum declarations.
Constants are materialized from K, not copied from the reference.
The reference and overlay both pass 78 types, 2 analyze and 205 lower
tests, with three lower tests ignored by the reference.

[observed] [Repeat after completing URL](oracle/bench-url.txt) on the
same input and timing rule gave +369.26% [+361.30, +390.24], Rust
control −0.01% [−0.11, +0.19]. Requested bytes stayed 55 versus
411. Timing includes the adapter. Passing the full dependent suite
is correctness evidence only. No shipping change.

[inferred] If profiling the integrated checker shows URL traffic
matters, try a borrowed scheme list flattened once per configuration.
Measure Rust with the same reuse and include both configuration setup
and hits. Defer syntax changes. A dedicated language construct is
unjustified by the cost of one adapter.

## Scope frames measurement plan

Measure frame-find-64 with eight fixed hit, miss, duplicate, non-ASCII
and late-insertion queries per batch. The reference is the private
shipping Frame source compiled without edits. The Rust and K adapters
both borrow query strings, return the first matching position and
check every answer. Warm both indexes and append a key before timing.
Use the same rule and Rust repeat control as for URL admission. Trace
allocation for construction plus first lookup and for warm calls
separately. No claim about integrated checker speed follows.

## Integrated measurement plan

Measure checker-actions-32 as a separate integrated workload. Parse once.
Check a component with 32 numeric state declarations and 16 actions,
each reading a parameter and a slot. Compare the pinned check_all against
the same Rust checker with all three lead bodies swapped for the adapter.
Build both with the same dependencies and release settings. Validate the
inferred component before timing and compare every slot and parameter
on each invocation. Include destruction. Time 64 complete checks per
arm with the same three warmup rounds, 21 rotating triples, control and
interval rule. Count allocator requests separately. This measures the
scope path. URL handling is a separate consumer path.

[observed] The [integrated run](oracle/bench-integrated.txt) took
21.41% longer with the K adapter [20.85, 21.76]. The Rust repeat
changed −0.24% [−0.43, +0.26]. Rust requested 166,300 bytes in 1,732
allocations per check. The adapter path requested 203,124 in 1,850.
The measured path is check_all through inference, scopes, publication
and drop. Parsing was common setup. The generated component exercises
repeated lookup and parameter frames. It makes no URL calls. The same
release libraries and parser feed both implementations. Rustc builds
the overlay with one codegen unit, abort on panic and optimization level
3. Thin LTO links the executable. The reference uses the shipping Cargo
release profile. Code placement, the FFI and the extra host payloads
remain confounders.

## Scope frames and ownership

[observed] The [frame oracle](oracle/frame.rs) forwards private
calls to the original frame.rs and observes the first four Scope
fixtures. It also calls the public binding and member helpers. Its
176 vectors contain 145 lookups, 19 frame constructions and 12 member
queries. Cases cover the threshold, inserts before and after indexing,
duplicate names, shadowing, empty and non-ASCII keys, option and bounded
list handling, a u32::MAX local and missing shapes and fields. The
[private cases](oracle/frame_cases.lsrk) check storage refusal and retry,
corrupt offsets, full collision chains and invalid text. Arc cloning
and copy on write are exercised by the Rust scope tests. Only four
fixtures were harvested from scope_tests.rs. The file is still rung 0.

[observed] K partitions the loan, keeps ordered rows, decides when to
create the index and rebuilds it across growth. It compares the full
key after a hash collision and preserves first position. Constructors
choose region, binding, type and order before the branch publishes the
frame. Nothing is pending after a synchronous call. Short capacity
leaves the old publication intact. Tests can retry on larger storage.
Release belongs to the enclosing branch. The adapter retains payloads
needed for direct Rust field reads. The as-yet unported scope holds
the branch lifetime, region depth adjustment and copy on write. Rust
also supplies transport storage and locking for the overlay. None of
those operations earns driver coverage.

[observed] Named imports of CtFrame, CtBinding and CtTy remove a native
source join. The flat integer projections work with the same record
declaration in both consumers. A record still cannot cross a sibling
call. Frame methods take scalar IDs and word slices instead. The
production Wasm build joins text, shared, url, frame and frames once.
The compiler accepted a missing named import and three-arm execution
caught the error. Explicit imports fixed it. A loop ending in a record
field needed a local and multiplication needed ordinary assignment.
See [minimal examples](BLOCKERS.md). These are compiler diagnostics or
implementation gaps. No new language feature is proposed.

[inferred] The binding layout is easy to inspect and the absence of
hidden storage makes rollback simple. The cost is explicit packing,
especially for a member lookup that starts from the Rust shape map.
Record parameters across sibling calls would reduce plumbing in K.
The existing record import proposal covers that direction. A diagnostic
for unresolved function names would catch a real mistake earlier.

## Helpers and dependencies

[observed] The native and Wasm lead builds use the unchanged UTF-8
validator and scalar decoder from base snapshot 002. The URL file owns
ASCII byte folding, URL-specific comparisons, scheme rendering, raster
literals and ct_origin_space. The last matches Rust char::is_whitespace.
The newer base working tree has base_whitespace. The numbered snapshot
still lacks it. Switch when a snapshot includes it. The frame file owns
ct_frame_hash and a first-position index. The snapshot table uses
editable two-u64 buckets, upsert and a single byte blob for queries.
The frame needs immutable lookup by a separately borrowed query in a
u32 position table. Its FNV-1a and linear probing are local. Adversarial
collisions can turn lookup into a full scan. This is a risk for large
inputs and has no timing bound beyond the checked table width.

[observed] No external Rust dependency or missing Exact3 crate function
was needed for these three files. The local field projection in
ct_shapes_member reuses frame lookup while the records group's
ct_records_field is absent. Switch to that group's shared shape index
at assembly. This local projection earns no records.rs credit. The
syntax/shared and plan/types declarations and the num, route and
engine/stdlib providers are vendored unchanged for the other groups.
The driver still needs syntax tree, expansion and hygiene support.
Plan value support is incomplete. The check_all benchmark therefore
keeps all other checker logic in Rust.

## Cost and decision

[observed] The [runner](oracle/run.py) reports the median of the 21
within-round percentage changes relative to Rust after three warmups.
Each triple rotates the starting arm. The 95% intervals below take the
250th and 9,750th ordered medians from 10,000 resamples with replacement
of the paired changes, seed 243. The two section workloads run 65,536
calls per arm. The reference is shipping Rust. Timed calls include
adapter work and result checks. A separate build counts Rust allocator
requests. The allocations include host transport. They exclude stack,
native runtime internals and peak resident memory.

| Run and workload | Rust repeat change in % | K adapter change in % |
|---|---:|---:|
| [Baseline](oracle/baselines.txt) URL | −0.19 [−37.39, +16.51] | +378.16 [+236.36, +530.29] |
| Baseline lookup | −0.54 [−4.30, +2.82] | +60.29 [+57.83, +63.54] |
| [Portable repeat](oracle/bench-repeat.txt) URL | −0.03 [−0.41, +2.76] | +360.10 [+310.79, +418.62] |
| Portable repeat lookup | +2.48 [−21.67, +5.12] | +78.03 [+66.56, +86.76] |
| [Integrated run](oracle/bench-integrated.txt) URL | −0.02 [−0.22, +1.66] | +305.77 [+299.52, +350.65] |
| Integrated run lookup | −6.65 [−8.84, +2.16] | +64.08 [+58.55, +76.36] |
| Integrated run checker | −0.24 [−0.43, +0.26] | +21.41 [+20.85, +21.76] |

[observed] Frame setup plus the first lookup requested 4,412 bytes in
65 allocations for Rust and 3,660 in 10 for the K adapter. This excludes
the common input vectors and the later insert. Warm lookup requested
zero in both. Eight URL calls requested 55 bytes in six allocations
for Rust and 411 in 24 for the adapter. The integrated checker increased
requested bytes by 36,824 per check. The raw samples show shared-host
noise. Every candidate interval lies above zero.

[inferred] Keep shipping Rust. A later profile should separate mutex,
ABI, repeated validation, packing and probe costs. Test interned IDs
end to end after the driver lands, charge interning and publication on
both arms and remeasure the combined path. The scope workload measures
one valid program. Timing of the lowerer's URL consumers, large shape
projection and the full K checker remains open. Author assessment only.

## Final lead verification

[observed] The updated [replay](oracle/replay.lsrk) runs every URL
vector with the exact result length. All 172 nonempty results first
try one byte short and check the unchanged destination. The other
175 results use a zero-byte destination. The mutation suite now
distinguishes roster sizing from diagnostic sizing. The initial anchor
matched both branches and the harness refused to mutate either.
The final suite has 21 URL and 17 frame mutations. Every one produced
a failing K test. Both clean modules passed all three arms and Node
ran all 25 URL and 23 frame cases as Wasm. See [evidence](evidence.json).

[observed] The native URL dependency graph has 153 approved Lean sites
and 67 residual sites. The frames graph has 114 approved and 117
residual. Both include the text dependency. The production Wasm join
has 236 approved and 154 residual. A cold build from a temporary copy
of just the runner, schema, lead files and base text produced both
archives and the Wasm module without a Rust tree. This checks linkage
and reproducibility. Residual runtime checks remain.

## Shared record handoff

[observed] The two-consumer [probe](oracle/schema.py) at dc92ac9b
constructs the frozen declarations independently with different values
in each file, including values above u32::MAX for the wide fields.
Both read each field. All 40 records and all 153 fields worked on the
three K arms. The native archive built with Lean. This removes the
need for a source join to share these layouts. Record arguments,
record results, arena arguments and explicit targets still need a
join. See [reductions](BLOCKERS.md). The schema hash is unchanged.

[inferred] Preserve nominal layout names and use the module checker
for ordinary consumers. Keep the joined graph as a separate integration
test to catch duplicate names and ordering failures before deployment.

## Diagnostic and surface measurement plan

The lead now owns records and diagnostic operations in addition to the
original frame and URL slice. Measure diagnostics-24 as 24 ordinary and
hole pushes plus 24 surface observations and reads on a fresh sink,
including repeated keys, duplicate coordinates and conflicts. Validate
ordered payloads and lookups against the pinned private modules. Use
three warmups, then 21 rotating Rust, Rust control and K adapter triples
of 128 batches. Count allocator requests separately for one batch.
Re-run checker-actions-32 on the combined scratch overlay. Keep the
same paired interval rule. Both include the cost of transport.

## Diagnostic sink and surface arguments

[observed] K admits, suppresses and orders diagnostics in a caller
loan. ct_sink_keep returns the unknown type on semantic failure.
ct_sink_keep_unit also accepts an already successful operation. The
surrounding checker still reads, splits, appends and filters errors
directly, so the Rust adapter packs the live prefix for each submission.
Hole collection and the enclosing generation still belong to other
passes. Surface arguments use ordered binary search over five-word
keys. An exact structural encoding separates empty and wildcard actions.
K retains the first agreement and permanently clears a conflicting
entry. The adapter supplies byte and word buffers and holds the Rust
payloads until the component drops. Its only change to lib.rs in the
scratch overlay selects the new private surface owner's empty constructor.

[observed] The pinned sink and surface modules produced 109 operations
and 27 visits. The ten replay tests check every intermediate observation
on all three arms and Wasm. All 16 mutations failed tests. A first mutant
that removed the row count check survived 10/10. Comparing the empty
map in both operand orders caught it. A base_compare call without
named arguments failed with LSR0108. The explicit labels are useful on
same-typed parameters. The earlier URL whitespace mutation became an
unused import (LSR0202) after switching to base snapshot 003. Targeting
U+205F in the condition keeps the import live and tests behavior. The
numbered snapshot now supplies base_whitespace, replacing ct_origin_space.

[observed] The [diagnostics baseline](oracle/bench-diagnostics.txt)
measured +537.55% [+534.16, +562.33] on the adapter, with a repeat
control of −0.54% [−0.95, −0.19]. Requests grew from 78 allocations
and 7,798 bytes to 395 and 57,242. The test keeps the shared input
outside the meter. Both arms return ordered errors and per-site values.

[inferred] Repacking errors for every operation and serializing type
trees are likely expensive. Profile the driver with a long-lived K
diagnostic buffer and canonical type IDs before considering compiler
changes. The loss rules out adoption. The contiguous surface map
trades linear movement at insertion for compact ordered reads.
No syntax proposal follows from this comparison.

## Literal argument measurement plan

Measure format argument validation, currency selection and Unicode
edit distance on identical expression inputs, including failures and
their full message text. Compare 21 rotating triples after three
warmups, retaining checks and the Rust control. Repeat the allocator
trace on one batch. The checker workload remains a separate comparison.

## Literal checks

[observed] All 258 Rust vectors passed in 34 tests across native,
ASan/UBSan, Pilot and Wasm. The first replay reported 32/34. Two words
differed in a formatNumber currency refusal. The corrected K literal
matches the original full message. All 15 mutations failed tests.
The compiler rejected a rebindable message slice with LSR1013. The
writer now receives each message at its branch. The diagnostic inputs
cover the syntax idiom for methods, argument zero, out-of-range digits,
a unary negative expression, signed zero, non-finite values, invalid
bounds, currency arity and edit distance over Unicode scalars. Rust
fixtures and additional cases are in oracle/literals.rs.

[observed] The lead vendors the unchanged base 003 fields and
number modules for float parsing, decimal display and integer display.
ct_lit_method and ct_lit_argument are local versions of the relevant
contract-syntax idioms until a callable provider lands. The roster is
committed as K. The distance loop uses base_scalar and a caller loan.
Each diagnostic sizes the full result before publication.

[inferred] The two-pass rendering protects the previous publication
on refusal. It repeats scanning and argument classification on the
failure path. A private builder owned by the driver could amortize
that work without adding a new syntax form. Keep that comparison
for the integrated optimization pass.

[observed] The [first combined timings](oracle/bench-literals.txt)
show +39.67% [+38.86, +65.72] for 512 batches of eight literal
operations. Rust repeat −0.04% [−0.36, +0.30]. Requested bytes per
batch rose from 1,044 in 30 requests to 2,501 in eight. The checker
preflight then failed `assertion left == right failed` on the private
surface field. Rust displayed an empty map as `{}` while the adapter
displayed its storage structure. The adapter now formats published
rows in canonical map order. The original assertion is unchanged.

[observed] The [second run](oracle/bench-six.txt) passed the unchanged
checker assertion. Literals cost +52.87% [+49.86, +57.22] and the
checker cost +32.67% [+31.00, +41.92] with Rust repeat −0.06%
[−0.59, +7.99]. Checker requests rose from 1,732 for 166,300 bytes
to 2,023 for 207,420 bytes. No adoption.

## Shadow declarations measurement plan

Measure shadows-8 as one declaration scan plus eight lookups of direct,
lifted, ambiguous, top-level and missing names. Build equivalent maps and
compare the full note text. Use 128 batches per timed arm, three warmups,
21 rotating triples and a separate allocator trace for one batch. The
shared syntax tree is outside the timer. The adapter must pay for
marshalling the public Rust map. Keep the shipping reference.

[observed] The [shadow benchmark](oracle/bench-shadows.txt) took
+300.98% [+297.69, +317.51] against Rust, with a repeat of −0.45%
[−1.19, +0.92]. The adapter allocated 10,001 bytes across 103 requests
against Rust's 2,587 across 27. The oracle covers all 63 names from
Stdlib::ALL and exercises first insertion, a prior declaration, lifted
names and ambiguous component ownership. All 120 vectors passed in 21
three-arm and Wasm tests. Ten mutations were rejected.

[inferred] Converting the full map on every lookup likely explains
part of the overhead. Keep it in one generation in the integrated
pass. ct_shadow_standard holds a local roster until exact-plan ships
a callable Stdlib::from_name. No faster-than-Rust claim.

## Strings measurement plan

Use eight calls with two locale choices, explicit fills, missing and
unused arguments, a duplicate and a typo. Require exact results and
spans. Include base-table selection and all adapter work, leave syntax
and tables outside the timer. Use 128 batches, three warmups and 21
rotating triples against a Rust repeat. Count allocation requests and
bytes on one isolated batch. Repeat the integrated checker comparison
with the new provider linked. Keep shipping Rust pending a measured
improvement on every primary workload.

[observed] The [strings workload](oracle/bench-strings.txt) cost
+416.64% [+355.58, +437.50]. Repeat −0.14% [−3.77, +3.99]. Requests
rose from 16 for 2,932 bytes to 94 for 8,300 bytes. Strings passed 295
Rust observations across 38 tests on the three native arms and Wasm,
including the point at which to infer each child, and rejected 16
faults. Metadata compilation first reported missing documentation for
base_table and is_text_call. Both methods now carry documentation.
The first harvester failed E0451 constructing Shapes from private
fields. It now sets the public strings field after Default.

[observed] The message scanner comes directly from the Plan types
and texts snapshots. oracle/pieces.py extracts the unchanged private
declarations from their files for native and Wasm. This avoids the
writer, readers and arenas of the other Plan operations. PlanText
contains a bool, outside the integer-only import subset. The spelling
helpers ct_str_close, ct_str_edit and ct_str_hint stand in for the
syntax suggestion provider. No callable provider landed at e1c90be60.

[inferred] Revalidating the rows after each inferred child scales
poorly. The future driver could retain the validated view across calls
and keep the selected table in the check generation. A benchmark
must include the cost of creating and releasing that view.

## Placeholder measurement plan

Measure zero, nested default fields, a constant list, a field override
and an ordered multi-error refusal together. Include type and syntax
projection, result construction and every error. Use 128 batches,
three warmups, 21 rotating triples, a same-binary Rust repeat and
separate requested-byte samples. Rerun the integrated checker after
adding the provider. The host remains responsible for unported
declaration storage and Ty display.

## Mutation audit

[observed] Ran kmutate on each of the first four files below with its
default 40 faults and seed 1. The command in the copied root sources
lane-env.sh and runs python3 oracle/mutant.py MODULE. That entry joins
the changed code and replays committed Rust rows on native, sanitizer
and Pilot. Keep the directed mutations in the main check as well.

| File | First survivors | After extra tests |
|---|---:|---:|
| sink | 2 | 0 |
| surface_arguments | 11 | 1 |
| frame | 7 | 1 |
| frames | 3 | 3 |

[observed] Added cases for both text ranges, invalid stored offsets,
empty values at capacity, disagreement on both sides, frame metadata,
an unreadable key and equal text at different addresses sharing one
index slot. See mutation-survivors.tsv for each equivalent change.
Rebuilding an index unnecessarily is equivalent in result only.

## Resource placeholders

[observed] K uses independent iterative stacks for shape expansion
and override evaluation, separate value and diagnostic words and
a private text loan. The K projection preserves f64 bits, including
negation of positive zero. Lists stop on the first bad value. Records
keep field errors in source order. The caller publishes no value if
any error was reported. A short loan discards the entire candidate.
The adapter still obtains tagged-enum field rows and type displays
from their assigned providers in Rust. Plan value construction in
Rust is limited to materializing the K result.

[observed] A bare slot-writer call first gave "use an explicit return,
binding or assignment". The production code now consumes its result.
The first Wasm replay gave a Lean cutpoint failure at ct_ph_case.
Separating the error loop into its own function with an explicit count
fixed that failure. All 119 vectors passed in 26 tests per arm and
Wasm. The scratch overlay passed the original 285 active tests.

[observed] [Paired samples](oracle/bench-nine.txt) give +324.32%
[+317.36, +342.15] against the Rust placeholder batch, repeat −0.06%
[−0.28, +1.14]. Requested bytes rose from 2,703 in 61 allocations to
27,400 in 151. The integrated checker measured +36.92% [+35.32, +44.33]
with repeat −0.57% [−1.58, +5.83]. Allocations rose from 1,732 for
166,300 bytes to 2,039 for 211,012 bytes.

[inferred] Copying the declaration graph and retrying with fresh
scratch loans are likely expensive. Reuse the generation's existing
declarations and size the stacks separately during the optimization
pass. The current experiment retains the whole conversion cost.

## Record measurement plan

Use the Rust records test's own wide_record_source function. Compare
a 128-field declaration, reverse-order construction, reverse-order
postfix update and member read. Include the cost of publishing and
dropping all check results. Measure a second section using the same
128 field names and a borrowed position and type query on an already
prepared index. Compare the full result of each query. Measure the
32-slot action checker as an integration control. Run three warmups,
21 rotating triples of the shipping optimized binary, its repeat and
the overlay. Sample one independent allocation trace for each. Keep
all materialization costs in the timed overlay arm.

## Further mutation results

[observed] The full nine-file replay now checks 1,473 vectors in 185
tests on native, ASan/UBSan, Pilot and Wasm. It refuses 113 directed
mutations. The separate audit added cases for shadow ordering, both
bounds of a borrowed range, invalid UTF-8, short error buffers, a failed
zero-stack expansion, mixed-case ambiguity, both transposition tests
and the 64-byte edit limit. Additional spelling and ordering vectors
come from the Rust oracle.

[observed] The first native audit stalled in two seeded changes. The
shadow binary search changed lo<hi to lo<=hi. The placeholder walk
changed next==0 to next!=0. I stopped those two audit attempts by
PID. For the remaining files the audit now replays each changed copy
under Wasm with eight seconds allowed for execution after compilation.
The unmutated three-arm check and all hand-seeded mutations still run.
The nine-file audit seeded 360 changes. Two exceeded the Wasm budget
(one each in literals and placeholders), seven are equivalent and 351
were refused by the build or replay. This count excludes earlier runs.
Each equivalent change has a reason in mutation-survivors.tsv.

[observed] The route invariant fixes arrived at ff3c572c6. The
engine/stdlib Unicode provider and the four updated route sources
were copied unchanged. None of them is required by a lead call.
The vendored base files match snapshot 004 byte for byte. The earlier
ct_origin_space was replaced by base_whitespace at snapshot 003.

## Record candidates

[observed] The ten-file adapter passed 78 types tests in the
preflight, including the wide and nested work counters. The first
scratch integration attempt reused the variable pointing to the URL
tests, which produced E0432 for RECORD_FIELD_WORK in url. The two
original test blocks now have separate variables and byte comparisons.
The preflight also caught a missing module doc and E0433 on ct_ty.
Each adapter imports the shared transport from its real path. A first
oracle link failed to parse bitcode. Thin LTO matches the other
harvesters. The first Wasm replay failed certification at ct_rc_ctor.
Extracting the inner offset scan fixed the cutpoint. The first audit
correctly stopped on that unchanged build failure.

[observed] The [first run](oracle/bench-records-first.txt) gave
+37.33% [+36.22, +40.08] on construction and +28.71% [+26.44, +29.04]
on prepared probes. The small-shape branch now rebuilds on a same-size
edit because Rust scans the current names below the index threshold.
The checker validates every borrowed name range at the start of the
field walk. The [guarded run](oracle/bench-records-guarded.txt) gave
+41.30% [+37.90, +49.30] on construction. Warm probes were unresolved
at −0.18% [−0.38, +2.13]. The integrated check regressed by 37.50%
[+32.28, +41.25]. Both probe arms made zero allocation requests.

[inferred] The adapter that builds the complete declaration catalog
for every member read duplicates the prepared field index. Measure
the same three inputs again with the K member tag test followed by
the same field provider as record constructors. Keep the single-call
catalog interface for native K clients already holding that view.

## Record ownership and costs

[observed] K now chooses cache reuse, prepares the same position
index for member queries and field checking, selects record calls,
resolves conflicts by span, orders requests for child checks, and
writes field and nominal diagnostics. The driver supplies membership
in declarations and functions, typed payloads, external inference and
display, and the lock and Arc lifetime of each loan. K returns the
publication action. A conflicting use never replaces an earlier row.
The full K catalog remains an option for a caller with that projection
already available. No needed layout changed in shared.lsrk.

[observed] The [shared index samples](oracle/bench-lead.txt) use the same
21 rotating triples and 95% paired bootstrap as above. Positive values
mean more time. Shipping optimized Rust is the equivalent implementation
for these fixtures. The second Rust arm repeats it. The K arm includes
the Rust interface and every conversion. Each memory entry gives
allocator requests / bytes requested per batch in a separate run.

| Input | K change % [95% interval] | Rust repeat % [95% interval] | Rust memory | K adapter memory |
|---|---:|---:|---:|---:|
| URL admission, eight calls | +394.02 [386.72, 404.22] | +0.09 [−0.60, 1.51] | 6 / 55 | 24 / 411 |
| Frame, eight warm lookups at 64 names | +73.70 [58.60, 85.79] | +1.59 [−4.71, 5.18] | 0 / 0 | 0 / 0 |
| Diagnostics, 24 operations | +537.09 [495.44, 701.21] | −1.00 [−1.39, 0.95] | 78 / 7,798 | 395 / 57,242 |
| Literals, eight calls | +45.72 [42.23, 61.50] | −0.56 [−1.39, −0.08] | 30 / 1,044 | 8 / 2,501 |
| Shadows, eight calls | +306.47 [302.04, 308.39] | −0.14 [−0.91, 0.31] | 27 / 2,587 | 103 / 10,001 |
| Strings, eight calls | +395.95 [378.72, 411.44] | −0.66 [−2.39, 0.63] | 16 / 2,932 | 94 / 8,300 |
| Placeholders, five calls | +326.80 [314.73, 331.27] | −0.34 [−0.75, 0.27] | 61 / 2,703 | 151 / 27,400 |
| Integrated checker, 32 slots and 16 actions | +36.30 [19.07, 37.72] | +3.55 [−0.13, 21.05] | 1,732 / 166,300 | 2,039 / 211,060 |
| Wide record construction and update, 128 fields | +38.24 [26.40, 41.62] | −1.25 [−11.30, 0.69] | 1,505 / 118,052 | 1,550 / 156,318 |
| Field position and type, 128 hits and one miss | +2.04 [1.05, 4.69] | −0.22 [−0.92, 0.42] | 0 / 0 | 0 / 0 |

[observed] Frame setup took 65 requests and 4,412 bytes in Rust,
10 requests and 3,660 bytes in the adapter. Allocator traces omit
stack use and peak memory. The checker retains the rest of the crate
in Rust. The wide input times complete checks on a parsed fixture.
The repeated probes use an already prepared shape. The action control
varied substantially. Runs on this shared host cannot isolate the
effect of replacing the per-call catalog. The earlier probe interval
crossed zero and this one lies above it. No parity or adoption.

[inferred] The fixed word layouts permit checked slice calls on both
targets. Their cost in readability is most visible in ct_records_step,
where the progress and reply must stay synchronized across callbacks.
A generation-owned frame with typed local projections could remove
repeated conversion and validation. Profile the completed checker
separately, including packing, lock acquisition and child calls. Try
keeping validated arguments and diagnostics in the driver generation
and rerun all affected pairs with the same ownership and refusal tests.
Do not infer a kernel cost by subtracting adapter timings. No new
syntax change is proposed. The current native record import RFC and
the minimal examples in BLOCKERS.md cover the remaining limitations.

## Plan vocabulary handoff

[observed] At 95645d51d the schema runtime supplied the name lookup
used by the Plan compatibility ABI. The lead now uses the original
plan_schema_vocabulary and plan_schema_span functions in place of
the local scan. The NUL-delimited Stdlib names remain K input data.
The Rust oracle visits every entry in Stdlib::ALL. The lead also
copied the updated Plan hour and route API, projection and table
files unchanged. The scanner uses only plan_texts_lower from hour,
whose body did not change. Base 005 adds libm and TOML. Neither is
needed here. Syntax still lists ast/spelling.rs as untouched and no
callable argument description has landed.

[observed] The Plan lookup passed the 120 shadow vectors in 22 tests
per arm and Wasm. The directed suite refused 11 changes, including
selection by ordinal instead of by name. The first new random sample
exposed two untested ranges. The transport tests now make the
component and declaration kind individually too long for the data.
Rerunning the same sample refused both changes. Signed display of a
zero-extended line number remains equivalent.

## Final mutation audit

[observed] The [audit](oracle/mutation-audit.tsv) combines the last
40 changes per implementation, seed 1. Each of the 400 source lines
matched its current file. Builds or replays refused 391 changes.
Two exceeded the eight-second Wasm execution budget (placeholder
m9 and records m29). No assertion failure is claimed for those two.
Seven survived and are explained individually in
[mutation-survivors.tsv](mutation-survivors.tsv). Frame append can
rebuild the whole index and still return the same contents. The
semantic replay does not detect that extra work. The audit does not
establish a bound on all inputs. Run `./check.sh audit` to regenerate
the audit independently of the directed changes.

## Vocabulary measurements

[observed] The [post-merge samples](oracle/bench-vocabulary.txt)
cover the same ten workloads after adopting Plan's spelling lookup.
The medians below are nanoseconds per call or batch, followed by the
median paired percentage changes and their bootstrap 95% intervals.
The interval calculation uses ratios within each triple. The raw
medians need not give that ratio. All allocator counts and bytes match
the preceding table, including frame setup.

| Workload | Rust ns | K adapter ns | K change % [95% interval] | Rust repeat % [95% interval] |
|---|---:|---:|---:|---:|
| mixed-url-admission | 26.0 | 128.8 | +397.40 [+391.85, +420.37] | −0.15 [−0.32, −0.02] |
| frame-find-64 | 11.5 | 19.2 | +65.93 [+61.32, +67.86] | +1.83 [−1.45, +3.61] |
| diagnostics-24 | 2,374.0 | 16,441.1 | +591.87 [+591.09, +594.05] | −0.18 [−0.38, +0.22] |
| literals-8 | 954.3 | 1,255.9 | +34.39 [+30.64, +51.53] | −0.54 [−0.94, −0.14] |
| shadows-8 | 1,202.8 | 5,603.8 | +373.28 [+344.57, +389.99] | −1.02 [−3.07, +1.38] |
| strings-8 | 915.4 | 4,768.6 | +420.09 [+416.72, +434.40] | −0.77 [−1.40, +0.04] |
| placeholders-5 | 1,562.5 | 6,669.3 | +328.02 [+318.61, +333.52] | −0.47 [−1.20, +0.17] |
| checker-actions-32 | 35,171.2 | 49,895.8 | +41.08 [+40.21, +42.21] | +0.01 [−0.38, +0.55] |
| wide-128 | 57,354.2 | 80,846.3 | +40.18 [+39.18, +41.83] | −0.37 [−0.94, +0.04] |
| field-129 | 6,936.2 | 7,214.8 | +4.26 [+3.03, +4.89] | −0.24 [−0.54, +0.02] |

[observed] The checker took 41.08% longer and requested 44,760
additional bytes per call. The adapter lost on all ten inputs.
The earlier apparent tie for a prepared probe did not persist.
Both probe arms remained allocation-free in the measured trace.
No evidence supports switching to K at this boundary.

[inferred] The shadow batch has a larger regression than before.
Plan compares each candidate until it finds a match. The former
local loop first compared lengths. Cold projections and host noise
also differ between runs. These are separate comparisons against
Rust, with no paired isolating measurement between the K versions.
Keep the shared implementation, profile the complete subsystem, then
test whether a length check in the common provider helps while preserving
the exact name order and duplicate policy. No language change requested.

## Syntax and base handoff

[observed] At d45a2a5d3 syntax supplied cs_argument, cs_is_method,
cs_tree_case_eq and cs_one_spelling_edit. The local method list,
message writer and edit classifier are gone. oracle/pieces.py selects
the upstream declarations with their dependencies. The first combined
file failed with `mixed indentation`. The join now normalizes leading
pairs of spaces to tabs in scratch. All 47 vendored K files compare
byte for byte with the corresponding providers.

[observed] The generic argument can exceed the fixed message probe.
For sizing, K renders the generic label with an empty name and adds the
borrowed name length. All method names come from a finite roster. K
invokes syntax again for the actual output, only after the entire
message fits. For translations the argument rows hold keys interleaved
with text. The syntax cs_suggestion entry point needs a contiguous
block and exclusive ends. K instead passes the existing key ranges
directly to syntax's two comparison functions. The table owner still
orders the two passes and rejects ambiguity among unique keys.

[observed] Base 005 changed the Unicode tables. All 1,112,064 valid
scalar values matched rustc 1.100.1 char::is_whitespace through the
native K ABI, including 25 members. No platform libm call is used.
The runner obtains reference rlibs and search directories exclusively
from Cargo compiler-artifact messages. A separate scratch group
confirmed that duplicate paths, the wrong group and incorrect line
counts are rejected before joining. The complete inventory remains
at the root. Each writer lists only its own paths for evidence.

[observed] The new mutation samples exposed missing literal tests
for a generic name longer than 64 bytes, invalid UTF-8, malformed
forms, and the private whole-number classifier. The added tests cover
both zeros, a subnormal, values near 1 and 2^52, the largest finite
number, infinity and a NaN. An initial retest still accepted removal
of the check for exponents below 1023. A power of two below one has
no fraction bits and exposed the fault. Adding exactly 0.5 rejected
it. The final literal and URL samples refused all 40 changes each.
The new strings sample left one equivalent change. Equal argument
names fail before the sort. These samples replace earlier samples
for the same files. An earlier literal mutation timed out in a
different sample and the old measurement remains in the log.

## Syntax measurements

[observed] The [last run](oracle/bench-syntax.txt) repeats all ten
workloads with syntax and base 005. Each row gives median nanoseconds
per call or batch and the paired percentage changes with 95% intervals.
All allocation traces match the [record measurements](#record-ownership-and-costs).
The probe batch has 129 lookups. The action workload checks 32 slots
and 16 actions.

| Workload | Rust ns | K adapter ns | K change % [95% interval] | Rust repeat % [95% interval] |
|---|---:|---:|---:|---:|
| mixed-url-admission | 26.0 | 133.9 | +419.31 [+410.69, +434.17] | −0.07 [−0.42, +0.20] |
| frame-find-64 | 12.2 | 19.2 | +58.11 [+55.65, +63.03] | +0.01 [−4.58, +3.31] |
| diagnostics-24 | 2,394.9 | 18,984.4 | +690.36 [+610.05, +778.00] | +0.82 [−0.35, +2.35] |
| literals-8 | 946.0 | 1,393.5 | +52.32 [+39.51, +76.69] | +0.48 [−0.29, +0.92] |
| shadows-8 | 1,138.4 | 5,345.1 | +356.85 [+351.84, +362.27] | −0.15 [−0.66, +0.48] |
| strings-8 | 863.0 | 4,836.6 | +431.54 [+419.34, +458.57] | −0.53 [−1.21, +0.72] |
| placeholders-5 | 1,791.0 | 7,311.5 | +310.51 [+305.27, +319.58] | −1.13 [−2.22, +0.31] |
| checker-actions-32 | 46,742.2 | 65,665.4 | +40.46 [+35.28, +41.68] | −1.39 [−7.02, +3.03] |
| wide-128 | 60,084.6 | 83,102.9 | +38.15 [+37.41, +39.71] | −0.44 [−0.54, +0.47] |
| field-129 | 7,058.6 | 12,063.8 | +7.24 [−2.37, +56.32] | −6.93 [−31.83, +0.99] |

[observed] Nine intervals show regressions. Warm field probes remain
unresolved and the Rust repeat also shows high variability. Neither
arm allocated on the probe batch. The integrated checker added 307
allocator requests and 44,760 requested bytes. Concurrent checks
on this shared machine limit precision. Do not attribute run-to-run
differences to a particular helper.

[inferred] Sharing syntax eliminated two private implementations
without widening the native ABI. The explicit argument sizing pass
and the scattered name ranges are the remaining friction here.
Measure generation-owned contiguous names and scratch reuse in the
integrated optimization pass. Keep K unchanged for now. This work
adds no language proposal and grants no review or adoption.

## Clean replay

[observed] The d45a2a5d3 integration with the syntax changes passed
1,715 vectors in 232 tests on each of the three native arms and in
Wasm. The 137 directed changes all failed tests. The unmodified
suites passed 78 types, two analyze and 205 lower tests with three
existing ignores. The standalone build also ran with no Rust tree
or existing cache supplied. This is a macOS arm64 result. The
independent cross-platform audit remains open.

## Joined algebra and lead modules at compiler update 3

The schema test now calls a provider with each record by value,
returns the record and checks its fields in a consumer. Both ends
explicitly import each record. All 40 tests passed on optimized
native, sanitized native, Pilot and Wasm. A single linked archive
of both groups ran 78 types, two analyzer and 205 lower tests.
The three ignored lower tests also appeared in the Rust baseline.
We compare the names and outcomes from the same host on each run.

The first suppression experiment missed five bindings. Querying a
large frame still returned the right position through a scan. Read
the published index state in both scratch builds. Use a string zero,
an action that shadows sortBy and a missing update site to distinguish
the other zero-filled answers. With these observations all 41 skipped
lead bindings changed the comparison. The algebra group separately
detected all 26. Early return can cause a refusal or abort, so the
check compares the normal result with the reference first.

One million generated cases per operation agreed for URL admission,
origin normalization, scheme order, pattern, JS helper, styles,
digits, currency and edit distance. A separate million malformed byte
arrays per operation returned the expected transport error and left
output bytes untouched. The full generator is committed. The Rust
methods take valid strings, so malformed bytes are private API probes.
Numeric diagnostics and long strings affect the cost independently
of the fixed-vector set. The generated cases are correctness trials.
See [algebra research](algebra/research.md) for the group baseline.

## Performance on compiler update 3

The [lead rerun](oracle/bench-update3.txt) showed regressions on all ten
workloads. The same checker with [both groups](oracle/bench-joined.txt)
took 54.33% longer than optimized Rust. The paired median bootstrap
interval was +52.59% to +56.40%. Repeating Rust changed the median by
−0.51%, interval −1.69% to −0.03%. Each sample contains 64 runs of a
32-slot component with 16 actions. Allocation calls per run went from
1,732 to 2,776 and requested bytes from 166,300 to 241,736.
The lead-only run cost 43.37% more time and requested 211,060 bytes.
These are separate comparisons against Rust under shared load.
Subtracting their medians cannot isolate the cost of algebra.
A future profile should separate type projection, temporary buffers,
index creation, mutex costs and K work inside the joined checker.
Shipping Rust stays.

## Lead, algebra and events together

[observed] The three-group [checker run](oracle/bench-joined-events.txt)
on 2f0700f0 took 68.79% longer than shipping Rust (95% paired interval
+66.08% to +86.55%). The Rust control moved −1.08% (−2.23% to +5.58%).
The joined checker requested 262,509 bytes across 2,836 allocations.
Rust requested 166,300 bytes across 1,732. Both use the same 16 actions
and 32 slots. See [events](events/research.md) for the isolated handler
and group results. The regression includes adapter work. It cannot
identify the marginal cost of adding events. Keep Rust.

## Shared base refresh

Six K files under vendor/base directories now use snapshot 006.
The primary text and fields providers were already identical.
The single number change exchanges the operands of an equality
after the exponent sign. The older nested text copies in num,
engine/stdlib and route are outside the current joined graph. A
scratch copy with one additional newline failed digest verification.
The next clean root replay regenerates checks with these inputs.

## Four groups with routes

The [joined checker](oracle/bench-joined-routes.txt) took 73.68%
longer (95% interval +56.23% to +79.36%). The control changed
−0.53% (−4.66% to +3.19%). Each call requested 263,561 bytes in
2,842 allocations against 166,300 in 1,732. The action fixture
contains no routes. The [route study](routes/research.md) adds
a sixteen-route file and exposes the cost of rebuilding route
storage around each lookup. Both joined targets approved 4,083
sites and retained 2,643 runtime checks. Keep Rust.

## Five groups with collections

The [joined samples](oracle/bench-joined-collections.txt) used
9d7587d8 and optimized shipping Rust. The joined checker on a
virtualized list with a named add took 95.37% longer (95% paired
interval +86.41% to +100.60%). Four calls requested 409,860 bytes
in 4,492 allocations against 190,452 in 2,540 for Rust. The
32-state checker took 67.19% longer (+54.23% to +70.53%). Requests
rose from 166,300 to 270,753 bytes per check. The group-only
collection fixture regressed 41.66% with the same application.
This does not isolate the cost of any single provider. Retain the
full baselines for the integrated profiling pass. Rust stays in use.

## Six groups with static data

The [joined run](oracle/bench-joined-data.txt) on 9d7587d8 approved
5,004 sites on each target and retained 3,749 runtime checks. The
Wasm exports matched 14,079 Rust observations across five groups.
The first [data study](data/research.md) measures standalone declarations
and a stock checker with only static data replaced. The joined checker
adds every active adapter. Both compare with shipping Rust.

| Checker input | Median change | 95% paired interval | Rust bytes / calls to allocate | Joined bytes / calls to allocate |
|---|---:|---:|---:|---:|
| 32 slots, 16 actions | +69.55% | +63.58 to +73.49% | 166300 / 1732 | 270753 / 2862 |
| Collection and named add | +84.80% | +80.84 to +98.70% | 47613 / 635 | 102465 / 1123 |
| JSON numbers | +175.08% | +162.22 to +211.08% | 35986 / 557 | 134192 / 1792 |
| Inline numbers | +180.91% | +179.18 to +195.73% | 33820 / 522 | 136648 / 1800 |

All costs are per check. All four controls had median changes under
0.5% in magnitude. The two data workloads exercise type resolution,
formatting and a small component. The gap between the stand-alone
and joined results does not identify a cause. In particular the
checker builds the rest of the file too. Profile the full graph,
including construction of type projections and allocations for empty
tables, before changing any representation. Keep shipping Rust.

## Seven groups through checks

[Joined samples](oracle/bench-joined-checks.txt) use the same file
for shipping Rust and all seven groups on 9d7587d8. The build
approved 5,841 sites on native and Wasm with 4,495 retained checks.
All 19,121 direct Wasm comparisons passed. The first workload has
32 slots and 16 actions. The last has 16 MIDI sends and 32 text
children. Time and requested memory are per check. Intervals are
for the median paired change across 21 batches.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| checker | 47,176.4 | 80,860.7 | +76.71% | +66.08 to +126.48% | 166,300 / 1,732 | 274,765 / 2,888 |
| checker-collections | 19,248.7 | 37,210.3 | +93.28% | +89.73 to +96.79% | 47,613 / 635 | 111,968 / 1,208 |
| checker-json | 16,530.6 | 44,028.6 | +179.00% | +168.78 to +194.29% | 35,986 / 557 | 137,940 / 1,816 |
| checker-inline | 15,067.7 | 43,479.2 | +193.33% | +182.86 to +209.57% | 33,820 / 522 | 140,396 / 1,824 |
| checker-commands | 34,144.5 | 93,156.2 | +175.31% | +171.94 to +239.07% | 101,540 / 1,200 | 338,479 / 3,182 |

The largest median control shift was +1.66%. Several batches show
large pauses. All paired intervals exclude parity. On the command
file the combined adapter allocates 3,182 times per call against
1,568 for [checks in isolation](checks/research.md). Measure the
share attributable to each provider when profiling the integrated
system. Keep Rust in use.

## Eight groups through calls

The [joined run](oracle/bench-joined-calls.txt) compared the same
parsed inputs with shipping Rust and all eight groups on compiler
9d7587d8. Both target builds approved 6,303 sites and retained
5,164 checks. The seven group-specific Wasm tables contributed
26,751 comparisons. The per-check costs and paired intervals use
the [calls methodology](calls/research.md#comparison-design).

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| checker | 47,979.2 | 110,855.5 | +134.79% | +104.90 to +159.36% | 166,300 / 1,732 | 512,885 / 4,651 |
| checker-collections | 18,901.7 | 38,614.6 | +108.56% | +103.86 to +112.93% | 47,613 / 635 | 128,912 / 1,328 |
| checker-json | 17,043.6 | 47,696.0 | +189.32% | +174.34 to +299.72% | 35,986 / 557 | 150,376 / 1,891 |
| checker-inline | 15,315.8 | 44,977.9 | +192.20% | +187.40 to +201.00% | 33,820 / 522 | 152,832 / 1,899 |
| checker-commands | 39,526.0 | 151,332.0 | +229.68% | +226.01 to +291.92% | 101,540 / 1,200 | 420,455 / 3,739 |
| checker-calls | 63,776.0 | 198,653.6 | +214.48% | +183.30 to +251.17% | 118,420 / 1,488 | 566,679 / 5,038 |

The largest median shift of the Rust control was −1.23%. The
calls workload had a wide control interval from −33.22% to
+11.30%. The K interval was entirely slower, with 5,038 allocations
per check against 1,488. Retain Rust. Attribute costs to expression
projection, repeated workspace setup, declaration lookup and
diagnostic construction when profiling the whole checker.

## Eight groups on compiler update 5

[Repeated joined measurements](oracle/bench-joined-calls-update5.txt)
use 91ed8193 and the matching Lean checker. Both native and Wasm
approved 6,305 sites and retained 5,162 runtime checks. The earlier
build of the same graph approved two fewer sites. All 26,751 direct
Wasm comparisons passed. The batch design and workload order are
unchanged. Each row reports per-check memory and elapsed time.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| checker | 48,359.4 | 130,606.8 | +142.13% | +135.55 to +166.23% | 166,300 / 1,732 | 512,885 / 4,651 |
| checker-collections | 19,002.6 | 39,333.3 | +112.80% | +103.03 to +124.83% | 47,613 / 635 | 128,912 / 1,328 |
| checker-json | 16,836.6 | 46,386.1 | +177.03% | +173.30 to +196.66% | 35,986 / 557 | 150,376 / 1,891 |
| checker-inline | 15,387.4 | 44,399.1 | +197.54% | +188.66 to +209.37% | 33,820 / 522 | 152,832 / 1,899 |
| checker-commands | 34,666.0 | 114,403.0 | +236.50% | +226.92 to +337.71% | 101,540 / 1,200 | 420,455 / 3,739 |
| checker-calls | 41,187.5 | 130,954.4 | +217.91% | +213.37 to +226.15% | 118,420 / 1,488 | 566,679 / 5,038 |

The largest absolute median shift between the two Rust controls
was 1.66%. The call fixture took 217.91% longer in the joined
build. Its [isolated repeat](calls/research.md#compiler-update-5)
took 77.48% longer. Allocation counts were unchanged in both
repeats. All six joined intervals exclude parity. Keep shipping
Rust and profile the full checker once the remaining groups land.

### Isolated controls on compiler update 5

The [31 paired repeats](measurements-update5.md) cover the seven
groups preceding calls. K took longer on 30 workloads with intervals
entirely above zero. The remaining interval for checker-actions-32
crosses zero, from −0.84% to +3.11%. This leaves parity unresolved.
Keep Rust for all seven groups.

## Nine groups through patterns

The [joined samples and allocation traces](oracle/bench-joined-patterns.txt)
use the same compiler, controls, paired analysis and allocation meter
as [the isolated measurements](patterns/research.md). Each workload
runs 64 public checks per timed batch. The provider example has 16
uses of the same child and a single injected boolean. The joined library
passed 31,759 direct Wasm observations before timing.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| checker | 46,512.4 | 117,718.1 | +149.54% | +140.96 to +232.60% | 166,300 / 1,732 | 518,561 / 4,686 |
| checker-collections | 20,330.1 | 44,249.3 | +120.81% | +112.61 to +171.80% | 47,613 / 635 | 132,476 / 1,366 |
| checker-json | 13,666.0 | 39,915.4 | +192.93% | +178.92 to +203.63% | 35,986 / 557 | 152,052 / 1,905 |
| checker-inline | 12,967.5 | 40,957.7 | +210.17% | +194.52 to +223.19% | 33,820 / 522 | 154,508 / 1,913 |
| checker-commands | 33,707.7 | 106,260.4 | +256.07% | +220.58 to +264.60% | 101,540 / 1,200 | 428,315 / 3,770 |
| checker-calls | 42,058.6 | 143,940.1 | +228.55% | +218.98 to +292.34% | 118,420 / 1,488 | 574,539 / 5,069 |
| checker-patterns | 26,796.9 | 44,300.8 | +63.87% | +54.89 to +74.24% | 101,231 / 878 | 205,552 / 1,721 |

The largest absolute median shift between the two Rust controls
was 1.82%. The public provider workload took 63.87% longer with
the joined adapters, compared with 11.69% longer in isolation.
It requested 205,552 bytes per check in the joined build and
121,807 in isolation. The prior groups also affect this path.
All seven intervals exclude parity. Keep shipping Rust and retain
these baselines for a separate integrated profile.

## Ten groups through components

[observed] The public comparison uses the same parser, file, calls
and allocation meter as [the isolated section](components/research.md).
Both builds use compiler 91ed8193 for K and rustc 1.100.1 for Rust.
The [raw samples](oracle/bench-joined-components.txt) cover all
eight public workloads. The joined Wasm replay before these timings
included 39,894 observations, of which 8,135 exercise components.
The additional bounded-list cases came later. Production sources
and the timed inputs are unchanged.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| checker | 47,856.8 | 181,903.7 | +234.06% | +191.22 to +321.19% | 166,300 / 1,732 | 629,313 / 5,182 |
| checker-collections | 19,221.4 | 43,839.2 | +127.73% | +122.43 to +160.15% | 47,613 / 635 | 149,241 / 1,484 |
| checker-json | 17,060.5 | 47,891.3 | +180.76% | +178.03 to +181.40% | 35,986 / 557 | 159,848 / 1,953 |
| checker-inline | 15,282.5 | 45,469.4 | +199.28% | +196.89 to +215.32% | 33,820 / 522 | 162,304 / 1,961 |
| checker-commands | 35,420.6 | 150,440.1 | +280.15% | +260.94 to +324.73% | 101,540 / 1,200 | 507,413 / 4,402 |
| checker-calls | 43,960.9 | 183,543.6 | +289.50% | +260.42 to +314.03% | 118,420 / 1,488 | 653,637 / 5,701 |
| checker-patterns | 25,349.6 | 50,071.6 | +97.54% | +95.78 to +103.08% | 101,231 / 878 | 263,620 / 2,190 |
| checker-components | 22,321.0 | 41,766.3 | +82.43% | +77.53 to +94.75% | 57,902 / 751 | 169,003 / 1,426 |

The largest absolute median shift in the duplicate Rust control
was 1.70%. In the joined build the reverse-declared chain took
82.43% longer and requested 169,003 bytes, compared with 57,902
for Rust. The 46.93% isolated gap had a much wider interval.
The absolute Rust medians across those separate runs differ
substantially. Subtracting the two relative estimates would give
an unreliable estimate of the other groups' cost. Every interval
in the joined comparison favors Rust.

[inferred] Repeated scratch allocation and projection are candidates
for the separate profile, especially on the calls workload. Keep
both refusal-heavy and ordinary inputs in that pass. Reuse buffers
only after every borrower releases them. Repeat both integrated
and private comparisons before any adoption decision.

## Remaining workload definitions

[proposed] For holes, measure diagnostic formatting and parsing on
a structured hole with action signatures, commas in nested types,
Unicode and several candidates. Also measure candidate filtering
with shadowing and a public check on a file with holes. Compare the
whole ordered result outside timing and consume the complete result
during timing. For the driver, use an expression tree, a publication
with several actions and an early refusal. Compare the public driver
with the original source, then repeat with all K groups linked.
Keep runtime parsing of program source outside the checker timings.

Retain the timing rule used above for both groups. Rotate two stock
arms and the adapter. Discard three warmups and use 21 paired samples
with the median of the within-pair percentage changes. Report the
fixed-seed percentile bootstrap interval and separate allocation
counts. A win must persist beyond control noise and have an upper
interval endpoint below zero. Anything inconclusive keeps the Rust
path. No overall replacement while any primary input regresses.

## Refinement transfer and publication

[observed] The isolated success and refusal comparisons slow down
after moving the environment, declaration index and shadow set
to K. See [the experiment](facts/research.md) for inference rules,
the two sub-RFCs and paired results. An omitted publication changes
the next lookup. Keeping only the final diagnostic as a vector would
miss changes to the sequence fact and the signed zero in a bound.
Private and generated checks now compare those effects.

The [first eleven-group sample](oracle/bench-joined-facts-before-index.txt)
already uses a K visitor and environment. Its declaration index and
local names still live in Rust. It measures nine public checker inputs
on the same archive. The paired intervals on the commands and calls
workloads are wide and the Rust controls themselves move. Use the
repeat below for the changed code. These observations do not establish
a causal cost per group.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| checker | 46,283.2 | 120,000.0 | +157.90% | +156.91 to +159.40% | 166,300 / 1,732 | 629,313 / 5,182 |
| checker-collections | 18,768.2 | 43,414.1 | +130.23% | +127.92 to +145.48% | 47,613 / 635 | 149,241 / 1,484 |
| checker-json | 16,863.3 | 46,578.1 | +178.65% | +176.52 to +180.98% | 35,986 / 557 | 159,848 / 1,953 |
| checker-inline | 15,619.1 | 46,388.7 | +197.38% | +192.81 to +199.93% | 33,820 / 522 | 162,304 / 1,961 |
| checker-commands | 35,906.9 | 128,313.1 | +265.19% | +259.31 to +422.12% | 101,540 / 1,200 | 507,413 / 4,402 |
| checker-calls | 41,373.7 | 146,707.0 | +254.14% | +251.58 to +317.86% | 118,420 / 1,488 | 653,637 / 5,701 |
| checker-patterns | 29,990.9 | 61,501.3 | +96.73% | +80.16 to +130.97% | 101,231 / 878 | 263,620 / 2,190 |
| checker-components | 21,412.8 | 37,809.9 | +79.65% | +56.48 to +92.22% | 57,902 / 751 | 169,003 / 1,426 |
| checker-facts | 24,916.7 | 63,350.9 | +155.73% | +153.00 to +163.49% | 66,742 / 909 | 249,356 / 2,420 |

### Repeat with the declaration index and shadow set in K

[observed] On the [repeat](oracle/bench-joined-facts.txt) the
whole checker agrees with the Rust reference on both accepted
programs and all sixteen refusals from the CLI corpus. The joined
native and Wasm builds each approved 7,576 sites with 6,805 residual
checks. All 46,779 direct Wasm observations matched. The two
controls moved −0.63% and −0.84%. Measurements use the paired
method above. Time includes constructing and dropping the result.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| checker | 46,896.5 | 124,692.0 | +162.56% | +158.35 to +441.87% | 166,300 / 1,732 | 629,313 / 5,182 |
| checker-facts | 24,804.0 | 67,427.1 | +165.97% | +163.29 to +250.26% | 66,742 / 909 | 251,401 / 2,548 |

Some individual arms took much longer than their neighbors. The
high ends of both intervals are correspondingly uncertain. Both low
ends remain positive. The increase from 909 to 2,548 allocations
on the refinements input gives a concrete starting point for a
separate integrated profile. Keep shipping Rust.

## Typed holes and verification

The [group study](holes/research.md) reports the four preselected
workloads, memory counts, uncertainty and proposed changes for
exclusive prefixes and loop proof diagnostics. Scope selection
improved by 17.61%. Formatting regressed by 8.62% and parsing by
153.22%. The isolated public checker took 25.09% longer.

The [joined comparison](oracle/bench-joined-holes.txt) uses the
same rotating triples against the Cargo release with twelve groups
in the adapter. The checker control has 32 states and 16 actions.
The holes case has three distinct reported spans. The direct Wasm
library matched 49,604 observations and the public refinement
comparison accepted two programs and rejected sixteen.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| checker | 61,556.0 | 163,401.7 | +173.25% | +139.02 to +220.64% | 166,300 / 1,732 | 631,049 / 5,194 |
| checker-holes | 22,228.5 | 64,196.6 | +188.80% | +173.90 to +234.89% | 47,466 / 777 | 200,909 / 2,194 |

The duplicate Rust arms moved −12.11% and −0.57%. This shared-host
run has substantial variation, particularly for actions. Both paired
intervals still exclude parity. The integrated holes path requested
over four times as many bytes as Rust. Profile after the driver lands,
then repeat affected comparisons. Retain shipping Rust.

## Shared type payloads on compiler 335a4d45

The first consumer is the ordered surface-argument store. One module
owns the byte range for each key and another reads it into typed
rows. The decoder tracks unfinished children and enum names without
using the host stack. Native and Wasm exercise exactly fitting loans,
a nonzero starting offset, malformed arities and a short destination.
A disputed key no longer exposes even the first observed vector.

The typed row fits the sibling interface. Length checks in `requires`
cover the two input bounds without pointer arithmetic. K can pass a
record to a sibling, but a public Rust method must borrow a slice of
Rust enums for the lifetime of the component. The adapter constructs
that slice on its first read. K retains no Rust address. The projection
has a separate cost for transient row storage and enum reconstruction.

[Twenty-one rotating triples](oracle/bench-type-rows.txt) measured
the existing diagnostics workload with the joined library, 128 batches
per sample and 24 submissions per batch. Each batch exercises repeated
sites, one conflict, duplicates and the hole exception. The stock
private Rust modules are also the shipping implementations. The
median batch took 2,405 ns in Rust and 17,468 ns through K. The
median paired increase was 629.83% with a bootstrap 95% interval
from 622.48% to 635.02%. The identical Rust control moved −0.32%
with an interval from −0.78% to +1.22%. A separate allocation run
reported 78 allocations and 7,798 requested bytes in Rust versus
440 and 60,602 through K. These counts measure allocation traffic.
They give no peak resident memory estimate.

The existing adapter repacks every prior diagnostic on each append.
The measurement mixes that work with surface lookup and cannot
assign the whole difference to the decoder. Profile the joined
checker after moving the error store. Compare identical outcomes
including drop cost before considering adoption. Keep Rust.

### Sub-RFC for borrowed result views

Measure an interop view of a caller-owned initialized prefix with a
statically checked lifetime ending at the next edit. A K reader would
return its written row range, and a generated host view would borrow
that range without copying it. Validate range bounds, stale views,
short loans and nested action arities on both targets. A host API
requiring a native enum still pays for conversion. Reject the change
if it only moves the allocation to a different boundary or requires
unchecked host references. Measure this separately from improvements
to the existing adapter. The lane brief excludes reviewers, leaving
the Astra 6.3, Fable and Neon seats open.

## File-scoped results for lower and CLI

The consumer needs an identity for a syntax occurrence even when
two expansions have the same span. A second complication is a local
name that resolves differently after entering a child scope. The
[reader test](shared/test_handoff.lsrk) carries both IDs through
the memo and checked expression. It uses the inferred ID to compare
an entity with the target field. A lookup with no entry and a failed
inference require different answers. A failed entry prevents the
lowerer from retrying a failed subtree.

The recorder appends once on entry, fills a reserved slot on return
and closes open failures on the outer return. Reading every slot in
order takes linear time. Repeated searches by occurrence can take
quadratic time. Interning and checked expression insertion also scan
the prefix. A future measurement should vary fanout and depth while
holding the answered queries and failure sequence constant. Include
the cost of a reusable index, the spelling table and the retained
edge arrays. Compare the same visit order in optimized Rust, then
include expansion and publication in the shipping check. A sibling
test alone supplies no integrated timing evidence for these readers.

### Sub-RFC for generation checks on borrowed IDs

Today a `u32` slot remains well formed after a different file
reuses the same number. Passing the generation checks the store,
but cannot distinguish a single number copied from an old store.
Try a type parameter bound to the owner's loan for IDs returned
from a lookup. Reject a read against an unrelated owner even when
the layouts are identical. Keep explicit generation and range checks
at FFI and on persisted inputs. Test two simultaneous files, a
release followed by reuse, and growth with an unchanged prefix.
Compare generated code size, dynamic checks, peak space and paired
lookup costs against today's checked IDs. A design that admits a
stale reference or requires allocating each ID separately fails.
No reviewer was contacted under the lane brief. Astra 6.3, Fable
and Neon remain open.

## Driver scope on 335a4d45

Run `cd driver && ./check.sh bench`. The adapted crate replaces
scope and stack operations and keeps the stock frame. The driver
run excludes the new lead frame and sink. The shipping implementation
also serves as equivalent Rust here. Both implementations construct
the same branch, share the component frame, record an outer and
inner write, enter an action, push an each and an empty region,
read the row and prop, miss a lookup, pop and release the branch.
The harness compares seven observations on 1,024 inputs before
timing. The second workload checks a parsed component with 32
state slots and 16 actions.

[Paired samples](driver/oracle/bench-driver.txt) rotate Rust, Rust
control and the K adapter. Each arm runs 1,024 branches or 64
checks. After three warmup rounds the runner bootstraps the 21
paired ratios 10,000 times. The interval covers the median paired
change. Separate allocation counts include requested bytes for
the whole call. They do not measure peak residency.

| Workload | Rust ns | K ns | Paired change | 95% interval | Rust allocations / bytes | K allocations / bytes |
|---|---:|---:|---:|---:|---:|---:|
| Branch | 255.29 | 673.01 | +159.75% | +142.83% to +169.87% | 15 / 992 | 34 / 3,564 |
| Component check | 46,642.58 | 49,163.41 | +5.25% | +4.53% to +6.63% | 1,732 / 166,300 | 1,764 / 167,452 |

The duplicate Rust arm shifted −0.06% (−0.48% to +0.40%) on
branches and −0.47% (−4.44% to +0.15%) on checks. The host
interrupted some individual rounds. Both paired estimates still
favor Rust. Keep Rust for both workloads.

The adapter builds fresh frame and write vectors for a lookup.
Measure what remains after using the lexical directory directly
and reusing an initialized scratch prefix. An isolated speedup
must also survive a full check, including edit and drop costs.
Use the same generated branch comparisons and refusal tests.
The sub-RFC on borrowed result views above addresses the cost of
holding these values across scope calls. No design panel met under
the lane's no-reviewer rule.

## Retaining frames and diagnostic stores

A cloned frame must retain the type it had before an edit to
another branch. The K binding now stores the byte offset of its
type. The adapter discards the borrowed projection when a branch
changes. A stale original binding would still pass a test that
asked only for the index, so the joined harness now substitutes
a different valid scalar after a successful K call. Both the
original and changed branches are compared with Rust. The generated
inputs include bounded lists, nested actions and entity carriers.

The old adapter rebuilt every diagnostic on each call. The new
store inserts one metadata row after the existing duplicate and
limit checks. Retain compacts in order. A split leaves a short-lived
suffix that the adapter publishes before the next edit. Hole sites
use binary search and a sorted prefix. Test fallback insertion,
a replacement at full capacity and each field of a span. The
payload pool retains old bytes until release. Measure workloads
with repeated edits as well as append-only runs. The risk is
excess retained memory even when per-call allocations decrease.

The catalog preserves the existing `CtTypes`, `CtShapes` and
`CtComponentTypes` layouts. The directory holds one generation
and one row per component. The three signature maps use ordered
spelling IDs. An action with no arguments must be distinguishable
from no action. The first source signature survives a second
runner-owned use. A normal replacement of equal arity reuses the
same range. A tagged enum keeps declaration order even when
variant spelling IDs are descending. Type unification remains a
separate operation. These interfaces still require a driver that
supplies the correct facts on the same document generation.

### Sub-RFC for record slots

A `Slice[CtComponentTypes]` can cross a call, but a caller using
a local fixed array must currently redeclare a flat row or use a
word slice. Experiment with fixed arrays of imported numeric records.
Require the same initialization and disjoint editing rules as
local records, including failure before a write out of range.
Compare the printed record declaration and generated field offsets
with today's catalog. Test an exactly full directory, a cloned
branch, a failed replacement and a malformed generation. Measure
copy cost and memory traffic separately, then include the full
component check. Reject an implementation that increases retained
capacity or weakens initialization checks. The review seats stay
open under the lane brief.

### Record slots after compiler update 7

The imported-array part of this proposal is now implemented.
A small caller imported `CtComponentTypes` from the frozen schema
and lent a `FixedArray[CtComponentTypes,2]` to a sibling with
`edit rows: Slice[CtComponentTypes]`. The sibling rejected index
two and wrote slots one and zero. A change to the source record
between writes left the first copy intact. Both targets approved
all four sites. This addresses short-lived scratch space. The
4,096-byte limit and function lifetime still leave the checker's
unbounded published directory in the caller's loan. The existing
layout remains stable. A fixed-size scratch result does not establish
throughput or allocation parity for the full checker.

## Update 7 paired measurements

`./check.sh bench` on `3214567e` produced these
[raw samples](oracle/bench-lead-update7.txt). The compiler binary
hash matched before and after. Rust 1.100.1 at the pinned Exact3
revision provided the stock implementation, also used as the
optimized reference. A second stock arm measures run-order noise.
The third arm includes the K adapter. Each row uses 21 paired
observations after warm-up, with rotating order. The reported
change is the median within-pair ratio minus one. Intervals use
10,000 bootstrap resamples of the paired ratios and seed 243.
The two time columns give separate medians in ns per named call
or batch. Allocation counts and requested bytes come from separate
traced runs. They do not measure retained or peak memory.

| Workload | Rust ns | K ns | Paired change | 95% interval | Rust allocations / bytes | K allocations / bytes |
|---|---:|---:|---:|---:|---:|---:|
| URL admission | 26.82 | 128.67 | +380.73% | +372.17% to +388.04% | 6 / 55 per eight | 24 / 411 per eight |
| Frame lookup | 11.23 | 19.07 | +71.29% | +69.01% to +88.66% | 0 / 0 | 0 / 0 |
| 24 diagnostics | 2,013.67 | 6,004.88 | +184.95% | +183.00% to +205.72% | 78 / 7,798 | 219 / 14,988 |
| Eight literals | 939.62 | 1,461.75 | +56.32% | +52.35% to +71.85% | 30 / 1,044 | 8 / 2,501 |
| Eight shadows | 1,140.95 | 5,564.78 | +383.32% | +375.07% to +391.77% | 27 / 2,587 | 103 / 10,001 |
| Eight strings | 1,005.20 | 5,307.30 | +424.09% | +413.25% to +442.67% | 16 / 2,932 | 94 / 8,300 |
| Five placeholders | 1,558.27 | 6,770.51 | +323.66% | +315.83% to +330.75% | 61 / 2,703 | 151 / 27,400 |
| 32-state, 16-action checker, ten lead replacements | 46,359.38 | 84,589.19 | +82.26% | +81.30% to +83.79% | 1,732 / 166,300 | 3,356 / 250,456 |
| Wide construction | 61,236.97 | 87,169.28 | +42.64% | +41.47% to +44.43% | 1,505 / 118,052 | 1,685 / 160,754 |
| 129 field probes | 6,697.91 | 6,328.12 | +7.12% | +4.45% to +18.73% | 0 / 0 | 0 / 0 |

Frame setup used 65 allocations and 4,412 bytes for Rust and 139
allocations and 5,708 bytes for K. The lookup benchmark probes
the prepared index. It excludes type materialization on a miss or
publication. The 24-diagnostic case includes surface updates and
reads. Measure hole lookup and replacement separately before
attributing this result to either store.

The duplicate Rust changes ranged from −1.33% to +0.14%. Shared
machine load displaced several individual samples. For field probes,
dividing the independent medians would even reverse the paired
conclusion. The paired result still favors Rust. None of the ten
workloads establishes parity. Keep shipping Rust. In a separate
optimization pass, profile copies of the encoded type forest,
allocation of short result buffers and first publication of borrowed
views. Repeat the same workloads and the integrated checker after
any change. Retain the mutated binding and cloned-frame checks.

### Joined checker across all thirteen groups

`./check.sh bench-joined holes` rebuilt the joined library from
source, replayed 50,570 Wasm results and compared the same optimized
Rust checker with all installed K groups. The refinement API
accepted two programs and refused 16. The compiler hashes before
and after [the run](oracle/bench-joined-update7.txt) match. The
paired bootstrap and arm rotation are as above. The checker
retains the Rust driver portions identified in driver/coverage.csv.

| Workload | Rust ns per call | K ns per call | Paired change | 95% interval | Rust allocations / bytes | K allocations / bytes |
|---|---:|---:|---:|---:|---:|---:|
| 32 states, 16 actions | 46,056.64 | 142,309.89 | +211.16% | +207.70% to +330.38% | 1,732 / 166,300 | 6,641 / 675,061 |
| Hole checking | 20,641.92 | 58,784.52 | +193.68% | +189.54% to +199.77% | 3,108 / 189,864 per four calls | 9,860 / 842,860 per four calls |

The duplicate Rust arm changed −0.84% (−2.62% to −0.28%) for
actions and −0.13% (−1.28% to +0.99%) for holes. Both K intervals
exclude parity. The magnitude is sensitive to interruptions.
Keep Rust. The lead-only and joined checks ran at different times
and include different sets of adapters. Subtracting their medians
would not identify one group's contribution. A separate profile
should attribute allocation volume to each publication and count
the number of repeated full-file and type projections before
changing either representation.

## Checked expressions, component scopes and advice

Three downstream owners need the same facts in one check. The CLI
needs purity and external-page tags for the expanded expression.
Lower needs a type under its active bindings. Analyze needs both
a declaration's original type and a display for the argument that
the author wrote. [The interface](EXPORTS.md) separates the stable
declaration from the result keyed by occurrence and frame. The
directory owns neither the expansion nor any Rust reference.

A numeric slot in the outer frame and a string parameter in the
inner frame share a spelling. The same name expression resolves
to two different types. Adding the performance clock succeeds in
the outer frame and fails in the inner one. A third, unseen site
stays absent. The real loop fixture also exercises a named record
constructor as the receiver of a field access. The record survives
as `ResultRow` even though its field and the action parameter both
display as `number`. The loop key and argument see the same item.

Flattening the view before checking lost the loop binding. Entering
a region before the key and walking the body with that region fixes
the order. Checking the literal identifier `x` in the test missed
both occurrences after hygienic renaming. Read the actual expanded
binder and compare the reference kind, index, frame and inferred
type on each use. An expression operand that binds additional
names still needs its contextual checker callback. Publishing
a check made in the parent frame would allow the wrong answer.
The view walker leaves such operands absent.

The zero-copy part is the read. The caller still projects the
syntax walk and supplies typed loans. K computes the flags and
chooses each declaration ID and lookup result. The joined checker
uses the existing K formatter. Declarative displays are retained
once per generation. A separate branch of the adapter reconstructs
a Rust frame while the rest of the checker needs its native types.
The extra allocations, repeated lookup scans and spelling copies
belong in the timed arm.

### Sub-RFC for named result buffers

A successful handler lookup writes five words. Its public order
is fixed, but the ABI cannot express their distinct roles. Permit
a returned borrowed view of a declared result record after a
successful edit to a caller-provided buffer. Retain the existing
length contract at entry, reject a second writer while a view is
live, and forbid the view from escaping the file generation. The
reader should be able to name the parameter type and frame fields
without loading unrelated words. Compare generated loads and
branches against the current five-word projection. Reject a design
that accepts stale views, aliases two active writers or allocates
a new result for every read. This is a proposal only.

The lane brief explicitly rules out reviewers and remote commands.
The Astra, Fable and Neon seats remain open. No panel verdict or
independent review is claimed.

### Checker continuations and operator inference

The syntax and declaration loans live in the adapter. A continuation
in K selects each service and consumes its reply before advancing.
The verification path retains sites and omits callers, an earlier
refusal rules out selective expansion, and a collection placement
failure releases the pending root while returning holes. A failed
reply to a different operation leaves the pending service intact.
The first two K tests cover 384 combinations of modes and replies
plus invalid operations, short loans and terminal reads.

For operator inference the context request precedes inference of
either operand. This keeps enum literal comparisons and unquoted
unary tokens in their original order. The next request uses the
two actual type tags. The equality service still checks opaque
IDs, held values and unification. Unknown arithmetic remains
unknown until the next fixpoint pass. Unknown comparisons produce
bool. K writes operand diagnostic bytes only after proving the
entire output fits. Every one of the 2,535 operator and tag triples
has a test, as do short buffers and the exact user-facing messages.

Both services currently cross a Rust ABI for each request. A
profile should separate time in the underlying checks from the
number of calls and the allocation traffic in each projection.
Fusion is worth testing only if it preserves refusal order,
independent hole collection and the provenance flags.

The [joined baseline](oracle/bench-producer-update7.txt) from
c39ad7fc89 includes thin LTO, a duplicate stock arm and a separate
allocation pass. Parsing is outside the publication workload.
Both arms return identical ordered spans, optional display strings,
purity and external call flags. Stock returns them directly. The
mixed path also builds a reusable directory and reads it back.
The latter cost matters for the first reader. This comparison
says nothing about the break-even point over repeated reads.
The 95% intervals for the stock controls include zero. The mixed
action and publication medians regressed by 350.88% and 221.86%.
The publication path requested 207,970 bytes against 44,230 for
stock. Those are cumulative requested bytes, not peak live memory.
Keep both Rust paths. A separate profiling pass should count the
directory rebuilds, type encodings and display allocations per
request before choosing an optimization.

### Type and declaration checks in the driver

A scalar cursor in [values.lsrk](shared/values.lsrk) counts borrowed
children still needed for one answer. Unknown under a wildcard
action is different from an unknown argument of a typed action.
For an incomplete source argument, one typed leaf permits a later
fixpoint pass. The traversal never has to flatten the tree. Rust
currently carries borrowed siblings across calls. The type fit
choice retains the original destination for a finite vocabulary
or a list maximum.

[declarations.lsrk](shared/declarations.lsrk) pairs a service number
with the next declaration position. The service for function
signatures finishes before any function body runs. A bad signature
later in the file can therefore beat a bad body at position zero.
The name index is a K frame over the original spelling bytes.
Actions keep their first component. Function names check reserved
records, data and then earlier declarations. The compiler builtin
test uses the existing K record roster. Resolved Rust shapes and
signature objects still live in the adapter.

[expressions.lsrk](shared/expressions.lsrk) uses the syntax document
variant order. Ordinary inference and the pointer-keyed ternary
recorder share subject checks and branch messages. Rust still owns
that pointer map and the recursion. [resolution.lsrk](shared/resolution.lsrk)
requests scope, static data, collection, window and status probes
only when needed. A hyphen suppresses the spelling service. Advice
for a non-record receiver checks the whole method name, including
case and length. The method-specific suggestion itself comes from
the syntax crate.

#### Proposal for the research LLP on borrowed traversal

A typed cursor over a borrowed range could represent each pending
argument without allocating an intermediate vector. Give it a
bounded child iterator and prohibit mutation of the parent until
that iterator is dropped. Lower a scalar match to the current tag
and payload, then keep the child cursor in K across nested reads.
Compare the generated checks and allocations with a hand-written
Rust iterator and with the scalar requests in this experiment.
Test wildcard and empty actions, nested unknowns, early refusal,
a second borrowed reader and reuse of the input after release.
A cursor that changes refusal order or can escape the owning file
would fail the proposal.

The [source signature workflow](shared/source_use.lsrk) consumes
the vendored Plan predicate and recognizes the account reader by
exact spelling. First-only sources ignore later arity differences.
Other uses unify left to right and commit only after the return
type agrees. A failed second parameter leaves an earlier unknown
parameter unchanged. The tests compare the entire stored signature
after every call, including the non-reader `exactSignOut`. The
adapter still owns the map of Rust Ty payloads. K uses the base
number module for decimal counts and argument positions.

### Full expression and source signature baseline

The [paired samples](oracle/bench-driver-update7.txt) include
the current declaration, source, name and operand services.
The 32-state, 16-action workload regressed 306.72% with a 95%
interval from 259.78% to 320.09%. Publication of 13 expressions
regressed 225.34% with an interval from 215.23% to 238.05%.
Each workload rotates two optimized stock arms and one joined arm,
discards three warmups and records 21 triples of 64 calls.
Allocation traffic reached 687,559 and 208,121 bytes per check.
The equivalent observations come from shipping Rust on both
workloads. The measured K arms include Rust projections, so the
measurements cannot isolate code generation costs.

### Separate profile and buffer trial

The [allocation profile](oracle/driver-allocations.txt) instruments
named functions in a copy of the mixed checker. An inner scope
charges its own allocations and restores the previous category
on return. Totals matched all six uninstrumented counts and byte
sums. Uninstrumented callees charge their nearest annotated caller.
This measures allocation requests on one thread. It cannot identify
peak resident storage, all copies, or time in a particular function.

The call and component query helpers request a 64-word workspace
and a 256-byte response on every call. They account for 269,312
bytes of the checker and 58,880 of publication. The [trial](oracle/stack_trial.py)
uses fixed arrays for the initial loans, copies only the used
response prefix into the result, and doubles capacity on refusal.
The retry copies the previous scratch state to preserve exactly
what the heap version exposes to the next invocation. The arrays
add 512 bytes of local storage per active initial request. The
profile does not measure compiler stack layout or maximum depth.

The [interleaved rerun](oracle/driver-stack-trial.txt) links both
adapters over the same joined K archive. It checks the complete
component comparison, two accepted and 16 refused refinement
programs, and every ordered publication answer. Each row uses
21 paired triples and 10,000 bootstrap resamples of the paired
median. Intervals are 95%.

| Workload | Current requests / bytes | Trial requests / bytes | Trial vs current | Trial vs Rust |
|---|---:|---:|---:|---:|
| 32 states, 16 actions | 7,662 / 687,559 | 6,664 / 423,465 | −4.94% [−11.81, +4.75] | +319.62% [+291.82, +388.97] |
| 13 published expressions | 2,552 / 208,121 | 2,344 / 149,509 | −2.95% [−11.48, −1.19] | +205.49% [+198.85, +212.01] |

Requested bytes fell 38.41% and 28.16%. Publication sped up
relative to the current adapter. The checker comparison is
inconclusive. Both remain substantially slower than shipping
Rust. The trial is confined to the measurement harness. Adopting
the optimization would also require the full group and joined
gates on the alternative plus evidence about stack depth.

#### Proposed language experiment on bounded response loans

A caller should be able to lend a short fixed array for a
non-escaping response and retry with a larger exclusive loan,
without losing the used length or changing a refusal to a trap.
Test the existing K slice API first. Compare the cost of copying
the used prefix with a consumer that reads in place. Require the
same output and refusal position across exact capacity, one byte
short and repeated growth, including an empty successful reply.
Check stack consumption over deeply nested calls before extending
the size supported by local arrays. The results above isolate
adapter storage only and cannot justify a language change alone.

The [build comparison](oracle/driver-build.json) removed every
Rust source file from an archive of `782c1f8dc1`. With a new
target and compiler cache and no Rust tree environment, the
assembled source, native archive, Wasm image and Rust declarations
generated from the K ABI all had the same digests as the full run.
This check covers source independence. It cannot demonstrate that
K has replaced the remaining recursive Rust driver services.

### Borrowing the route table and Plan signatures

The [paired samples](oracle/bench-route-plan-update7.txt) use the
same checker and publication workloads as the prior driver trial.
The table was already validated before record construction. Keeping
the checked region lets the adapter read parameter names without
rebuilding a table. Each Plan signature still becomes Rust strings
and a vector. Both are temporary costs worth isolating.

| Workload | Rust ns | Rust repeat ns | Joined ns | Paired change, 95% interval | Rust requests and bytes | Joined requests and bytes |
|---|---:|---:|---:|---|---:|---:|
| 32 states, 16 actions | 42,091 | 40,376 | 182,410 | +325.17% [+288.48%, +350.27%] | 1,732 / 166,300 | 7,662 / 687,559 |
| 13 published expressions | 20,711 | 20,876 | 66,908 | +221.46% [+220.05%, +223.95%] | 709 / 44,230 | 2,558 / 208,505 |

These are medians per check over 21 rotating triples. The paired
changes use the within-triple ratio to shipping Rust. The Rust
repeat intervals included zero. Other lane work on this machine
and the lack of a dedicated route-heavy case limit attribution.
The timing includes the adapter and all previously installed
groups. The allocation counts measure requests through the Rust
allocator. A direct K consumer of checked table and signature
loans could avoid more of these allocations. Keep Rust for both
workloads. The provider gate is also missing full syntax recovery
and hygiene. The reviewer seats remain open under the lane brief.

#### Proposed experiment on call stack budgets

Wasm rejected a 76,256-byte test frame. Transferring a fixed array
to the caller brought the individual frames below the target limit
but still trapped when running the chain. A caller-provided slice
in linear memory passed all 15 tests. A language or tooling change
could report the largest static call chain as well as the largest
frame and distinguish recursive or indirect paths whose depth is
unknown. Compare the predicted cost to the generated Wasm stack
pointer at entry and after growth. Include a short loan, repeated
children and nested component uses. Reject a diagnostic that
claims bounded depth through an unknown call. Keep checked indexing,
exclusive loans and the existing runtime guard.

### Iterative nested inference

Rust recursively checks a condition, then both arms in order. A
child error leaves a parent absent from the caller's memo. An
invalid condition or failed unification records an explicit failure
on that ternary. The K continuation distinguishes those outcomes
and requests scope changes on just one option arm or the body of
a let. On an exhausted parent stack it returns a growth request
before committing the descent. The same type, scope and expression
objects remain borrowed by the adapter. An explicit Rust stack
holding those loans is still part of the measured cost.

The [second comparison](oracle/bench-branches-update7.txt) includes
the provider changes and nested inference together. The first two
columns use the same optimized shipping Rust. Each measurement is
a median per operation across 21 rotating sets of 64 calls after
three warm-ups. Changes are paired within each set, with a 95%
bootstrap interval from 10,000 resamples. Memory runs separately.

| Workload | Rust ns | Repeat ns | Joined ns | Paired change, interval | Rust requests / bytes | Joined requests / bytes |
|---|---:|---:|---:|---|---:|---:|
| 32 states and 16 actions | 46,729 | 47,257 | 194,215 | +329.39% [+273.23%, +358.33%] | 1,732 / 166,300 | 7,662 / 687,559 |
| 128 nested ternaries | 10,351 | 10,322 | 29,430 | +185.54% [+180.61%, +186.96%] | 11 / 21,156 | 1,307 / 88,748 |
| 13 published expressions | 22,098 | 22,461 | 91,494 | +331.53% [+232.68%, +369.01%] | 709 / 44,230 | 2,558 / 208,505 |

The nested comparison builds the input once, checks a fresh
pointer-keyed memo and validates all 128 entries on every arm.
The Rust repeat was +0.39% [−1.41%, +0.62%]. The larger checker
controls have wider intervals, particularly for publication.
Those two workloads are regression controls, with no claim that
either exercises this particular branch path. The new walk still
crosses the ABI for each service and materializes types for
unification. Measure reusable type rows and batched inference
separately before attributing this gap to the language. No primary
workload establishes parity. Keep Rust.

#### Proposed experiment on resumable stack storage

The parser already uses caller loans. The iterative checker
uses two header words and one word per waiting parent. Test
whether a typed growable stack with a checked push can express
the same retry semantics without positional indices. The API
must preserve the previous pending request on exhaustion and
exclude aliased edits across growth. Compare with the current
implementation at depths 0, 14, 15 and 128 and on failed child
inference. Require the exact same memo, including absent parents,
on both targets. A stack abstraction alone cannot recover the
allocation cost of repeated type materialization.

## Record imports and the joined build on compiler 3214567e

[observed] In the [import experiment](oracle/imports.json) two K
consumers per set agreed on all 237 fields across 53 public
record definitions. A shared arena accepted edits by a sibling.
The [reduced cases](BLOCKERS.md#friction) still reject an imported
handle argument, a sum argument and duplicate imported names.
A public Wasm entry taking an arena fails even when an internal
K call with that argument succeeds. Preserve the original modules
and restrict host visibility in the generated root.

[observed] The [cold builds](oracle/fleet-build.json) include
the complete integration checkout at aa4e82d684f and a crate
archive with the additional checker inputs. Both passed on both
targets. The source sets and loads differ. The single timings
measure compilation only. The comparison with optimized Rust
above remains the basis for retaining the shipping checker.

### Draft sub-RFC for qualified record imports

[inferred] Allow a caller to qualify an imported name by its
defining module. Keep the declaration identity through aliases
and reject passing a record from a different declaration even if
the field widths agree. Test the two CtSignature declarations
in one client, then exchange their arguments and require a type
error before code generation. Repeat for CtExpansion. Compare
layouts, field round trips and generated calls against today's
separate clients. Keep the separate clients if qualification
needs runtime tagging or changes the public layout.

### Draft sub-RFC for selecting Wasm exports

[inferred] Let a root module choose host exports explicitly while
retaining public K calls for other K modules. Keep the existing
host rules for each selected function. A caller must retain its
arena across an internal call, and selecting either arena entry
for export must still fail. Test both outcomes with the reduced
arena example, inspect the Wasm export table and compare the
same checked calls with the private functions staged today.
The current staging rule suffices unless the new spelling removes
the source rewrite without weakening any loan or export check.

## Driver, adapter controls and error recovery at 9103dc16d5

[observed] After the frame-index fix, the driver matched Rust on
966 observations and a million generated branches. Suppressing an
export can expose a wrong result. It cannot distinguish the original
Rust implementation returning the right value. The second control
installs each of the 14 original method bodies in a separate run.
All answers must stay equal to Rust. Exactly one operation disappears
from the trace of 1,066 calls on each run. The [driver evidence](driver/evidence.json)
records each missing operation and its count. The [frame probe](driver/oracle/frame_index.rs)
also compares success and panic payloads on a fresh process.
It shows no result for unwinding through a live caller.

[observed] The [updated syntax provider](vendor/contract/syntax/9103dc16d5)
supports a checked view with a separate arena of diagnostic IDs.
Rust and K both record five errors for the four affected inputs.
They include an unknown child and recursive call on either side
of a valid sibling. Two instances of one child with an unknown
component both retain their valid sibling. The error appears once
at the authored span. The [comparison](inputs/expansion-evidence.json)
checks counts of surviving nodes and instances, retained calls,
captures, status, every diagnostic byte and all four coordinates.
It does not compare every field in the expanded tree. A stateful
child still has no K result, and the host retains pre-expansion
of actions, general inference, scope, recursive types, pointer
identity and the lifetime of the checked document.

### Rust comparison on compiler 3214567e

[observed] The [raw samples](oracle/bench-driver-audit.txt)
cover 27 measurements from five commands. The lead-only program
used 9dfb3af0f6. The driver, joined and provider programs used the
corrected sources committed in e2f07bd77f. The two new expansion
cases used the staged sources committed in dbec54172a. The first
two arms run optimized shipping Rust, which is also the equivalent
implementation for these calls. Each row uses 21 rotating sets
after three warmups. The times below are separate medians per call.
The change is the median of the paired ratios, with a 95% interval
from 10,000 resamples. Other checks ran concurrently. The repeat
interval and all raw triples are retained for every workload.

| Workload | Rust ns | Repeat ns | K with adapter ns | Paired change and interval |
|---|---:|---:|---:|---:|
| Driver branch | 314 | 311 | 691 | +107.52% [+104.59%, +119.66%] |
| Actions with driver only | 60,910 | 50,949 | 62,277 | +3.08% [−27.64%, +26.12%] |
| Actions with all groups | 55,331 | 60,398 | 267,962 | +400.91% [+355.34%, +442.16%] |
| Actions with Plan, route and branch inputs | 47,328 | 47,833 | 238,348 | +332.67% [+312.65%, +404.25%] |
| Recording 128 nested ternaries | 9,981 | 10,164 | 29,299 | +189.81% [+183.91%, +263.84%] |
| Publication of 13 expressions | 21,721 | 21,381 | 69,966 | +239.86% [+224.78%, +692.10%] |
| Plain source expansion | 3,382 | 3,269 | 13,503 | +300.81% [+294.98%, +306.36%] |
| Expansion with two ordered errors | 2,818 | 2,761 | 10,756 | +282.24% [+275.12%, +285.23%] |

[observed] The branch used 15 Rust allocations for 992 bytes
versus 34 requests for 3,564 bytes on the adapted path. The
driver-only action checker used 1,764 requests for 167,452 bytes
against 1,732 for 166,300 bytes in Rust. With all groups installed,
it used 7,662 requests for 687,559 bytes. Recording used 1,307 for
88,748 against 11 for 21,156. Publication used 2,558 for 208,505
against 709 for 44,230. For the other workloads the sample file
gives the allocation unit alongside the count.

[observed] `./check.sh bench-expansion` measures parsing, normalization,
ambiguity detection, verification expansion and observation of the
result including diagnostics. Each invocation starts with fresh
storage. Both targets check a single surviving root node. The K
probe also checks the generation and owner links. It allocates a
32,768-byte scratch array in the caller in addition to local arrays
and native arenas. The Rust allocator saw 77 requests for 16,971
bytes on the plain file and 66 for 14,330 bytes with errors. The
native K arenas are invisible to this allocator. Peak process RSS
in separate 256-call runs was 3,915,776 and 3,932,160 bytes on
Rust and 3,178,496 bytes for K on both cases. This includes runtime
and executable pages. It cannot establish an allocation advantage.

[inferred] The standalone source experiment does not yet replace
the full checker path. The driver-only action interval and the wide
record interval are inconclusive. The other regressions are enough
to retain Rust. Measure the cost of staging borrowed frame rows
and clearing source scratch separately before changing the allocator.
Keep the existing checked conversion and explicit diagnostic loan.
No new language change follows from these two fixes. The previous
drafts about borrowed views and export visibility still apply. The
lane brief excludes independent review, so Astra, Fable and Neon
remain open.

### Action expansion before child checking

[observed] In the [unused child example](BLOCKERS.md#file-wide-action-cycle-in-an-unused-child),
the stock checker reports a cycle on line 7. The normalized K
document retains the child's action. Both source variants publish
one root instance and neither produces a cycle error through the
available action API. All four execution targets agreed. The
comparison is a reproducer for the missing pass and contributes
no new port coverage.

[inferred] Processing only reachable components would skip this
diagnostic. The file-wide pass must visit every declaration in its
authored scope before child checks. The final hygienic pass still
needs the lifted root. Keep those operations separate.

## Checked events and computed expressions at 2eb275736a

[Observed] The K parser, normalizer, expansion tables and action roots
supply document IDs and spans suitable for the existing checked store.
A lifted state retains its instance and an option binding keeps its
renamed spelling. The same receiver in two frames has the same result
and different input types. Looking it up in the parent fails. The CLI
retention reader accepts only successful sealed files.

[Observed] Source coordinates survive the boundary even when the final
checker changes an expansion diagnostic's ID. A raw expansion failure
may report `syntax-unknown-component` while the prioritized checker
reports `type-unknown-component`. Keep raw range IDs with their syntax
owner. Use the final checker stream alone once the sink has chosen it.

[Inferred] A document name index and a postorder purity summary could
remove repeated string and subtree scans. The current implementation
scans earlier spellings to avoid hash collisions and walks descendants
for each published expression. Measure large nested files and retained
memory before replacing either algorithm. No speed claim follows from
these six examples.

[Observed] In [the paired sample](oracle/live-bench.txt), the K
consumer probe took 27.49% longer than the Rust file check and
receiver queries. The K peak RSS was 3,489,792 bytes, compared with
5,423,104 bytes for Rust. The extra K misuse checks and the extra
Rust whole-file validation mean these programs do different work.
Keep this input for an integrated comparison after the driver can
process the same file without those differences. Keep shipping Rust.
