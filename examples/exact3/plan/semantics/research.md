# Plan semantics experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] The first slice validated 14 font fixture paths from format.rs
and 70 additional inputs (seed 23 and boundaries). Three arms agree.
Removing the percent or traversal guard failed. Both routines scan
borrowed memory with no heap and constant space. K checks UTF-8 at
the byte boundary using the lead's base snapshot 002. Rust already has
a str. The first standalone rustc link failed with LLVM 23 bitcode in
Apple LLVM 21. Passing -Clto=thin to rustc resolved it.

[observed] bench.csv records 15 rotating triples after three warmups on
the 14 paths repeated 10,000 times. Rust is shipping optimized exact-plan,
K uses its checked binding. Both consume all answers. K loses. The host
boundary, forced UTF-8 validation and compiler are confounded. Keep Rust.
No change to K syntax proposed. Independent Astra, Fable and Neon seats
are open under the brief's review restriction.

## Components

[observed] The K adapter uses the schema group's generated typed readers.
The original fixture constructors from query.rs run in a separate
harness against stock Rust. The same errors include the failing row.
The 20,000-definition case runs through the native ABI because Pilot
limits a single test to five million steps. The 16 and 17 boundaries
run on all three arms. An iterative DFS rechecks the finished child on
return, preserving which parent exceeds depth. Dense region indices
replace two ordered maps. Walk numbers avoid per-use set allocation.
Each region needs three u32s of scratch, each definition four, each
nested use two and the stack 64 bytes, excluding arena slack. These
costs are inferred from layouts. Sparse plans may favor Rust. No
component speedup is claimed. The portable path workload measured
median 1.384 ms Rust and 6.848 ms K. Paired ratios were 3.43 to 6.05
between quartiles with median 4.67. The repeat Rust median was 1.600 ms.

## Semantic checks

[observed] The first word replay passed 63 and failed 3. All arms
disagreed with Rust on a backslash before final LF, CR or FF. Trimming
trailing CSS whitespace before lexing matches Rust on all 66. An
earlier nested word search failed the Lean cutpoint check. A single
scan with a per-word flag passed. A separate function scopes page
scratch on each iteration (LSR1005). Semantic validation uses the
landed code, text and value groups. There is no new exact-num or
external library dependency. Data travels through structural projections.
The validation vectors use sample() and timer fixtures from
format.rs, isolated faults and a query.rs component plan. Unchanged Cargo cases exercise the
larger interaction surface.

## Matched byte input

[inferred] For the final run add an equivalent Rust call accepting the
same untrusted bytes via from_utf8 before the shipping predicate. Keep
the shipping str call separate. Rotate four positions with three warmups
and 15 paired samples, including the original str control. Use paired
K/Rust ratios and sample quartiles, with a ratio below one favoring K.
No parity conclusion follows from quartiles. This measures only the
predicate plus call boundary. The host must still run whole-plan costs.

[observed] [Raw measurements](matched.csv) on this arm64 host show
median elapsed 4.911 ms K, 1.247 ms shipping Rust, 1.029 ms Rust control
and 1.698 ms Rust including UTF-8. Paired ratios were 4.01 (3.83–4.46)
against shipping and 2.64 (2.48–2.87) against validating Rust. Both
had zero kernel heap and constant scratch space. Lean checked the K
no_alloc claim. Process RSS, stack frames and integrated performance
remain unmeasured. Earlier shipping-only measurements are in bench.csv.
Do not adopt. In a separate optimization pass measure single-pass
validation and segment scanning before proposing compiler changes.

## Edits and integration

[observed] In the first integrated lookup experiment the unchanged
launch_set test an_over_long_literal_is_refused_before_it_is_copied
failed with peak 13353 at launch_set.rs:1257. The adapter copied the
whole string pool to fetch a range of headers. K now receives three
u32s and returns both endpoints. The test passes with no relaxation.
Other lookups can still pay projection costs. The initial standalone
link, Lean and CSS failures above were fixed and rerun.

[observed] The design path consumes the codec's two structure images
and the old value mask. K returns a loan decision or a full ordered
string origin and ID map. Rust materializes the resulting Cow in the
adapter. Compacted data follows field-major order and shares only exact
offset-length pairs. A short output leaves published buffers intact.
The linear map in repacking can become quadratic in the number of
distinct spans. Measure that separately against Rust's BTreeMap. It
is a performance risk on large plans.

[observed] Native imports qualified 48 shared declarations and this
consumer imports 37. Booleans, nested records, and the arena store
still require the lead join. The standalone schema snapshot is K output
from the schema generator at the pin. No Rust source is needed to
compile the production join. The build-only invocation passed with
RUST_TREE pointing to an absent directory. The freestanding Wasm
probe failed with "use of undeclared identifier 'LaserArena'". The
predicate module executes in Wasm. Native checks cover graph storage.

[inferred] Keep K syntax unchanged for this experiment. Separate
functions for arena lifetimes and range-only calls solved the observed
failures. No sub-RFC is proposed. Retain the Rust host and codecs until
the other group joins and the integrated path is measured. These are
author assessments. No reviewer or network service was used.

## Error ordering and traversal boundaries

[observed] The initial component suite passed 162 cases. Adding
a settled prop with a matching owner exposed a harness mistake on
both representations. The public Rust call rejected derives.owner.
The private K call rejected component_defs.props. The full validator
must run the code group's unsettled check first. The revised harness
checks the public result on that input with both lent and owned
tables and checks the otherwise unreachable private guard separately.
It also verifies table and field on every BadReference in the full
validator replay. Components now exercise a 256-hop ancestor chain,
the same chain behind a slot fill, shared children and a cycle on
the second outgoing edge. Keep the 20,000-definition native test
separate by exact fixture size so other long inputs cannot replace it.

[inferred] This is a reason to keep the public validation pipeline
in one function with an explicit error return after each stage. K
allows the component traversal to stay iterative and makes ownership
of the three scratch arenas clear. Named arguments help distinguish
the many same-width stores. The lack of a single borrowed store bundle
adds repetition to callers. Retain the lead's explicit store arguments
for now. The joined source is the unit of privacy. No change to the
language is needed to preserve diagnostic order.

## Compiler update 378c10b8

[observed] The silent findings table has no semantics entry. The one
eq_at in the implementation uses a guarded literal. No f32 operations,
Slice[i64], nonzero arena budgets or exported arena arguments occur.
The two fixed traversal arrays are 64 and 1,024 bytes and stay outside
the Wasm subset. The checker rejects duplicate declarations and missing
plan or base helpers. The new compiler also rejects unresolved methods.
The first merged join was missing four schema functions that had moved
to wire.lsrk. Adding that source fixed the join. System ar now works.
The native imports still require the shared definition join for nested
records.

[observed] Changing the color-2 test made a reverse-edge fixture
revisit an already completed vertex indefinitely. The exploratory
native run was stopped. Moving a forward-chain check ahead of the
whole corpus lets the same mutant fail on a wrong result. In the
default sample, skipping the finished-root shortcut and skipping the
unframed shortcut are equivalent for observable behavior. Both changes
waste work. Keep the shortcuts.

## Diagnostics and data edits

[observed] K now formats the compact PlanError display using the
lead's tags and UTF-8 quoting. Each format consumes the resolved
labels and numeric payloads by index. No borrowed label survives the
call. The eight nested errors carry pc and value separately. The
adapter preserves the high bits of host-created usize PCs across the
wire-sized PlanCodeError. The icon marker stays private to the join.
Only the test adapter exposes the raw reader to its Rust counterpart.
All 35 plan variants and all eight nested code variants are covered.
Extra cases cover all three region kinds, both italic states and
escaping a long multilingual string. Each test checks a short buffer
before retrying at exact size.

[observed] Replacing each_bytes_mut in the test adapter removed a
dependency on Rust choosing the traversal order. K visits each of
the three resource columns in order, then the routes. The Rust side
only presents and stores rows. The check pins the four schema fields
and replays overlapping spans that would change the output if visited
in row order. Replacing the callback with an explicit cursor works
without requiring a language change.

[inferred] Keep the explicit error projection. The representation
needs an agreed field order and casts. A typed enum payload would
help prevent a mismatch, but the existing joined declarations and
the comparison with Rust cover this case. No new sub-RFC is proposed.
Redecode and structure generation still depend on the codec group.
The probe in repro/codec.lsrk establishes the absence of those names.

## Update 2 measurements

[observed] [New samples](update2.csv) use the same rotating benchmark
on 378c10b8 and Rust 1.100.1. K took a median 5.340 ms, shipping Rust
1.369 ms, repeat control 1.367 ms and validating Rust 1.974 ms. Median
paired K/Rust ratios and sample quartiles were 3.91 (3.19–3.92) and
2.69 (2.26–2.74) respectively. Both kernels retain constant scratch
and zero heap allocation. This shared-host run overlapped test work.
The quartiles describe sample dispersion. Neither the integrated cost
nor the peak process memory was measured. Keep shipping Rust. A future
optimization pass should separate the checked call boundary and the
second scan over validated bytes before drawing compiler conclusions.

[observed] The initial joined-source audit counted 240 distinct declarations
in the Wasm predicate source and 966 in the native test source. No
duplicates, missing plan or base calls, reserved scalar field names,
dynamic eq_at needles, nonzero arena budgets, exported arenas, f32
operations or Slice[i64] parameters appeared. The Wasm source had no
fixed arrays. The new native diagnostic formatter adds a 20-byte
decimal scratch array.

## Standalone audit

[observed] The previous queries bypassed plan_owner_region in the
adapter. It now receives the slot's owner through the K call. The
invalid-range probe also showed why returning a normalized empty range
would lose a Rust panic. A packed invalid range with the low word set
to all ones and the high word zero is disjoint from any valid window.
Module and tool replacement exposed a different ordering constraint.
Rust interns first. On a bad index the adapter now publishes that suffix
and raises the panic. The indices stay u64 through the bounds check.

[observed] The first mutation sample missed the effect of exhausted
diagnostic writers, non-default page query keys, CSS escapes at EOF,
and owned design substitutions. Guard cases now start with nonempty
scratch, restrict allocation budgets, compare exact offsets and test
both sides of the 256-site depth bound. The K implementation keeps the
query writer in its own call scope. Moving arena_new into the page
loop still fails LSR1005. A separate buffer-taking helper makes the
capacity branch directly testable without changing production limits.
The private tests intentionally use small nonzero arena budgets.

[observed] The final [ten receipts](oracle/mutations) cover 400 sampled
changes. Of these 395 fail and [five](mutation-survivors.tsv) preserve
the result. Two read a missing row after removing an early guard. The
generated accessor leaves its fixed array zeroed on refusal. The
following checks still reject the plan with the same field and row.
These equivalences depend on the shared row-reader contract and need
review if it changes. Sampling leaves unsampled changes unresolved.

[inferred] The observed defects can be handled with checked conversion,
explicit ownership of scratch and a distinct refusal value. No language
change is proposed. The existing timing comparison still covers only
the unchanged path routine. This audit supplies no new evidence for
integrated parity or adoption.


[observed] The updated join has 240 distinct declarations in the
predicate module and 1,052 in the full test module. The scratch
adapter rebuilt three additional Rust drivers against K. Their
source, semantic and edit outputs agreed byte for byte with the
release Rust drivers. The mutation suite covers production K files
in this group only. The codec, platform portability and real workloads
remain separate questions.

[observed] The [archive benchmark](audit.csv) repeated the 14-path
workload, 10,000 passes per observation with three warmups and 15
rotating measurements. Median elapsed times were 5.416 ms for K,
1.368 ms for shipping Rust, 1.367 ms for the repeat control and
1.966 ms for Rust checking UTF-8. Median paired K/Rust ratios were
3.95 with quartiles 3.91–4.65 against shipping and 2.75 with quartiles
2.54–2.77 against checked Rust. The repeat/shipping control ratio was
0.998 with quartiles 0.994–1.006. These are exclusive sample quartiles
on the shared host while the archive tests ran. Both path routines
use constant scratch and no heap. Retain Rust.

## Independent audit and compiler update 3

[observed] The earlier 400-edit sample missed seven independent faults.
Adjacent cases matter even with all Rust tests passing. A use and a
slot can both traverse the same fill, so a visitation stamp must encode
the walk namespace. A count-only K table with an invalid first row
checks precisely when the limit wins over a row error. Separate stock
and overlay probes exercise allocated tables around that threshold.

[observed] The public owner and hold queries can see all u32 values.
Using reserved wire IDs for absence lost results and raised an invalid
index panic for a valid lookup. Passing presence outside the u32 fixed
the three reported mismatches. The same issue reappeared while joining
the codec for optional header words. The encoder now receives presence
separately and preserves those words for the shared decoder. In a row
the wire format itself can reserve a value. A Rust option before
admission is a different input domain.

[observed] The caller in redecode.lsrk selects the host surface and
asks the shared decoder for an owned publication. Six stock vectors
exercise the surface decision and WrongEntry on all three arms.
Host probes release the original and check the re-encoded bytes after
mutating its code, data and string stores. The five previous codec
dependencies are resolved. Rust still projects the source, stages
calls and publishes the result. No public carrier replacement or
independent shipping review follows from this experiment.

[observed] The generated comparisons use a deterministic xorshift
stream and include accepted and rejected inputs. Their scope is native
differential testing. Fixed vectors run on three arms. The new pin
still rejects the freestanding arena allocation in repro/arena.lsrk.
The small test-only arenas deliberately exercise failure before
publication. Whole-plan Wasm performance remains unknown.

[observed] The [updated path sample](update3.csv) repeats the previous
release comparison. Median time per 140,000 calls was 5.414 ms in K,
1.367 ms in optimized shipping Rust, 1.368 ms for the repeat Rust
control and 1.970 ms for Rust with a UTF-8 check. Paired ratios had
medians of 3.97 (quartiles 3.92–4.10) against shipping and 2.75
(2.71–2.83) against checked Rust. The repeat control ratio was 1.001
(0.997–1.005). Each routine needs constant scratch and no heap. The
15 rotating observations followed three warmups on a shared host.
These quartiles describe variability across runs.

[proposed] Profile the data-range deduplication and package extension
ordering on real projects. Both have quadratic worst cases. Test an
index from each exact range to its first relocated offset and a stable
sort on package names. Preserve byte order, first occurrence, refusal
and ownership guarantees. Benchmark repeated and disjoint ranges,
duplicate keys and reverse order. These are algorithm experiments.
No language change is proposed. The brief prohibits convening the
design panel, so Astra 6.3, Fable and Neon remain open for that review.

## Integrated release cost

[observed] The [paired data](integrated.csv) covers the Rust public
calls, with either the stock implementation or the K-backed adapter.
Both workspaces used the pinned release profile, optimization level 3,
thin LTO, one codegen unit and abort on panic. Validation and redecode
use sample() from the original format tests. Design changes one theme
value from red to blue. The driver checks the round trip and the edited
theme outside timing. Each fresh process warms up for 100 calls and
times 2,000 more. The first three pairs are warmups. The following 15
pairs alternate execution order. The intervals give the exclusive quartiles
of the paired ratios.

| Workload | Rust ms | K-backed ms | Median paired K/Rust | Middle half | Rust peak MiB | K-backed peak MiB |
|---|---:|---:|---:|---:|---:|---:|
| Validate semantics | 0.568 | 5.082 | 8.93 | 7.29–10.25 | 2.84 | 3.05 |
| Redecode | 4.060 | 21.609 | 5.61 | 5.08–6.52 | 3.06 | 3.22 |
| With design | 1.555 | 10.997 | 7.13 | 6.62–8.39 | 2.89 | 3.03 |

[observed] Times and peaks are column medians. Peak RSS is wait4's
whole-process maximum including startup, sample construction and
postconditions. It cannot isolate the heap used by a single operation.
The stock Rust arm is the shipping implementation of the same public
operation. The adapter also pays for temporary projections, image size
queries, owned copies and publication. This comparison does not isolate
a K algorithm or model a persistent K owner. The standalone path
comparison includes an equivalent Rust byte validation arm. Performance
of equivalent pure K and Rust stores remains unresolved.

[proposed] Keep Rust. Profile before changing the store. First separate
the time spent projecting all rows for individual queries, creating
temporary images twice for sizing and publishing the fresh carrier.
Test a persistent owner and equivalent Rust storage on the same inputs
before comparing integrated costs again. Do not drop admission checks
or share mutable memory across calls to improve a measurement.

## Update 7 ownership and replay

[observed] The [pre-change receipt](baseline7.json) covers 03cc742837
with the compiler at 3214567e. The lane used the lead's native-object
Cargo setting after Apple libLTO rejected the release bitcode. Only
the mutation campaign used retained results. The old and new pin ran
the same 686 K tests on each arm. The narrow Lean count went from
95 approved and 47 residual to 117 and 57. The larger join went from
2,867 and 892 to 2,888 and 899. Neither approval count fell. The
checkout also gained the lead's shared presence flags between pins.
The difference does not isolate a compiler effect.

[observed] The adapter now links a graph with the lead's records,
rows and tables as providers. K owns the intermediate encoded image
until redecode returns. A single design call reads both typed theme
tables, produces the two structure images, builds the masks, chooses
the result and packs an owned pool when necessary. Caller scratch
holds temporary columns and ABI results. An owned-design probe changes
instruction IDs and splits a shared colour into several values. It
drops both inputs before checking the code, looking up values and
comparing serialized output with stock Rust.

[observed] For hatch and view appends K materializes the existing table
before extending it. The adapter publishes the resulting row in Rust.
Static routes now check the tag before the range in the same K call.
The non-static case ignores the same invalid range that must fail for
a static page. Repacking overlapping ranges reports the required byte
count on a short output so the host can resize without recomputing
the layout. No float parameters are introduced.

[observed] The first publication sweep missed a change that accepted
a bad replacement span. A guard for that input brought the repeat to
40 of 40 refused. The new lookup guards and edits replay rejected
79 of 80. The remaining edit is the previously explained equality at
the table end. Nine earlier receipts retain their own compiler pin.
A fresh check verifies the source, input and test digests and the
faults at their original lines. Rerun individual files with
`python3 oracle/mutate.py "$TMPDIR/campaign" publication.lsrk`.

[observed] The combined production source list includes 138 inputs
and 20,453 lines at this revision. The compiler checked it with no
diagnostics. The shared Wasm graph now runs 178 component calls and
30 edit, publication and redecode cases. The standalone arena probe
also runs. The earlier Wasm and record restrictions no longer block
this lane.

[inferred] The remaining constraint is the growable Vec loan exposed
by the public Plan. A K session can hold the authoritative rows
between operations only if callers route mutations through it. A
fixed loan already fails in [the small case](repro/lend_rows.lsrk).
Allowing that syntax alone would leave the Rust growth contract
unresolved. Changing callers requires the coordinator. There is no
new shared declaration or language proposal. The brief excludes
reviewers, so the three design seats remain open.

## Update 7 release measurements

[observed] In [15 rotated pairs](update7.csv), median elapsed time for
the asset-path workload was 5.409 ms K, 1.451 ms shipping Rust, 1.449 ms
Rust control and 2.055 ms Rust including UTF-8 validation. The median
paired K cost was 3.78 times shipping Rust (exclusive quartiles
3.70–7.50) and 2.65 times validating Rust (2.25–5.20). Both kernels
use constant scratch with no heap allocation. The Rust oracle used
native objects with release LTO disabled for the standalone link.

[observed] The [four public operations](integrated7.csv) used Cargo's
release profile with thin LTO on both sides. Each pair uses two fresh
processes with the same example, warmup and postconditions. The first
three pairs are discarded. Time is the median for 2,000 calls over 15
alternating pairs. The quartiles describe paired ratios on this loaded
machine. RSS is the median whole-process peak from wait4, including
startup. The design cases require the expected Cow variant. The owned
case also checks that the live program retains its bytecode.

| Workload | Rust ms | K-backed ms | Median paired K/Rust | Middle half | Rust peak MiB | K-backed peak MiB |
|---|---:|---:|---:|---:|---:|---:|
| Validate semantics | 0.559 | 7.995 | 14.33 | 13.36–15.00 | 2.84 | 3.09 |
| Redecode | 4.128 | 16.986 | 4.15 | 3.90–4.29 | 3.06 | 3.23 |
| Borrow design | 1.560 | 6.715 | 4.38 | 3.90–5.13 | 2.89 | 3.06 |
| Own design | 3.358 | 10.193 | 3.03 | 2.68–3.36 | 3.03 | 3.16 |

[inferred] Keep Rust on all four operations. The shipping Rust and
K-backed examples expose the same public API. K also pays for converting
Rust rows and publishing the results on every call. These measurements
cannot estimate a persistent K store or isolate the effect of merging
calls. The validation gap is the largest. Profile projection, row
materialization, allocation and copying separately in the integrated
pass before attempting to change the storage interface.

[observed] The final native checks recorded 117 approved and 57
residual sites for narrow, 2,917 and 925 for the joined test library
and 2,853 and 937 for the imported build. The latter is a separate
module graph. The imported graph uses the lead's definitions directly.
No checks are turned off. All 691 tests completed on each arm. The
adapter audit now expects the full set of bindings even if a Rust
substitution removes one from the caller. Three old host entries
(image, design remap and static marker) are internal K steps. One new
host entry handles the whole design operation. The negatives cover
22 bindings and two public Rust substitutions.

## Published Plan operations at aa4e82d684

[observed] The earlier overlay imported records, rows and tables.
It still selected the Rust destination from the input operation and
index. The new consumer also imports the Plan operations. K lends row
bytes and text from one buffer, keeps the unedited tables lent, edits
the selected table in K cells and identifies the resulting row, fields
and string suffix. The caller only publishes those results. A Rust
test compares the pool identity before and after appending to a decoded
plan. Repacking the old prefix on each call would change its identity.
The returned map remains a Rust BTreeMap as required by the signature.
K selects, deduplicates and orders its entries.

[observed] The public operations also apply to plans being assembled,
including invalid indices. Opening an encoded plan first would force
validation before an edit and could lose the observable interned
string after a caught panic. The projection supplies row bytes and
text directly. Its split offset and the combined projection must fit
the u32 ABI. We did not test multi-gigabyte projections. Existing
public Rust Vecs can be edited or reallocated by callers outside the
loan. The published functions cannot maintain an authoritative K copy
through those writes. The lead still requires lib.rs to stay partial.

[observed] A malformed projection with a partial length prefix exposed
a progress failure. The ordinary reader clears its previous error when
it reads the following zero bytes. The cursor can stay at the truncated
prefix. The sticky reader now preserves that first failure in the new
projection and the existing text and validation adapters. The short
prefix tests check both sides of the boundary. These are internal ABI
tests. Rust callers supply valid UTF-8 and complete prefixes.

[observed] New probes compare 128 deterministic sequences against
unmodified Rust, including repeated tags, duplicate extension keys,
empty and non-ASCII names, embedded NULs, all four edit types, and
edits of the second row. Each sequence compares the string list,
hatch, view, module and tool rows, named lookup and package map.
The independent Plan test compiles the imported providers. Fourteen
constant substitutions across eight imports fail it. For each of the
six Rust methods the adapter audit changes a successful K answer after
return. The ordinary method exposes the change. A faulty branch calls
the same adapter on disposable state and returns the original Rust
body's result. Its outputs stay unchanged, which fails the sensitivity
test. The branches exist only in the scratch negative-control build.

[observed] The initial 40-fault sample missed five changes. Checks
for a lent first row, invalid UTF-8 on a valid tool index and a short
output with a sentinel rejected three more. Two changes remain
equivalent under the imported contracts. At plan_ops.lsrk line 90,
changing >= to > after a successful tool replacement would matter
only at the row count. The shared operation rejects that index before
returning success. At line 100, removing the check for a lent suffix
would matter only if interning appended a borrowed span. Existing IDs
leave the count unchanged and plan_strings_push always creates owned
spans. The sweep records its source, guards, driver, imported providers
and compiler pin. Historical production sweeps retain their original
pins. No earlier campaign is counted as new evidence.

[proposed] Profile the cost of projecting Rust fields on every call
and of gathering the string pool for a read. Once the coordinator can
move callers to session operations, measure a sequence with one lent
projection across all edits. Preserve cache identity, first-match
lookup, last-write map behavior and invalid-index side effects. This
is a storage and caller experiment with no language change proposed.
The lane brief excludes reviewers.

### Shared Plan release measurements

[observed] These [15 measured pairs per workload](shared-plan.csv)
use stock and K-backed Rust APIs with the same thin-LTO release
profile. There are three warmup pairs. The order alternates. The
table gives the median for 2,000 calls per process, exclusive
quartiles of the paired K/Rust ratio and median peak process RSS.
The additional sequence clones sample(), adds a hatch and a view,
queries the tag and collects the package map. The driver checks the
word, joined bindings and chosen package outside the timed loop.

| Workload | Rust ms | K-backed ms | Median paired K/Rust | Middle half | Rust peak MiB | K-backed peak MiB |
|---|---:|---:|---:|---:|---:|---:|
| Validate semantics | 0.561 | 9.068 | 16.40 | 12.17–20.10 | 2.89 | 3.16 |
| Redecode | 5.758 | 15.692 | 3.05 | 1.72–4.18 | 3.14 | 3.36 |
| Borrow design | 1.589 | 6.477 | 3.92 | 3.41–4.66 | 2.94 | 3.14 |
| Own design | 3.403 | 11.605 | 3.13 | 2.24–4.61 | 3.09 | 3.27 |
| Edit and query | 2.701 | 34.331 | 14.37 | 9.10–18.95 | 3.14 | 3.45 |

[inferred] Keep shipping Rust. The adapter projects tables and text
for each operation. No measured operation demonstrates parity.
The results measure the public interface, including conversion and
publication costs, on a shared machine. The timings do not separate
the cost of a K edit from repeatedly crossing the Rust ABI.

## Second independent audit at aa4e82d684

The implementation now uses Rust's binary search order for resource
pages. On every step size becomes ceil(size/2). The bound of 32 steps
covers every nonempty u32 count. The size-one exit avoids redundant
probes. Removing it keeps the same answer but repeats the final read.
The unbounded version made a fault that changed > to >= hang on a
singleton. This is why the loop bound is explicit.

The depth check has two independent limits. Parent-first chains use
cached depths on unwind. A chain stored child first must stop before
pushing the 257th site. The latter case is important for a fixed K
stack even though a Rust Vec could grow. The reverse-chain test builds
its rows with plan_nodes_append and each length has its own arena.
Keeping those arenas inside a loop over the lengths hit LSR1005.

[observed] audit2.csv has 15 paired samples after three warmups.
Each arm checks 14 path inputs 10,000 times in release mode. The order
rotates. Median K time was 5.406 ms including the ABI, against
1.439 ms for stock Rust, 1.441 ms for a repeated Rust control and
2.057 ms for Rust with a UTF-8 check. The median paired K/Rust ratio
was 3.77 with exclusive quartiles 3.64 and 4.37. Against Rust checking
UTF-8 it was 2.63 with quartiles 1.83 and 2.82. The path harness has
no per-call allocation measurement. Whole-process RSS is reported for
the integrated workloads below.

The independent review also reported 4,872 ms through the overlay
against 13 ms for Rust at 32,000 distinct view extensions. Repeated
insertion into the sorted arena and a separate deduplication scan
during repacking can both take quadratic time. The shared package
operation belongs to the published Plan module. A later integrated
optimization needs to preserve key order, last-value selection and
failure behavior while measuring the full conversion and publication
cost. No adoption or speed parity is claimed.

### Paired release measurements after the second audit

[observed] audit2-integrated.csv records the stock Rust API and the
K-backed API on the same sample. Each process warms up 100 calls and
times 2,000. The harness discards three warmup pairs and alternates
order. Times and peak RSS are medians across 15 pairs. The ratio uses
the median and exclusive quartiles of the paired K/Rust measurements.

| Case | Rust ms | K-backed ms | Paired ratio | Middle half | Rust peak MiB | K-backed peak MiB |
|---|---:|---:|---:|---:|---:|---:|
| validate | 0.555 | 8.839 | 15.75 | 10.14–19.08 | 2.91 | 3.16 |
| redecode | 4.592 | 17.037 | 3.75 | 2.75–5.17 | 3.16 | 3.34 |
| design | 1.642 | 6.661 | 4.23 | 3.69–4.77 | 2.94 | 3.16 |
| design_owned | 3.927 | 11.041 | 2.65 | 2.49–3.34 | 3.11 | 3.25 |
| plan_edit | 2.321 | 29.707 | 13.11 | 10.77–13.69 | 3.14 | 3.41 |

[inferred] Keep Rust for all five workloads. None shows parity in the
measured API. These totals include projection and publication. They
cannot isolate the native search cost or show the effect of the
pagination fix on a particular application. Timing ran on shared hardware.
