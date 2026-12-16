# Grid port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

The [current study](#compiler-update-7-on-3214567e),
[shared interfaces](#cross-group-ownership-on-335a4d45) and
[report](REPORT.md) cover all twelve groups. Earlier sections
describe the compiler and integrations available at each step. Some
of their build failures have since been fixed.

[observed] The stock grid suite at fa6a2bcc passed 64 tests with one ignored
in debug. The first differential slice harvests bracket names and raw words
from the pinned fixtures. All 127 identifiers matched, including reserved words,
an empty string, non-ASCII and seeded punctuation. Lean approved 12/12 sites.
The seed accepting a missing initial character failed the replay.

[inferred] For the named lines section measure a complete repeat-template
parse, negative occurrence lookup, named span resolution and destruction on
each iteration. Compare matched optimized Rust (the shipping implementation)
and K including adapter copies. Alternate dispatch order over 15 paired
samples after warmup. Record the median paired change and ranks 4 and 12,
a Rust repeat control, output equality and peak process RSS. A noisy tie
cannot establish adoption. Keep the solver in Rust.

[inferred] Also measure the dependent named edit with the same ordering
and interval. Use the block fixture's 8 and 64 item trees, build each tree,
solve, hit the cache, resolve the end line, write and solve again. Check
canonical results and include owner destruction. Only named lines cross
the K boundary. This comparison cannot isolate the cost of a future K solver.

## Implementation and evidence

[observed] The earlier [placement experiment](../../../../llp/0040-exact3-port.research.md#grid-placement)
kept tokenization, maps and repeat expansion in Rust. The new owner uses a
growing hash index with byte comparisons on collisions, a byte arena and
doubly linked occurrences per name. Appending a new maximum and discarding
the same line both inspect one tail. Merging may walk back through several
nodes, so adversarial interleavings can be quadratic. Area validation builds
bounds and counts once per axis and checks each rectangle. Cloning and
merging use a checked transient snapshot because separate native owners
cannot lend each other their arenas. Debug sorts an index in K.

[observed] The original directory and graph examples demonstrate single-owner
arenas and prepublication failure. No code from those examples is linked.
The parser adapts the signed overflow and token rules of the earlier grid
trial. Integer parsing and UTF-8 validation come from base snapshot 002.
The vendored files are byte-identical. The join selects their needed
declarations to avoid pulling case conversion data into a grid parser.
Base's map uses keys in a single borrowed byte slice. The grid owner must
hold keys across calls, append implicit suffixes and retain ordered line lists.
It therefore implements a local arena index and byte append operations.
No layout/api function stand-in is needed for names.

[observed] The K-only build joined the vendored API core, layout units and grid helpers
without duplicate declarations. Lean approved 422 sites with 203 residual.
The imported GdLine declaration in names/edge.lsrk and
oracle/imports.lsrk replaces two local declarations. A signed-minimum
round trip and unsigned maximum span test exercise the same scalar
function through a native import. The owner still needs a single source
for record calls, arena loans and method definitions. See the
[schema trial](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).
The opaque table and its constructors stay private.

[observed] The harness runs five unit test bodies and two repeated-line
cases with a recording proxy calling the pinned library. It uses Rust's
actual repeat counts. The named-line calls and responses are recorded in
[the vectors](oracle/vectors.tsv). Of 594 operations, 376 are lookups,
127 identifiers, 53 template attempts, 20 area matrices, seven extent
queries, five merges, three clones, two defaults and one explicit count
edit. The 39 case labels carry no answer. The replay compares complete
size strings, typed edge pairs and untouched output sentinels on rejection.
The 4,000 distinct areas and 500 rectangles are included. The 40 replay
groups and two refusal cases passed under all three builds. The [seed
list](oracle/mutations.tsv) produced 14 semantic failures. An earlier
backwards-search mutant survived a repeated-line example that had no
second relevant occurrence. Cases with two candidates below line four
now distinguish head from tail.

[observed] The [native stress pass](oracle/stress.json) matched 6,000
seeded templates, 9,800 ordered raw edge pairs with varying counts and
unknown policy, and 8,000 directional spans. The separate native checks
compare 21 additional results and exercise 64 create/refuse/drop/retry
sequences. They include short destinations, bad UTF-8, malformed snapshots,
two independent slots and restart invalidation. Actual allocator exhaustion
and multithreaded use are unmeasured. The generated Session requires mutable
access even for reads. The adapter's RefCell and native session do not
preserve the original map's Send and Sync auto traits. This is a limitation
for adoption beyond the checked synchronous consumers.

## Verification and friction

[observed] The final native owner build approved 255 of 426 sites with Lean.
The remaining 171 retain runtime obligations. The counts cover joined
portable IR. They cannot prove hash contents, native allocation behavior,
Rust marshalling or the exact output of the solver. Both the reference and
forced-check native arms are required. Hoisting field loop bounds and
extracting the repeat-mark expansion removed Lean cutpoint failures.
Binding a computed index before editing an arena record field also made
the write accepted. A native replay of the large area case is much cheaper
than the three-arm check. Pilot copies arguments, so keep the expensive
fixture in the full replay and use smaller discriminating fixtures for
mutations.

[observed] The first bounded-key test produced 40 passes and one failure.
With `arena_new(2)` Pilot refuses a third byte while both native builds
use inline storage. The [reproducer](oracle/arena-limit.lsrk) remains a
known compiler failure. K now checks logical key bytes explicitly and
also tests real growth past a 1,024 byte budget. The Wasm build of the
table fails with unknown type name LaserArena. The [smaller case](oracle/wasm-arena.lsrk)
shows the missing runtime even for one byte. Wasm executes all 127
identifier vectors. No host collection replaces the K owner on Wasm.
Both issues are reported in the lane's BLOCKERS.md and correspond to
workarounds 06 and 09.

## Results on this shared host

[observed] The shipping optimized Rust API performed the same public work
and supplied the reference. The K arm includes the generated session,
allocation, marshalling, queries and destruction. Rust uses its shipping
BTreeMap and K uses its own index. There is no tuned Rust hash-table arm.
The repeated-template workload consumes every returned byte and both edges.
The dependent edit alternates the two fixture sizes and checks the cached
tree before hashing the edited canonical bytes. Both arms link the Rust
solver for that comparison.

| Workload and raw pairs | Median paired K change, ranks 4 and 12 | Rust repeat control, same ranks | Median peak RSS bytes, Rust / K |
|---|---|---|---|
| [Section before adding block to the binary](oracle/section-first.csv) | −21.41% [−26.75, +10.42] | −0.60% [−14.68, +17.41] | 2,818,048 / 2,605,056 |
| [Repeat template](oracle/baselines/sections/30e7e01c0/repeat-template.csv) | −15.85% [−35.27, +4.32] | −0.77% [−21.89, +34.33] | 3,080,192 / 2,736,128 |
| [Block edit](oracle/baselines/sections/30e7e01c0/block.csv) | −1.75% [−30.17, +12.89] | −1.36% [−30.97, +104.54] | 5,111,808 / 5,079,040 |

[observed] Each series has 15 pairs with equal checksums. The ranges
are order statistics of paired ratios. The three process high-water
samples per arm include runtime and executable costs. Live heap counts remain unmeasured. The [repeat](oracle/baselines/sections/30e7e01c0/repeat-template.json) and
[block](oracle/baselines/sections/30e7e01c0/block.json) summaries retain the samples. The control
alone varied by over 100% on the integrated workload.

[inferred] Keep shipping Rust. The results do not establish parity.
A future integrated pass should measure merge-heavy inputs, chart
allocation by operation, and compare to a matched optimized Rust index.
No new language change is proposed. The known compiler issues already
have shared reproductions. The lane brief excludes outside agents and
reviewers. Astra, Fable and Neon seats remain open.

## Native record imports at dc92ac9b

All 30 grid exchange records qualify. The consumer in oracle/groups.py
constructs each once with distinct field values and checks all 198 reads.
The three modes passed, including signed fields. names/edge.lsrk and its
caller each import GdLine directly. Neither needs a copy or a join for this
scalar call. The schema hash guards the original layouts. Layout API records
include private nested values and booleans. Returning a shared value or
taking one across a call fails LSR0203. The owner and --target still require
one file. The lead recorded the four small failures and the nested example
in the lane's BLOCKERS.md. The combined check builds a native archive from
the production join, rejects duplicate declarations and runs group scripts
in GROUPS.tsv order. A successful join alone cannot catch a missing call
compiled as zero. Keep the executable tests for nonzero branches.

## Geometry and style

The first 7,431 comparisons cover every style conversion, both axes,
all ten writing and direction combinations on both sides, and every
AlignSelf fallback for Standard(Auto). Another 606 cover TRBL index
selection, size conversion, saturated offsets, scrollable and empty
rectangles, alignment precedence, mixed auto margins and baselines.
All 8,037 passed on the three laser test arms and in Node on Wasm.
Seventeen designated mutations failed. The first attempt to extend the
suite had an ambiguous mutation anchor (`!=reversed`). Scoping it to
SELF_END made the mutation unique again. Unmodified solver and block
tests passed with the listed K calls active. A preliminary integration
harness omitted RUST_TREE and failed before building. A subsequent run
shared Cargo outputs with the earlier names-only overlay and failed to
link `_laser_gd_align_content`, `_laser_gd_alignment_bits`, `_laser_gd_as_self`
and `_laser_gd_justify_content`. The symbols were present in libgeo.a.
An isolated --target-dir fixed the link and is now part of the check.

The adapter packs scalar results and applies the permutation returned
by K to Rust values of generic type T. The same pair of TRBL indices
works for units, optional insets and unresolved lengths. No child hold
changes ownership. K keeps the full i64 origin through offset adjustment
and narrows only at conversion to physical coordinates. Layout units and
writing directions use the unchanged dependency implementations. The
positive scroll-extent predicate in gd_union locally substitutes for the
missing API views function has_scrollable_area. The geometry group uses
lu_narrow directly for tracks::unit.

### Baseline for the first geometry slice

On this shared arm64 machine, 15 alternating pairs per workload gave
the following median changes with the 4th and 12th ordered observations
as a distribution-free interval for the median (96.5% under iid pairs).
These are process high-water marks in bytes, median of three per arm.

| Workload | K time change | Interval | Rust repeat change | Rust RSS | K RSS |
|---|---|---|---|---|---|
| 524,288 alignment calls | +106.86% | +105.27 to +159.62% | -0.01% | 2,588,672 | 2,588,672 |
| 128 fresh 4 by 4 solves | +4.51% | +3.95 to +5.15% | -0.86% | 3,866,624 | 3,817,472 |

The section includes the FFI call and result decoding. Its Rust control
compiles the pinned style module unchanged. The integrated control uses
the release grid crate and a real LayoutJob with the grid solver test
leaf. The experimental solver substitutes only style and the covered
geometry functions. Both aggregate credit and every child rectangle
contribute to the checksum. No named-line adapter is linked in this
comparison. Raw pairs are in geometry/oracle/{alignment,solve}.csv.
The adapters move small values repeatedly, including two calls per union.
Neither workload supports adoption. Keep Rust. Defer optimization to
the integrated pass and rerun the affected workloads then.

### Sizing decisions and remaining dependency work

Another 400 Rust comparisons cover intrinsic and stretch decisions,
unit saturation, scroll and gutter effects, writing-dependent edges,
cyclic baselines, ratio eligibility and error propagation. The harness
calls the stock private grid routines with the same styles used to collect
API length replies. K owns selection, clamping and error precedence. The
API lanes still owe the full length and style table producers. Until they
land, the focused test supplies LaResolvedLength and reads_basis results
from Rust. It does not claim a port of the producer. The seven additional
mutations were rejected. The 8,437 total includes the earlier 8,037.
The arithmetic for SizeKeyword evaluation, specified border size, gutter
extent and length tag checks in limits.lsrk substitutes for API lengths,
views and tree helpers. Replace these local equivalents as they land.

At a4758abd the joined build stopped with `duplicate declarations in
grid join: gd_keyword`. The two isolated groups had passed independently.
I renamed geometry's helper to gd_intrinsic_value. The native join then
passed with 727 approved and 242 residual sites. The expanded unit
dependency failed the geometry Wasm build with `call to undeclared
function 'laser_arena_fill_sized'`. Unit distribution contains two arena
users. Geometry uses only types and lib, so its standalone builds now
select those files on both targets. The native crate join includes all
three. The percentage source and the appended API storage records are
unchanged upstream files. The 8,437 Wasm comparisons passed again.

### Container sizing

The box constructor now computes logical insets, fixed and intrinsic
limits, ratio transfers, definite state, and per-axis basis and alignment.
It publishes only after both axes and the ratio check pass. The harness
compares 341 additional outputs from BoxGeometry::new. An infinite
aspect ratio first produced `1099511627777` in the probe where Rust
expected `1099511627778`. I had subtracted one from a unit diagnostic.
The two tables order saturation and division differently. gd_unit_error
now maps symbolic names. A mutation reproducing the off-by-one failed.
All 8,778 comparisons passed and 31 changes were detected. Another
ambiguous mutation anchor (`b: p.second)`) interrupted a combined
check. The harness now requires a unique match before harvesting.

gd_resolve_value and gd_resolve_box_value temporarily supply API
lengths for Auto, Px, Percent, authored percentages, keywords and
stretch. Authored arithmetic uses the vendored layout implementation.
Only Calc needs the caller's table result. The focused container checks
do not cover expression trees. Margin and padding values and the frame's
borrowed storage slots remain inputs at this boundary.

### Grid item construction

Measured and synthetic replacements, both writing orientations, measuring
with the second axis absent, explicit stretch, block-to-inline ratio
transfer, max/min constraints and auto margins added 1,079 comparisons.
Both the isolated and combined runs rejected all 38 seeded changes and
passed 9,857 geometry comparisons on three laser test arms and Wasm.
The item constructor computes child offers, bases, flags, fixed sizes and
ratio-block size. The frame supplies resolved margins, edge status and
Calc results. None of the box or item constructors yet substitutes for
the Rust constructor in the integrated run.

### Natural-height checks

The 44 additional tree cases compare both the hinted item decision and
the private box decision with the exact remaining child budget. They
include widths 64 and 65, depth exhaustion, fixed heights, out-of-flow and
measured children, wrapped column flex and nested row track sizing. K
visits siblings in order with a 65-slot stack and reserves the sibling
count before descending. Both row lists use pre-order tags with the API
basis flags. Rust supplies the borrowed tree view, length replies and
source flags. The scratch Rust module adds a visibility wrapper to call
natural_box without altering the original implementation. The prototype
uses a breadth-first capture of the fixture. Its cost may exceed a
bounded request on a live tree. No end-to-end performance claim covers
this prototype. All 9,901 comparisons passed the three K test arms and
Wasm, and the checks detected 44 mutations.

### Reconciling the first staffed groups at e1c90be60

The incoming geometry draft used unresolved gd_flag and gd_no_fixed calls.
I kept the tested implementation and removed the duplicate modules,
runner and percentage snapshot. The new Rust harvest also checks the 449
captured style inputs against today's pinned Rust, then passes them through
the three native arms and Wasm. All 10,350 comparisons agreed and 44
seeded changes failed. The lead's shared record hash is unchanged.

The stopped placement group contributed line and repeat logic. On Python
3.9 the original line check stopped with `TypeError: zip() takes no keyword
arguments`. The replacement validates arity before constructing the call.
The checks passed 156 edge and 54 repeat vectors and caught 13 mutations.
The API and grid remain responsible for answering gap, geometry and
breadth requests. The grid tests now exercise the K repeat plan together
with K names. The combined overlay also installs the tracks adapter, its
two read-only calculation accessors and the sizing session. The resulting
five replacements plus fourteen geometry helpers passed all 65 grid and
192 enabled block tests, with 21 ignored in block.

Both active groups' standalone builds reported `LSR0101 unknown type
LuResult` and `LSR0101 unknown type LuWide` after the unit type split.
Staging the declarations before the library restored their builds. The
tracks harvest then failed with `ld: multiple errors: could not parse
bitcode object file ...libexact_layout_grid.rlib`. The lead stages the
thin LTO flag on macOS. See LEAD-NOTES.md for the requests to each writer.
The first joint owner build parser assumed an ok field and raised
`KeyError: 'ok'`. Owner builds now check the owner and Lean mode directly.

### Layout dependencies and compiler update 2

The local non-Calc evaluator, intrinsic keyword arithmetic, scroll area,
border, gutter and sizing calculations now use the unchanged layout API
at e1c90be60. As in the live API, lengths supply a Lu diagnostic and
the grid maps it into the La order. The caller still supplies results
for its borrowed Calc table and resolved TRBL margins. The stretch
helper consumes those already resolved margins. The API accepts authored
sides, so calling its full resolver here would evaluate them twice.

The compiler changed during a combined pass. The previous expected
tiny-arena failure instead printed `1/1 passed (Native -O3 == ASan/UBSan
== Pilot)`. The check now requires success for the refusal assertion.
The main named-lines owner independently enforces its logical limit.

### Integrated 16-item baseline

The five-module overlay also calls K for placement edges and extents.
The same driver creates a 4 by 4 grid for both implementations and
checks the final geometry and credit checksum on all 15 pairs. It links
each grid with the same layout crate. The two extra accessors only read
the private fields used for the adapter. The pinned shipping grid source
is the Rust comparison. Both builds use rustc -O, abort and thin LTO.
K uses Lean release archives and includes the session and call overhead.

The [initial paired samples](oracle/baselines/initial-join/joined-solve.csv) show 22.50% slower median
elapsed time with the K replacements, with ranks 4 and 12 at 20.97% and
30.80%. The Rust repeat control ranged from -10.81% to +28.38% at those
ranks. The shared host was busy. Median peak process RSS was 3,883,008
bytes in both arms, three launches each. This result supports retaining
Rust. Recheck the integrated workload after profiling the session calls
and table serialization. See the [initial summary](oracle/baselines/initial-join/joined-solve.json).

### Mutation checks and placement ownership

The placement session now owns both the hash buckets and the words for
occupied cells. The native overlay uses this session for the original
64-cell probe test and for the active mark, probe and clear phases. The
new overlay passed 65 grid tests and 192 enabled block tests. See
[the placement study](place/research.md) for the limits of this slice.

The separate kmutate loop uses committed vectors in a copied workspace.
A full 4,000-name Pilot walk took 224 seconds before the first fault.
For the fault loop only, the harness runs every names test through the
optimized native entry. The default check still requires all three
arms. New direct tests check the exclusive 32-bit area endpoints, invalid
row lengths, a short metadata snapshot and debug order. The session
test merges both a longer and a shorter extent into the same owner.

A change to the sideways-lr normalization left ordinary margins unchanged.
The new stretch vectors use opposite signed margins near saturation. The
first subtraction saturates and the second changes the result. The
original layout resolver selects top before bottom independent of RTL.
The API handles padding insets directly. Removed two uncalled helpers
for selecting a length and forwarding that inset.

The first complete runner after the compiler update also exposed stale
Cargo fingerprints in the standalone sizing adapter. It failed with
`ld: symbol(s) not found for architecture arm64` for the GdSizing
methods, including method13. A fresh target for the joint overlay passed
all tests. The staged sizing script now gets a separate Cargo target.
This does not change any Rust input, assertion or K implementation.

### Integrated rerun with the occupancy owner

The same drivers ran again at 3514415a1, on the compiler identified by
the update 2 deployment note and resolved with git rev-parse from
origin/compiler-next. At the time of measurement, the environment still
printed the preceding pin. The arena regression check confirmed the new
behavior. The host was shared. Each row gives the paired change in time
for K, rank 4 through rank 12 of 15, and the median peak RSS of three
separate process launches in bytes. Lower is better.

| Workload | Change | Ranks 4 to 12 | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| [Repeat template and lookup](oracle/baselines/before-record-calls/oracle/repeat-template.csv) | -26.87% | -30.08 to -12.61% | 3080192 | 2736128 |
| [Block edit](oracle/baselines/before-record-calls/oracle/block.csv) | +10.07% | -5.73 to +30.30% | 5095424 | 5144576 |
| [Alignment](oracle/baselines/geometry/alignment.csv) | +204.07% | +110.03 to +208.84% | 2605056 | 2605056 |
| [Geometry substitutions only](oracle/baselines/geometry/solve.csv) | +5.68% | +4.15 to +6.24% | 3817472 | 3866624 |
| [Joined grid solve](oracle/baselines/occupancy/joined-solve.csv) | +26.29% | +15.75 to +33.77% | 3817472 | 3833856 |

The [line call](oracle/baselines/occupancy/line-placement.csv) took 144.32% longer at the median
of ten pairs. It includes the ABI transition. The integrated solver
compares the same 16 children, work credit and final geometry. The joined
run still includes the Rust phase machine. Profiles and a parity result
are outstanding. Keep Rust in production.

### Supplemental fault sample

[kmutate output](oracle/mutation-sample.tsv) covers all 22 production
files under names, geometry and place. Four faults per file, seed 1,
produced 87 refusals and one equivalent change. The [reason](mutation-survivors.tsv)
is that conversion of the exact clamp value is the same as returning
the clamp. The sample supplements the deterministic faults checked on
every run. It is not exhaustive. Two staffed groups maintain separate
mutation suites.

This historical sample used four edits per file and one worker with
seed 1. The commands below ran in disposable copies. The owner command
also ran the Rust probes, stress checks and lifecycle cases. For changed
inputs use the [current driver](README.md#mutation-checks).

| File | Command |
|---|---|
| names/owner.lsrk | python3 oracle/recheck.py owner |
| Other names sources | python3 oracle/recheck.py names |
| Geometry sources | python3 oracle/recheck.py geometry |
| place/owner.lsrk | ./place/check.sh owner |
| Other place sources | python3 oracle/recheck.py place |
| tracks/owner.lsrk | python3 oracle/provider_check.py tracks owner |
| tracks/math.lsrk | python3 oracle/provider_check.py tracks owner && python3 oracle/provider_check.py tracks replay |
| tracks/planned.lsrk | python3 oracle/provider_check.py tracks replay && cd tracks && python3 oracle/fault.py planned |
| Other tracks sources | python3 oracle/provider_check.py tracks replay |
| sizing/owner.lsrk | python3 oracle/provider_check.py sizing owner |
| Other sizing sources | python3 oracle/provider_check.py sizing replay |
| support/owner.lsrk | ./support/check.sh owner |
| Other support sources | ./support/check.sh replay |

The [staffed file sample](oracle/provider-mutation-sample.tsv) rejected
54 out of 56 changes on the 14 current files after adding tests.
Earlier versions of the providers rejected a sample of 60 on 15 files.
The new join removed sizing/track_math.lsrk. Two surviving changes at
the flex fraction floor and distribution cap return exactly the same
values at equality. The first changed the low limb comparison. I recorded
the actual comparison from the mutated copy to distinguish it from the
other less-than sign on the same line. Both explanations are in
[the survivor list](mutation-survivors.tsv). The initial survivors
exposed missing cases in implicit lookup, indefinite lengths, NaN
comparison, division preconditions, freeze and contribution progress,
sticky bits and session contracts. The 12 halfway and adjacent values
compare K conversion with a direct Rust u128 cast. The tracks owner test
uses separate plan and span handles for each of 124 recorded transactions,
compares actions and drains the results. The sizing owner test adds
malformed lengths and simple-track queries to 96 lifecycle sequences.
The independent samples cover 36 production files across the five groups.

## Placement through the joined solver

The [placement study](place/research.md) describes ordering, cursor
state, failure, cancellation, publication and the standalone comparison.
The six-module native overlay at c8feb31a0 bypassed named_lines, style,
repeat, placement, tracks and sizing. The Rust frame supplies API events
and consumes the published output. The private occupancy probe test
runs intact against the owner. In the standalone differential, 69 traces
add 5,492 transitions to the earlier line, repeat, extent and occupancy
cases. Two allocation cases exhaust different arenas. All 472 tests
passed on all three arms. The generated owner replay passed 243 sequences.

The original brief lists 15,726 lines. Counting newline characters in the
22 pinned files gives 15,704. Each path has one fewer line than in the
brief. Coverage now uses the file counts, consistent with the two staffed
handoffs. The original group and path columns from fadf26ac5 are hashed
independently of readiness and staffing. A deliberately reassigned path
failed the inventory check.

The native owner verification initially failed after merge 95645d51d
because sizing had replaced its local track math with calls to
gd_add_fr_weight and the stage helpers. The owner build now includes
both tracks/math.lsrk and tracks/stages.lsrk. The new common percentage
implementation needs core_power.lsrk as well. Without it the standalone
replay reported LSR0102 on LA_LENGTHS_NO_STD and la_lengths_core_fraction.
Both groups now put new evidence under CARGO_TARGET_DIR. Each run gets a
fresh target, and the root takes the resulting counts only from that run.
The supplemental check also tests the stage 2 fit-content ceiling once
the first cap is exhausted. All 222 tracks and 91 sizing tests passed.

### Paired measurements at c8feb31a0

| Workload | Median change | Ranks 4 to 12 | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| [48-child placement](oracle/baselines/before-record-calls/place/oracle/placement.csv) | +71.08% | +7.06 to +84.55% | 3096576 | 3031040 |
| [16-child grid solve](oracle/baselines/placement/joined-solve.csv) | +32.89% | +30.61 to +34.16% | 3817472 | 3915776 |

Peak process RSS is in bytes, median of three launches. For the joined
solve, the [Rust repeat control](oracle/baselines/placement/joined-solve.json) changed by
-0.74% at the median. The machine was shared. The checksums include
geometry and charged work for all 128 solves per arm per pair. The
placement sample includes both order restoration and the copy into
the Rust frame. It uses 512 placements per arm per pair. These results
leave a regression on both workloads. Keep shipping Rust. Recheck the
transfer costs when the frame can borrow the published K entries.

### Updated tracks input and bounds checks

Commit f785e2012 adds bounds on table slots and requested tracks and
checks signed multiplication and division before reporting a Rust
arithmetic failure. The two-session replay now probes just below and
exactly at the requested count boundary. The first harvest failed on
`AssertionError: oracle/vectors.tsv differs from fresh output`. The
7,480 earlier rows were an exact ordered subsequence of 7,543. The
[63 extra rows](oracle/extra-tracks.tsv) record the zero-based insertion
locations and the new Rust results. Staging checks the original digest
before insertion and the full digest afterward. The group still compares
all bytes against a new invocation of the Rust harness.

Both new private track tests and the expanded input run on native and
bounded Wasm. Four more boundary probes bring the extended tracks replay
to 229. One tests an addition outside a comparison. Its first term is
1 + 2^-30 and its second is -1. A premature f32 conversion of the first
term would lose the residual. That fault and the removal of the count
guard both survived the initial sample, then failed the extended checks.
The [placement stress run](place/oracle/stress.json) separately compared
4,096 complete walks through both child iterator variants.

The first placement mutation run after adding gd_place_after stopped on
`AssertionError: if i.tag==3: return 2`. That fragment also appeared in
the scan. Both axis mutations now target the indented scan branch alone.
The release build after the tracks merge recorded 1,674 approved and 700
residual sites in the production join. The latest integration uses the
same tested layout snapshot as c8feb31a0. Upstream later added a bad-ID
diagnostic to the API length resolver. The grid join uses the earlier
snapshot with validated IDs. The shared types are identical.

The [joined sample](oracle/baselines/track-bounds/joined-solve.csv) at 737ee4492 showed
+33.75% median elapsed time, with ranks 4 and 12 at +14.42% and +55.87%.
The Rust control changed by -0.02% at the median. Median process peak
RSS was 3,850,240 bytes for Rust and 3,915,776 for K. The [raw RSS
values](oracle/baselines/track-bounds/joined-solve.json) include three launches per arm. Keep
the same decision on adoption.

### Native geometry bounds

The joined adapter now calls K for cyclic baselines, stretch clamping
and fit width. The API resolves raw lengths and padding. K selects the
physical height axis and decides whether a baseline is cyclic. K owns
the bound order, keyword handling, gutter adjustment, clamping and
choice of diagnostic. The earlier scalar fixture used -1 and -2 to mean
missing and failed. Both are legal raw sizes. An independent status
nibble per reply carries presence or the diagnostic and leaves all
32 value bits available. Zero remains a valid diagnostic tag.

The first replay of the new signature with the old vectors stopped at
`AssertionError` on `len(labels)==len(args)`. Reharvesting preserved
every old result in order within its operation. Six new combinations
exercise both fit and clamp with raw -1, raw -2, NaN, infinity and two
competing failures. The test now builds the actual native geometry
adapter and requires its entire output to equal the Rust harvest. This
checks the adapter's projection and result conversion in addition to
the direct K replay. All 3,046 rows matched, covering 10,372 comparisons.

The remaining geometry integration needs two loans. The public Rust
AspectRatio in layout/api/src/ratio.rs has private width and height.
An accessor in the API overlay could supply both authored words to the
frame. The frame must also lend the live tree to the natural-height
walk. Copying the unbounded test tree before the 64-child decision
would break its work bound. Keep these paths at rung 2.

The d45a2a5d3 API changed malformed calculation ID handling. A scratch
snapshot containing its percentage, calculation and resolve sources
passed the Rust-independent build, all 22 geometry groups at the
previous boundary and the 229 and 91 extended provider checks with
124 and 96 owner runs. The integration keeps the tested 95645d51d
snapshot. The frozen layout types match both revisions.

The clean combined check uses the archive at 737ee4492. The later
track precision case and the bounds adapter extend its test inputs.
The follow-up rebuilt the native owners, verified the imports and
joined archive, reran the entire geometry check and both provider
suites, and ran the combined grid and block tests in a new Cargo
target. The original checks for names, tracks, placement and sizing
use identical production sources. The track extension adds one test
to the earlier 228, and the geometry extension adds three calls to
the earlier fourteen. The two additional ignored cases also ran on
the combined overlay and the Rust tree. The cancellation case passed.
The incremental case reported ``assertion `left == right` failed: uncached seed 1`` on both. The [two printed trees](tracks/oracle/uncached-seed-1.txt)
were byte-identical between runs, with SHA-256
`02dd653b6d47f69036308b46e6ecb43d84a9a0cbff1f68cd2c48bf314460cead`.

| Workload with the new geometry adapter | Median time change | Ranks 4 to 12 | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| [Alignment](oracle/baselines/before-record-calls/geometry/oracle/alignment.csv) | +210.18% | +209.40 to +222.27% | 2572288 | 2572288 |
| [Geometry only](oracle/baselines/before-record-calls/geometry/oracle/solve.csv) | +7.58% | +5.62 to +13.38% | 3801088 | 3817472 |
| [Joined solve](oracle/baselines/geometry-bounds/joined-solve.csv) | +35.52% | +33.51 to +36.12% | 3866624 | 3948544 |

These are 15 alternating pairs with three peak RSS launches per arm,
in bytes. The median Rust controls changed by +0.01%, -0.73% and
-0.38%. The integrated checksum was 497889993107205888 for each pair.
The regressions still rule out adoption.

## Support and updated tracks at 57ddbe47c

The lead reserved the support row at 00835e5b2 after checking that
the directory was absent on the integration branch. Its four clients
are lane_updates, patch, simple and frame. The group uses only the
frozen grid and layout records at those boundaries. [The support
study](support/research.md) describes the 832-byte intrinsic stack,
leaf requests, frame reset masks and hold ownership. Its seven K files
total 552 lines. The overlay now replaces every function in the Rust
support module. The frame keeps the original exchange structs and
applies reset actions to its own storage. The layout API still owns
memoization, resolution of lengths and actual fragment retirement.

The new tracks implementation calls the layout API calculation walker.
It includes all 7,543 expected answers, so the combined check no longer
inserts the 63 rows from the incomplete handoff. It now reads the
evidence just written beside the staged track sources. Sizing writes
into an isolated Cargo target. Its script still needs the core_power
input before percentage. Removing both groups' staging at once produced
a Lean verification failure on the sizing join. Restoring that input
for sizing gave 376 approved sites and 149 residual for its owner.

The first run of the extended tests stopped at
`[LSR0102] unknown K function gd_track_calculation`. The precision test
now calls la_resolve_comparison with the same seven-word entries and
requires the same binary64 residual. The owner checks both requested()
and requested_in(count), including the first short loan. All 233 extended
tracks tests and 124 transactions passed. Sizing passed 91 extended
tests and 96 transactions. The initial plan mutation run accepted two
faults on the rollback loop. Adding the staffed group's allocation
refusal and retry test to that command rejected both. The refreshed
[lead sample](oracle/mutation-sample.tsv) and [provider sample](oracle/provider-mutation-sample.tsv)
cover 43 files with 169 rejections and the [same three equivalent
changes](mutation-survivors.tsv). These are four faults per file. The
separate tracks audit covers 288 changes and classifies ten as
equivalent under its calling protocol.

The [joined adapter probes](oracle/handoffs.json) found identical results
in all 2,396 sizing and placement rows, 56 pool cases and 35 release
traces. The grid suite ran 65 tests and block ran 192 by default.
Of the 21 ignored block tests the cancellation case passed on both
trees. The incremental case failed again with the same seed and
identical dumps. We did not run the other 19 ignored tests.

| Workload | Median time change | Ranks 4 to 12 | Median Rust RSS in bytes | Median K RSS in bytes |
|---|---:|---:|---:|---:|
| [262,144 placement decisions](oracle/baselines/before-record-calls/support/oracle/columns.csv) | +188.05% | +176.91 to +235.63% | 2490368 | 2506752 |
| [128 solves, 16 children each](oracle/baselines/before-record-calls/oracle/joined-solve.csv) | +37.91% | +35.77 to +39.07% | 3866624 | 3964928 |

Each row includes 15 alternating pairs. The three process launches per
arm include runtime and bindings. The joined Rust control changed by
-0.27% at the median with ranks 4 and 12 of -3.50% and +0.27%.
The joined run compares both solvers with the same API and checks the
same output hash as before. Tracks and support changed between
measurements. The difference from the previous joined median cannot
isolate the cost of either group. A separate profiling pass should
measure argument conversion and dynamic owner calls in the integrated
solver. Rust remains in production.

### Dependency experiment

The frozen API record file still matches upstream. On a separate copy
with the new unit and length sources, the declaration check rejected
duplicate LA_LENGTHS_NO_STD and la_lengths_core_fraction. Removing
core_power from that join exposed five missing base calls, base_fmax,
base_fmaxf, base_fmin, base_m_pow and base_powi. The API lengths
manifest now includes base snapshot 005 selection, integral, fused,
cube and power. Adding those five unmodified modules first built the
new joined library without a Rust tree, with 2,050 approved sites and
810 residual. The recorded replay and timings use the pinned layout
sources. Updating the dependency in place would break the standalone
tracks manifest, which still requires core_power.lsrk.

### Authoring and performance review

[observed] The [native record import RFC](../../../../llp/0040.001.000-native-record-imports.rfc.md)
fits the grid schema. Direct imports worked for every public record.
Passing one to a function in another file failed LSR0203. The support
group consequently keeps its state private in the production join and
lends slices across the adapter boundary. FixedArray.take_mut(9) failed
LSR0107. Applying as_mut_slice() first passed native, sanitized and
Pilot checks. This case needs a diagnostic example and no syntax change.

[inferred] The existing [record loan study](../../../../llp/0038.003-record-loans.rfc.md)
and [owner result RFC](../../../../llp/0035.001-owner-value-results.rfc.md)
are relevant to the 32 input words and the hold ID encoding. A typed
reply would make it harder to interchange status, index and generation.
The Rust layout of an arbitrary style is unsuitable for a loan. Any
experiment must retain checked offsets, the generation and the
end-of-call lifetime. A fragment identifier conveys an obligation to
release. A value-result conversion must preserve a single transfer even
when the callee refuses a subsequent operation.

[observed] The optimized Rust comparison uses the shipping private
placement function. It can inline across the call, while the K arm
crosses a generated boundary and packs nine words on each iteration.
The joined comparison builds both grids with the same Rust flags and
layout API. Every arm consumes a matching checksum. The 16-item case
exercises more than support and cannot attribute its regression to
the new code. The guard trace also uses a synchronous recording arena
and does not measure delayed retirement cost.

[inferred] A useful follow-up is to profile a whole row of column
decisions inside one K caller, comparing it to the same loop in Rust
and to both current dispatch paths. Keep the original stop point at
the first invalid placement and the same ownership and charge checks.
Measure the extra live bytes for any proposed batch. Do not infer an
improvement from fewer calls alone. The lane excludes reviewers, so
this assessment has no independent panel or rung 4 claim.

## Compiler 2f0700f0 and sizing follow-up

A compiler rollout overlapped the aggregate run at 0e1102dd5.
Tracks recorded compiler 378c10b8 while sizing found 2f0700f0. That
mixed run was stopped and excluded from the totals. Merge 9a723f226
also supplied a new sizing owner and extended the axis adapter.
GdSizing returns request_line presence separately from the signed
payload. It checks wide indices before narrowing and accepts three or
six words in read. The extended tests passed 96 replay cases and
96 owner lifetimes. Sizing now lists the power helper in its own
join. The lead stages the original vendor tree unchanged.

### Record imports revisited

The declaration-only shared.lsrk passed laser check. The runner generates
a sibling with one identity function per record. Each takes and returns
a record by value. A third module constructs each record, passes it across
that boundary, then checks every field against its input. All 30 types
and 198 fields passed optimized native, forced sanitizers, Pilot and a
compiled Wasm module running in Node. The combination replaces the
earlier scalar-only check. The edge consumer takes GdLine directly now.
The declaration hash, names, field order and offsets are unchanged.

The editable Pair experiment failed LSR0203 with the requirement for
read-only inputs and no projections. An imported bool or record-valued
field still gave "public record fields require a fixed-width integer".
An owner importing a simple Pair still gave "experimental native options
require a standalone native K module with --emit-abi". The examples are
in BLOCKERS.md. These limits keep the ordinary production owner join.
The aggregate native archive retained 1,964 approved and 805 residual
sites. Three updated source files received fresh four-fault samples.
The equality case for the signed count clamp is still equivalent.

### Matched Rust comparisons after the rollout

[observed] The run used 793aebcc1, compiler 2f0700f0 and rustc 1.100.1.
The [native adapter](oracle/baselines/pre-lanes/handoffs.json) retained 65 grid and 192
enabled block passes with zero failures. The extra ignored incremental
test still failed on both trees. All 2,396 adapter comparisons, 56
frame probes and 35 release traces passed. Both placement versions
completed 3,637 trees and refused 459 in 478,914 matching calls.

| Workload | Median K time change | Paired ranks 4 to 12 | Median Rust control | Median peak RSS bytes, Rust / K |
|---|---:|---:|---:|---:|
| [Repeated names](oracle/baselines/sections/8306c3449/repeat-template.csv) | -20.09% | -24.23 to -17.13% | +17.60% | 3063808 / 2736128 |
| [Block edit](oracle/baselines/sections/8306c3449/block.csv) | -0.01% | -14.15 to +21.84% | -1.45% | 5111808 / 5177344 |
| [Alignment](oracle/baselines/sections/8306c3449/alignment.csv) | +207.89% | +177.18 to +208.93% | +0.04% | 2572288 / 2572288 |
| [Geometry solve](oracle/baselines/sections/8306c3449/solve.csv) | +7.41% | +6.98 to +8.34% | +0.08% | 3801088 / 3817472 |
| [Placement](oracle/baselines/sections/8306c3449/placement.csv) | +71.75% | +63.13 to +91.03% | -1.58% | 3063808 / 3031040 |
| [Column selection](oracle/baselines/sections/8306c3449/columns.csv) | +186.41% | +163.90 to +187.63% | -0.01% | 2490368 / 2506752 |
| [Joined solve](oracle/baselines/pre-lanes/joined-solve.csv) | +37.51% | +36.23 to +52.17% | -0.80% | 3817472 / 3964928 |

Each row has 15 alternating pairs and three RSS samples per arm.
The 105 pairs preserved their respective checksums. Joined and
geometry-only solves both returned 497889993107205888. The separate
[ten line-placement pairs](place/oracle/bench.csv) took 144.06% longer
at the median. These measurements include transport.

The two group benchmarks ran in isolated copies, preserving the other
writers' files. The [tracks comparison](oracle/baselines/providers-2f0700f0/tracks.json)
used 524,288 calls. K changed by +122.95% at the median of 11 pairs
with ranks 3 and 9 of +72.42% and +163.18%. Both median peak RSS
values were 2,480 KiB. The [sizing comparison](oracle/baselines/providers-2f0700f0/sizing.csv)
ran 2,000 jobs per sample with one-credit polls. Median K time changed
by +30.52% with ranks 3 and 9 of +7.09% and +239.89%.
Median peak RSS was 3,735,552 bytes for Rust and 3,751,936 for K.

[inferred] Keep Rust. Repeated names ran faster in this sample but the
same-implementation control moved by 17.60%. The block edit was noisy.
The joined solve regressed in both compiler runs. We changed the
compiler and the sizing owner together, so the change between the
two joined medians cannot be attributed to either alone.

### Verification

The [clean run](oracle/baselines/pre-lanes/evidence.json) used GRID_CHECK_JOBS=2 after the ordered
production build. Each replay wrote to its own group directory or
isolated stage. The six groups passed 961 test functions on each of the
three test arms and rejected 270 fixed mutations. An independent build
of all lead libraries and the tracks and sizing owners used a nonexistent
Rust source path. The audit matched the production hashes, mutation
lists, group pins, oracle results, handoffs and 22 coverage rows. The
final fetch at 03:40 Pacific found no further integration changes.

## Grid lanes on compiler 2f0700f0

[observed] The [previous handoff](oracle/baselines/pre-lanes/handoffs.json)
covered seven Rust modules. The [new one](oracle/baselines/pre-updates/handoffs.json) covers
eight. The grid lanes adapter retains the incremental module, the API
child walk, typed geometry and publication handles. The K owner stores
the pending discriminator, ordered nodes, track drafts, running depths,
eligibility flags and accumulated layout. It selects the API operation on
each dispatch. A matching child reply is consumed before another charge.
An owner refusal prevents future dispatch until destruction.

The capture ran all eight pinned cases and additional arithmetic limits.
The 12,946 calls yielded 2,111 distinct input and answer rows. The 65
unmodified grid tests passed in the scratch overlay, including all eight
lanes cases. The 192 enabled block tests passed. Rechecking two ignored
tests gave one pass each and the same failure on uncached seed 1. The
[extra comparison](oracle/baselines/pre-updates/mixed.json) matched all 1,024 canonical
trees, container sizes and child geometries for 512 seeds under budgets
1 and u32::MAX. It varies track counts through 63, 64 and 65, batch
sizes through 31, 32 and 33, axis, RTL, spans, order, relative offsets,
absolute positioning and intrinsic sizing. The same seeds run through
shipping Rust and the complete overlay. The timing harness separately
compares 128 canonical results per budget before taking any timings.

### Paired measurements with grid lanes

The helper tests 262,144 picks per sample. The full jobs build 128 trees
with 16 items apiece, including fixture creation and result traversal.
Both sides compile the same API and original solver or adapter using
rustc 1.100.1 with optimization, panic abort and ThinLTO. The equivalent
Rust path is the pinned shipping source. Alternating the first arm for
15 pairs and repeating Rust for a control gives the following results.
Ranks 4 and 12 describe uncertainty in the median paired change.
RSS is the median process peak across three additional launches per arm.
The host was shared with the combined verification.

| Workload | Median K time change | Paired ranks 4 to 12 | Median Rust control | Peak bytes, Rust / K |
|---|---:|---:|---:|---:|
| [Waterfall pick](oracle/baselines/sections/ac5aa9e06/waterfall.csv) | +264.47% | +238.11 to +367.34% | -4.03% | 2490368 / 2506752 |
| [Lanes with one credit](oracle/baselines/pre-updates/lane-resume.csv) | +144.86% | +138.54 to +173.85% | -0.46% | 4161536 / 4308992 |
| [Lanes with full budget](oracle/baselines/pre-updates/lane-cold.csv) | +26.14% | +24.99 to +26.79% | +0.36% | 4079616 / 4079616 |
| [Ordinary joined solve](oracle/baselines/pre-updates/joined-solve.csv) | +35.91% | +33.11 to +38.53% | -1.08% | 3883008 / 3964928 |

[inferred] Keep Rust in production. Timing includes the conversion of
the occupancy callback to bytes. Full-budget jobs can use the existing
incremental solver. The one-credit path exercises the owner. The
difference between those timings cannot isolate the cost of preemption.
The ordinary joined solve is a control workload for edits outside lanes.

### Owner ergonomics

[observed] A free K function can receive signed i64 slices. The
[owner version](lanes/oracle/signed-owner.lsrk) reported an unsupported
slice or mode. Encoding the same bits as u64 allowed the production
owner to build. The [read-only arena experiment](lanes/oracle/loan-depths.lsrk)
failed with LSR0107, unknown Arena method as_slice. The frame copies
depths and occupancy into fixed arrays for the existing slice algorithm.

#### Sub-RFC for signed owner parameters

Accept Slice[i64] and edited Slice[i64] using the existing u64 ABI checks
for length, alignment, lifetime and aliasing. Preserve the signed type
through the generated host signature. Require tests at both extrema,
an empty loan and overlapping inputs and outputs.

#### Sub-RFC for temporary arena reads

Permit a read-only view of a scalar arena's initialized prefix until the
end of the current call. Reject mutation, growth, retirement and escape
during that loan. A useful test would pass the depths of 65 tracks to
the same selection routine used by an incremental solve. Compare the
cost including any data layout change, since the current arena stores
each depth in a record with its own base and limit.

The lane brief excludes agents, reviewers and remote commands. No
design panel was convened. These proposals are unreviewed.

### Separate buffer experiment

The frame constructs a 4,096-element i64 array and a byte array before
the shared picker runs. Together they have 36,864 bytes of logical
capacity per call. A [scratch change](oracle/baselines/small-lanes/size64.patch)
adds a separate 576-byte path through 64 lanes. Both use the same
selection code. This is a bound on the arrays in the source. Actual
stack layout and bytes written depend on compiler optimizations.

[observed] The candidate passed the same 100 tests on all three arms,
the six owner traces, the [1,024 integrated cases](oracle/baselines/small-lanes/mixed.json)
and the original comparisons. Its [one-credit jobs](oracle/baselines/small-lanes/lane-resume.csv)
ran 119.55% slower than Rust at the median. The [full-budget path](oracle/baselines/small-lanes/lane-cold.csv)
was 24.86% slower and [ordinary grid](oracle/baselines/small-lanes/joined-solve.csv)
38.47% slower. The wide variation in the Rust control makes separate
runs a poor way to estimate the difference between the two K builds.

For the [direct comparison](oracle/baselines/small-lanes/direct.csv)
I compiled the same timing harness against the two release libraries.
Each process warmed up with 128 solves, then ran five timed batches of
128. The [driver](lanes/oracle/profile.py) alternated order over 31 pairs
and repeated the original as a control. The median paired change was
−2.53%, with ranks 10 and 22 of −6.90% and +1.71%. The same-code control
changed by +4.79%, with the corresponding ranks −2.54% and +9.62%.
Both arms returned the same checksum in every pair. Median peak RSS in
the separate budget-one samples was 4,308,992 bytes for the original
and 4,292,608 bytes for the candidate.

[inferred] Keep the original picker. The direct comparison includes zero
and the additional path duplicates the conversion loop. A bounded loan
from arena storage would avoid the temporary copy and give a more
informative next comparison.

### Follow-up on the geometry adapter

[observed] The [live tree experiment](oracle/baselines/natural-loans/README.md)
uses a bounded request and reply protocol. It preserved all 3,046 adapter
rows and 10,372 comparisons on each target including Wasm. The 44
natural-height rows now exercise both the complete table and a sequence
of partial tables. It rejected 48 fixed mutations plus four sampled
changes. Native integration passed all 65 grid and 192 enabled block
tests. The additional ignored tests gave the same outcomes as the main
build. This experiment has separate evidence and adds no coverage rows.

| Helper | Median time change | Paired ranks 4 to 12 | Median Rust control | Peak bytes, Rust / K |
|---|---:|---:|---:|---:|
| [Item with hints](oracle/baselines/natural-loans/natural-item.csv) | +5236.04% | +3593.93 to +5687.23% | 0.00% | 2850816 / 2867200 |
| [Bounded walk](oracle/baselines/natural-loans/natural-walk.csv) | +2792.36% | +2713.89 to +2860.05% | −0.86% | 2834432 / 3063808 |

[inferred] The live projection is possible with the current API. Replaying
the visited prefix on each reply adds repeated work, while even the
early hint path allocates tables and requests node facts. These two
measurements cannot separate those effects. Keep this variant isolated.
For the next experiment, preserve a bounded traversal stack across
requests and ask for the hint before allocating the full node view.

### Retaining progress in the natural-height walk

[observed] The [second projection](oracle/baselines/natural-loans/resumed/README.md)
accepts a final hint before allocating a table. K keeps the current node
and unspent credit in a 197-word stack. Each call resumes at the same
node after its missing facts arrive. The adapter loans that stack back
unchanged. The three native test arms and Wasm preserved the original
geometry answers and credit. The designated tests rejected all 51
fixed mutations.

The [item check](oracle/baselines/natural-loans/resumed/natural-item.csv)
took 4.5 ns per call at the median, against 1.3 ns for Rust. The
[walk](oracle/baselines/natural-loans/resumed/natural-walk.csv) took
817.2 ns against 156.3 ns. The first implementation measured 70.5 ns
and 4,238.8 ns for K in separate runs. These numbers include allocation
and the generated adapter. The two K versions used identical inputs
and produced the same checksums. They were measured at different times
on the shared machine.

[inferred] Retaining progress and asking for the hint early helped.
The measured ratios still rule out adoption. A direct K tree provider
would remove repeated projection calls and let the solver borrow styles
already in K. Keep both experiments separate from the main overlay.

### Merge aa1a78cb3

[observed] The sizing runner changed its Wasm linker argument and
mutation worker count. No production K changed. The clean archive of
85a06f3cb on compiler 2f0700f0 reproduced the [aggregate evidence](oracle/baselines/pre-updates/evidence.json)
from b8c675e16 byte for byte. Across seven groups, 1,061 tests passed
per arm and the checks rejected all 284 fixed mutations.
The separate sample still accounts for 196 rejections and
[four equivalent changes](mutation-survivors.tsv) across 50 files.

All 65 grid and 192 enabled block tests passed. Block skipped 21.
Of the two additional ignored tests run explicitly, cancellation passed
and incremental reuse failed at uncached seed 1 in both implementations.
The [agreement on the tree dump](tracks/oracle/uncached-seed-1.txt)
does not resolve that failure.

## Incremental lanes on 2f0700f0

[observed] A clean build of cd60d8fde reproduced the previous
[eight-module evidence](oracle/baselines/pre-updates/evidence.json).
The 04:41 Pacific fetch found no new changes. The lead then reserved
lane_updates, which supplies simple and frame. Patch also supplies
both. The lanes and support adapters already exposed the input needed
for a checkpointed solve.

The [continuation](lane_updates/trial.lsrk) owns 240 signed words for
one synchronous trial. The host supplies a stack loan, 1,920 bytes.
K keeps up to 64 depths, widths and track origins and consumes typed
replies one at a time. The API stores the child list, checkpoint
directory, lane records, fragment arena and observation sink. K selects
the dirty interval, validates the prefix and overlay geometry, restores
the saved depths, and either asks for a child or moves a clean child.
A matching cursor, occupancy mask and all depths permit early exit
after the dirty range. K returns the charge and controls publication
and retry. No draft record becomes the previous record on a decline.

### Failures and regression tests

The first native append attempt failed in the arena. Reading a child
list with FragmentArena.with and calling clone_prefix inside that
closure tried to retain children while the arena was still borrowed.

```text
tx_append_one_is_o1_and_matches_cold_layout_bit_for_bit
layout/api/src/fragment.rs:715:20
RefCell already borrowed
layout/api/src/fragment.rs:774:20
RefCell already borrowed
```

The adapter now clones the shared list handle, ends the read loan and
then asks the API to retain the prefix. The unmodified append, overlay
and rollback tests passed. The adapter also asks K to check record
identity before looking up the old space. It reads a prior serial
only when observations are enabled.

The [initial sample](lane_updates/oracle/step-before.tsv) missed a
change from conjunction to disjunction in the containment transition.
An initial fixed fault also inverted the proof test without failing.
The original trace checked both flags only after accepting a second,
unproved child that overflowed. The first child's intermediate state
now has explicit checks. The containment mutation failed on replay.
Changing the lower clamp to include equality only reassigns the same
integer. The [equivalence table](mutation-survivors.tsv) records it.

### Transaction measurements

The [driver](lane_updates/oracle/bench.rs) runs the same case twice
with shipping Rust and once with the replacement, alternating which
comes first across 15 pairs. All builds use optimized Rust with thin
LTO and the same API in each comparison. For the section only
lanes/incremental.rs changes. In the joined build nine source modules
and the selected geometry calls use K. The section and joined runs
were made separately.

For each workload the correctness pass checks 16 trees for an initial
solve plus 32 edits. It compares canonical trees, spent credit and
child-question counts after every commit or rollback. It includes
32- and 33-item appends. Timing covers the 256 individual edits of
eight trees starting with 31 to 400 children. Every seventh edit rolls
back. Setup, initial solve, output hashing and the canonical check are
outside the timed interval. Median batch times divided by the number
of edits or solves give ns per operation. Changes are median paired
ratios with ranks 4 and 12. RSS is the median peak in bytes from three
separate process launches per arm.

| Workload | Rust ns | K ns | Change | Ranks 4 and 12 | Rust control | RSS Rust / K |
|---|---:|---:|---:|---:|---:|---:|
| [Section append](oracle/baselines/pre-patch/lane_updates/oracle/section-append.csv) | 8672.0 | 9480.3 | +8.34% | −2.27 to +10.12% | −0.97% | 5849088 / 5767168 |
| [Section resize](oracle/baselines/pre-patch/lane_updates/oracle/section-resize.csv) | 12798.7 | 15296.7 | +23.25% | +16.41 to +67.18% | −0.16% | 5849088 / 5849088 |
| [Joined append](oracle/baselines/pre-patch/lane_updates/oracle/joined-append.csv) | 10370.6 | 14570.2 | +28.91% | +26.39 to +52.95% | −1.20% | 6029312 / 6225920 |
| [Joined resize](oracle/baselines/pre-patch/lane_updates/oracle/joined-resize.csv) | 12964.2 | 20477.7 | +33.69% | +31.74 to +60.65% | +2.46% | 6242304 / 6111232 |
| [Joined ordinary solve](oracle/baselines/pre-patch/oracle/joined-solve.csv) | 15596.0 | 21135.1 | +37.04% | +31.51 to +41.70% | −3.28% | 3833856 / 3964928 |
| [Joined one credit](oracle/baselines/pre-patch/oracle/lane-resume.csv) | 24554.4 | 58327.1 | +138.48% | +137.30 to +145.84% | −0.39% | 4145152 / 4423680 |
| [Joined full budget](oracle/baselines/pre-patch/oracle/lane-cold.csv) | 14624.4 | 17579.1 | +20.51% | +19.57 to +22.86% | −1.29% | 4096000 / 4177920 |

[inferred] Keep shipping Rust. In particular the section append range
includes improvements and regressions. The upper rank for the section
resize control was +28.03%. Load varied and the runs do not isolate
the incremental effect by subtraction. The measured joined regressions
still leave parity unproved. The next profile should separate the
per-item ABI crossings, list operations and child layouts. The current
picker copies the occupied prefix into two fixed arrays per call.

### Language and API considerations

Signed slices work for synchronous functions and allow unit values to
cross the boundary unchanged. Numbered words in a writable loan leave
the compiler unable to check that the response matches the command.
The dispatcher checks the current action and length. An imported
mutable record that supports fixed arrays could express those field
names and lengths directly. A second proposal for the compiler team
is a scoped read loan whose lifetime ends before a retaining API call.
Both would need a differential over refusals and a cost comparison
before use. The lane brief excludes reviewers and changes outside the
crate. No language proposal was adopted.

### Profiling previous-child lookups

[observed] The [profile](oracle/baselines/epoch/README.md) counted
10,887 lookups of identity, epoch and patch state during 222 patch
trials in 256 resize edits. The solver already had a dirty bookmark
in every case. The candidate requested those facts only when no
bookmark was available and the item preceded the end of the dirty
interval. This removed all 10,887 reads, with unchanged action counts
and checksums. It kept the initial unbookmarked prefix scan.

The [31 direct pairs](oracle/baselines/epoch/direct.csv) put resize at
−0.77% with ranks 10 and 22 of −4.45% and +2.94%. Append moved +4.68%
with ranks of −1.07% and +7.54%. The same-build resize control moved
−2.61%. Neither result demonstrates a speed improvement. The candidate
also failed to establish parity against Rust. Keep it separate.

A [sampled fault](oracle/baselines/epoch/sample-before.tsv) in the
condition for moving a clean item survived in this study. We had checked
a lane flip. The added assertions cover both no motion and a vertical
move with no lane change. All four faults then failed the replay. These
extra assertions also exercise the original K picker. They changed no
production source or published trace.

### Eight-group verification

[observed] The 05:01 Pacific merge check found no updates beyond
aa1a78cb3. The [clean archive check](oracle/baselines/pre-patch/evidence.json) at d77d595b7
built all eight groups on 2f0700f0. The joined archive had 2,550
Lean approvals and 1,191 residual sites. Both the joined archive
and the standalone incremental library also built with RUST_TREE
pointing to a nonexistent directory.

Across eight groups, the optimized build, sanitizer build and Pilot
each passed 1,220 tests. The checks rejected 334 fixed changes.
The lead samples covered 54 K files with 211 rejections and five
documented equivalents. All 65 grid and 192 enabled block tests
passed. The [separate handoffs](oracle/baselines/pre-patch/oracle/handoffs.json) matched the
same integration manifest and the previous ignored-test results.
The block failure at uncached seed 1 remains open in both arms.

After adding the same-lane movement assertions in eb8f00125, the
standalone incremental check again passed 159 tests on all three
arms, 2,437 rows and 31 traces on Wasm, and rejected 50 fixed faults.
Its evidence file matched the clean archive byte for byte. The
coverage audit matched the source digests and the fixed 22 paths.

## Incremental grid repair on 2f0700f0

[observed] The 05:18 Pacific merge brought the tracks audit through
f871cbfb9. The [previous run](oracle/baselines/pre-patch/evidence.json)
predates those changes. The clean archive of 7289cf3ea passed 65 grid
and 192 enabled block tests, with 21 ignored. It also matched 2,396
support rows. The root now uses the [group sample](tracks/oracle/kmutate.tsv)
for all eight tracks files and verifies all ten equivalence explanations.
The coverage audit uses one authoritative group row per published path.
The crate table retains the required full inventory.

### Trial ownership and comparison limits

The [patch interface](patch/README.md) describes the 192-word draft
and its API loans. The only previous fragment is immutable. The
[placement scan](patch/place.lsrk) has a fixed 1,024-byte occupancy
map. It keeps sparse and dense traversal separate and computes the
32-column mask in 64 bits. The caller provides the placement rows
and child list. The K solver chooses indices, strategies, witnesses,
suffix shifts, insertions, release and observation decisions. A
failed trial abandons the private list and restores observations.
The K loan is trusted between steps. A caller can corrupt its own
state by changing those words. It is internal to the typed adapter.

The four incremental_patch.rs cases alone reached four placement calls
and one eligibility decision. They published no patch. Running them
alone could pass with a broken repair simply because the slow solver
took over. In the first additional block fixture, definite child heights
let normalization discard the block offers and all 89 attempts declined.
Mixing automatic heights with a definite sibling left recoverable rows.
The 84 additional transactions then produced 41 publications and 43
declines. The comparison checks every ordered decision and snapshot
and restores the base after each rollback. The input and expected
publication come from the pinned implementation. Intermediate requests
in the 28 replay traces come from the native K adapter. They check
cross-build consistency. Private guards exercise omitted requests,
including stale replies and refusal at the 4,096-child boundary.

### Faults and implementation costs

The original sample missed tests for missing stretch data, unknown
child phases, a negative gap, an incomplete tiling, failed intrinsic
probes, conflicting row origins, maximum height and the last shifted
child. The new tests drive those cases directly. The final column
sample also caught missing coverage of the minimum flexible base and
the difference between a clean witness and a dirty item. The remaining
equivalent change repeats an assignment at equality, documented in
[the ledger](mutation-survivors.tsv).

The first maximum-cell Wasm build failed with a 133,360-byte test frame
against a 65,536-byte target limit. The [small reproducer](patch/oracle/stack.lsrk)
needs 131,344 bytes. The suggested 131,072 bytes was insufficient.
A 262,144-byte test stack passed the reproduction and the replay.
The large fixed array belongs to the test. The adapter lends the
output storage at the actual child count.

[observed] The [first paired measurements](oracle/baselines/patch-loans/README.md)
showed +52.82% for joined sparse and +43.05% for joined dense at
the median. Inspection of the request trace found that the adapter
read a constraint space for every item reply, including measurements,
replacements and baseline calculations that do not use it. The revised
adapter gates the previous space lookup on all ten fragment checks and
reads child spaces only for recovery and validation. It also reuses the
parent input vector for the placement loan and keeps the eight dirty
indices on the stack. At 4,096 children with 32 columns the two input
payloads formerly totaled 459,920 bytes before capacity rounding.
The larger payload is 360,464 bytes. The cell output takes another
131,344 bytes. Neither figure includes the API's typed holds or list.

### Patch measurements and integration

[observed] The section and joined benchmarks each check 16 initial
trees with 32 edits, comparing canonical trees, charges and child
question counts after commit or rollback. The timed region starts
at transaction begin and ends after commit or rollback. The input
is eight trees with 32 transactions each, under unlimited credit.
Both builds share the same layout API and registered block solver.
The section changes the two patch modules. The joined version includes
the nine other replacements and geometry helpers. The Rust comparison
uses the pinned shipping source with the same optimization flags.

| 15 paired runs | Median change | Ranks 4 and 12 | Median Rust RSS in bytes | Median K RSS in bytes |
|---|---|---|---|---|
| [Sparse section](oracle/baselines/pre-position/section-sparse.csv) | +23.62% | +4.93 to +25.00% | 5,308,416 | 5,423,104 |
| [Dense section](oracle/baselines/pre-position/section-dense.csv) | +11.92% | +4.40 to +23.85% | 5,406,720 | 5,586,944 |
| [Sparse joined](oracle/baselines/pre-position/joined-sparse.csv) | +38.90% | +25.49 to +40.97% | 5,046,272 | 5,455,872 |
| [Dense joined](oracle/baselines/pre-position/joined-dense.csv) | +33.06% | +18.05 to +39.50% | 5,455,872 | 5,505,024 |

The first comparison had substantial control variation. The pairs
compare K with Rust within each run. They do not isolate a causal
effect of reusing the loan across runs. The observed regressions
exclude adoption. Keep Rust.

The [patch evidence](patch/evidence.json) records 448 distinct Rust
vectors, 28 trial sequences, 66 tests per build and 45 rejected fixed
faults. Wasm ran both sets and 12 private checks. The joined handoff
check passed 65 grid and 192 enabled block tests with all four patch
cases present. The 21 ignored block cases include the shared failure
at uncached seed 1. The allocation guards cover the stated bounded
trial. They do not establish general recovery from a failing allocator.

## Positioned items at 2f0700f0

[observed] The K draft keeps two logical axes, writing modes, physical
credits and constraints in a 384-byte slot. This avoids borrowing the
tree across a child question. The layout API still owns the node,
inherited containing block, constraint space, length calculations,
ratio transfer, stretch clamp and selected static offsets. These calls
are outside position.rs. The adapter supplies them when K requests
them. No Rust positioning body runs in the replacement module.

[observed] Rust produced 148 calls in the grid cases and 1,808 in
supplemental cases. Of the 1,198 distinct inputs, 646 exercise room and
offset, 118 the box, 178 the size offer, 79 each static and final
coordinates, 87 intrinsic admission and 11 shrink-to-fit. The offer
fixtures have no preferred ratio. A private K test drives transfer
requests with a ratio. The [native comparison](position/evidence.json)
also checks 216 complete answers across 72 fixtures. It covers direct
and forwarded children and changes the writing direction. Two sampled
faults survived the first run. Separate checks of safe flex-start and
each missing opposite inset raised the detection count to 24 of 24.
The 64 tests per arm also reject all 21 fixed changes. Wasm runs the
1,198 serialized cases.

[observed] Each timed sample solves 128 trees with 16 absolute children,
alternating direction, static edges, automatic margins and alignment.
The timer covers the solve. A checksum includes raw positions, sizes,
charges and step counts. The section changes position alone. The joined
comparison changes twelve modules and seventeen geometry methods.
Both comparisons use the pinned optimized Rust code and equal inputs.
Each row uses 15 alternating pairs, the fourth and twelfth ordered
changes and three separate peak resident set runs per arm.

| Workload | Median change | Ranks 4 and 12 | Median Rust RSS in bytes | Median K RSS in bytes |
|---|---|---|---|---|
| [Position section](oracle/baselines/pre-simple/section-position.csv) | +15.29% | +12.64 to +17.91% | 3,768,320 | 3,850,240 |
| [Position joined](oracle/baselines/pre-simple/joined-position.csv) | +62.89% | +61.05 to +63.30% | 3,768,320 | 3,899,392 |
| [Grid solve](oracle/baselines/pre-simple/joined-solve.csv) | +34.72% | +20.29 to +37.47% | 3,817,472 | 3,932,160 |
| [Resumed lanes](oracle/baselines/pre-simple/lane-resume.csv) | +146.63% | +100.95 to +234.79% | 4,063,232 | 4,308,992 |
| [Full-credit lanes](oracle/baselines/pre-simple/lane-cold.csv) | +21.62% | +3.47 to +24.14% | 4,014,080 | 4,112,384 |
| [Append](oracle/baselines/pre-simple/joined-append.csv) | +34.66% | +28.75 to +41.97% | 5,636,096 | 5,996,544 |
| [Resize](oracle/baselines/pre-simple/joined-resize.csv) | +37.17% | +34.39 to +48.07% | 5,898,240 | 6,127,616 |
| [Sparse repair](oracle/baselines/pre-simple/joined-sparse.csv) | +37.18% | +36.41 to +38.62% | 5,275,648 | 5,242,880 |
| [Dense repair](oracle/baselines/pre-simple/joined-dense.csv) | +31.02% | +19.23 to +37.40% | 5,537,792 | 5,619,712 |

[observed] Repeat Rust controls for resumed lanes range from −11.87%
to +32.91% at those same ranks. The position controls are tighter,
−2.98% to +1.32% separately and −1.29% to +0.90% joined. The combined
gap includes the other solver changes. A comparison across separate
runs cannot assign the difference to a single module. Keep Rust.
The [previous integration](oracle/baselines/pre-position/README.md)
preserves the earlier paired runs.

[proposal] A typed writable projection of a frame field would let K
name the offsets directly and eliminate redundant packing around each
offer. Retain the lifetime rule that forbids storing the loan. Profile
the joined calls and measure the compilation and memory cost before
changing that rule or the ABI. The lane instructions exclude reviewers.

## Sparse inline layout and the resumable frame on 9d7587d8

[observed] The [sparse solver](simple/README.md) starts a transaction
before probing the previous grid. A declined repair can continue with
a sparse scan. A final decline or refusal restores the outer observation
mark. An accepted answer transfers the root. K keeps a 160-word
continuation and checks a 65-word reply against the current operation.
The host lends the typed child list, spaces and fragments. No K call
retains a borrowed slice over a child question.

The [sparse comparison](simple/evidence.json) matched 154 decisions
and remaining budgets, with 92 answers and 62 declines. It compared
110 tree snapshots. The four stock repair cases only reached admission
16 times. Additional cases vary automatic and fractional tracks,
placement, reuse and fallback. The three builds ran 40 tests each.
Wasm replayed 272 rows, 18 request sequences and seven guards. Five
initial samples escaped detection around maximum contributions,
height updates, reuse and publication. The additional witnesses reject
all 32 sampled changes to simple. The fixed suite separately rejects
32 mutations. The two sets overlap.

[observed] The [frame](frame/README.md) debits a unit before each
operation, including a reply from a child. It can yield before consuming
that reply. K selects the retry phase, projects the current measurement
and chooses the next question. Its queue uses an unread interval.
Four independent distance tables hold maxima for baseline alignment.
K checks the slot, length and growth request before the host lends
space. Publication transfers the root once. Release drains retained
references even when the final answer requires another slice.

[observed] The boundary is costly to implement. The 621 K lines for
frame and out-of-flow work have 1,861 lines of Rust adapter code.
That code implements the registry and traits, keeps the real enum
payloads and API values between calls, executes the requested reserve,
retain, tree and fragment operations and translates outcomes. The
physical backing and the layout API remain in Rust. This is a native
integration experiment. The K-only archive has no standalone API job
runtime. The scaffolding count includes all this Rust and excludes
generated bindings.

The [frame comparison](frame/evidence.json) exercised all 40 direct
grid solver tests, including the ignored case. It captured 30,758
calls and added 64 seeded sequences comparing queue operations with
a deque and distance updates with an ordered map. Deduplication left
6,266 rows. The same rows ran on Wasm. Each of the three test arms
passed 330 tests, and the fixed suite rejected 67 changes. The
[mutation ledger](mutation-survivors.tsv) explains the two survivors
among 40 frame samples. One writes an equal maximum. The other chooses
between equal capacities. An initial replay missed several step and
contribution branches, so the tests now probe equality, missing values,
the opposite axis and retries separately.

[observed] The [live geometry adapter](geometry/README.md) replaces
the two constructors and the remaining ratio and natural sizing methods.
It borrows raw ratio bits from the API. K requests the child basis
before the API resolves table-dependent lengths. The bounded walk
keeps the stack and remaining visits across requests. It can reject
a missing root. All 3,046 harvested rows matched through the live
adapter. The [geometry replay](geometry/evidence.json) compared 10,372
results on each target and rejected all 51 fixed changes. A synthetic
walk over one tree limits what can be inferred about cache use in a
full document.

### Integration, compiler and packaging

[observed] The [eleven-group measurements](oracle/baselines/pre-frame/README.md)
precede the final constructor and frame changes. The subsequent overlay
bypasses every grid module. The original tests stay in Rust. The
[handoffs](oracle/handoffs.json) include 65 grid tests with ignored
cases enabled, 192 enabled block tests with 21 ignored, 2,396 support
observations, 56 pool cases and 35 release sequences. A separate run
on each side passed cancellation. On both sides the ignored block
case insertion_reuse_without_origin_and_incremental_equals_fresh failed
with `uncached seed 1` and [identical trees](tracks/oracle/uncached-seed-1.txt).
The other 19 ignored block cases are outside this comparison. A first
audit of the 44b76aa01 archive also rejected a stored handoff record
that preceded the new frame. Regenerating the handoffs and the fault
sample fixed the mismatch. The check still requires exact agreement
with the native integration record.

The [ordinary grid matrix](oracle/matrix.rs) compares 512 deterministic
trees at budgets 1, 17 and u32::MAX. It varies writing direction,
dense and sparse flow, spanning and positioned children, baseline
groups, track limits, automatic repetition, percentages and fractional
tracks. It compares the entire sequence of spent and remaining credit,
then either a canonical fragment tree or a typed refusal. Before and
after export cleanup, the [counts](oracle/matrix.json) were 1,353
published trees and 183 refusals over 214,893 polls. This supplements
the [lane comparison](lanes/oracle/mixed.json) of 512 trees at two
budgets. The [placement run](place/oracle/stress.json) compared 478,914
steps over 3,637 completions and 459 refusals. The [name stress
run](oracle/stress.json) compared 23,800 results.

The K production join has one definition per name. The first optimized
matrix link warned about duplicate symbols such as
`_laser_gd_justify_content` in separately generated archives. Those
libraries also exported helpers from their dependencies. Removing the
ABI annotation alone left public functions such as gd_absolute_edges
in two archives. The new build makes those copies private, keeps the
public entry in its provider and checks every archive with nm before
linking. The check rejected the old archives and found 293 unique K
entries in the new set. The [earlier measurements](oracle/baselines/last-credit/default/README.md)
retain the original packaging.

[observed] The frozen grid records still cross native files for all
30 types and 198 fields under the conditions in [PLAN.md](PLAN.md).
The Wasm checks exercise the same calls. Edited arguments, nested and
boolean records, contracts on imported signatures and owner bindings
still require a join. The 14 vendored layout files match e1c90be60
byte for byte. The API schema still matches the merged tree. The two
base files match snapshot 002. The [dependency experiment](#dependency-experiment)
explains the incompatible lengths manifests. No local copy of a new
layout API function was substituted.

Internal Wasm arenas now work. Recreate memory views after a call that
can grow memory. Naming the guard drain limit before the loop let the
support replay pass Lean. Both the original arena versions and bounded
versions of tracks and sizing run in [scratch](oracle/arena_stage.py).
The two standalone runners still assert that the old compiler rejects
the arena. This is why the root check stages them. The latest native
join has 3,769 approved sites and 2,108 residual checks. A residual
site still checks at runtime. The proof covers portable IR and leaves
native optimization, bindings, adapter projections and host lifetime
behavior to other checks.

### Sub-RFC for writable shared records

[proposal] Allow one flat shared numeric record as an exclusive edited
parameter of an imported function. Use the same declaration at both
ends, reject overlapping loans and retain the current rule that no
borrow survives the call. For native bindings, generate the width and
field checks from that declaration. Reject a conflicting field order
at compile time. Continue to reject an owner field that would retain
a caller's reference. This would make a budget, cursor or output slot
readable by field name without growing a new packing convention.

The current alternative uses checked slices and explicit tags. It
preserves the call boundary but requires both sides to agree about
word offsets and signed sentinels. Test extrema, a short result, alias
attempts, a trap before publication, suspension with a pending child,
and a repeated answer after cancellation. Require parity of every
charge and hold before measuring the converted section and integrated
solver. Evaluate compile time, binary size, allocations and peak memory.
Keep the existing form if generated code introduces additional copying.

### Sub-RFC for typed replies

[proposal] Let a private sum with a scalar payload describe which
reply may follow a grid request. Require exhaustive matching and reject
a reply for the wrong operation before mutating the frame. The current
compiler experiment with private scalar cases has no host ABI. Do not
export a compiler-private representation. One option is to generate
checked tag and payload conversion at the existing boundary. Compare
that with the present validation in K, including unknown tags and
cancellation. The job must keep ownership of suspended typed values.
Reject any form that lets a callback hold a live K loan. Measure both
the ordinary solve and resumed lanes, including any added branches.

The lane brief prohibits reviewers and remote commands. The Astra 6.3,
Fable and Neon seats remain open. These proposals have no independent
review. No change to the language or shipping Rust is part of this port.

### Paired measurements before the last two handoffs

These [archived results](oracle/baselines/pre-handoff/evidence.json)
describe the version at 24083b571. They predate the expanded geometry
interface and the fix to placement cleanup. The rerun below covers
both changes.

[observed] Each row below has 15 pairs and one additional Rust control
per pair. The harness alternates which implementation runs first. It
checks the result before comparing times. Positive change means more
time than Rust. The range gives ranks 4 and 12 of the 15 paired
percentage changes. The JSON file beside each linked CSV records the
control range and three additional peak process readings per arm.
The table reports median peak resident bytes. It includes code and
runtime costs. It does not measure allocator traffic or live heap
size. Other verification was running on the same host.

The reference uses the optimized shipping Rust source at fa6a2bcc.
The two integrated builds share the layout API with its read-only
accessors, rustc 1.100.1, optimization, panic abort and ThinLTO.
The K arm includes the adapters and generated bindings. This compares
two implementations on the same fixtures, with the same tree and
fragment services. A separately tuned Rust implementation of each
alternative K data structure remains unmeasured.

The first two rows change only named lines. The block workload includes
a cache hit and an edit. The next six cover geometry, placement and
the lane picker. Columns measures the simple support decision.
The eight section comparisons from append through flex replace one
group at a time, followed by the two frame comparisons. The final ten
measure the complete overlay. The joined ordinary solve includes tree
construction, solving at 16 credits and reading the geometry of 16
children. Each lane sample solves 128 trees. Each fixed or flexible
sample revalidates and commits 64 transactions with 20 to 256 children.
These last timers exclude tree construction and canonicalization.
They check the full tree, child question count and charge separately.

| Workload | Median change | Ranks 4 and 12 | Rust control median | Rust RSS in bytes | K RSS in bytes |
|---|---|---|---|---|---|
| [repeat-template](oracle/baselines/pre-handoff/oracle/repeat-template.csv) | -21.81% | -26.38 to -16.89% | -0.78% | 3,096,576 | 2,736,128 |
| [block](oracle/baselines/pre-handoff/oracle/block.csv) | -0.05% | -4.23 to +3.86% | -0.04% | 5,029,888 | 5,046,272 |
| [alignment](oracle/baselines/pre-handoff/geometry/oracle/alignment.csv) | +106.08% | +101.75 to +207.87% | -0.02% | 2,621,440 | 2,621,440 |
| [solve](oracle/baselines/pre-handoff/geometry/oracle/solve.csv) | +14.98% | +7.94 to +17.25% | -0.48% | 3,801,088 | 3,817,472 |
| [natural-item](oracle/baselines/pre-handoff/geometry/oracle/natural-item.csv) | +190.00% | +185.32 to +203.39% | -1.75% | 2,818,048 | 2,818,048 |
| [natural-walk](oracle/baselines/pre-handoff/geometry/oracle/natural-walk.csv) | +431.57% | +416.66 to +439.32% | -0.32% | 2,834,432 | 3,014,656 |
| [placement](oracle/baselines/pre-handoff/place/oracle/placement.csv) | +73.35% | +71.46 to +78.21% | +0.01% | 3,014,656 | 3,014,656 |
| [waterfall](oracle/baselines/pre-handoff/lanes/oracle/waterfall.csv) | +228.90% | +205.96 to +306.12% | +0.89% | 2,506,752 | 2,523,136 |
| [columns](oracle/baselines/pre-handoff/support/oracle/columns.csv) | +163.58% | +155.53 to +184.19% | -0.33% | 2,506,752 | 2,523,136 |
| [section-append](oracle/baselines/pre-handoff/lane_updates/oracle/section-append.csv) | +6.72% | +1.44 to +12.04% | -1.70% | 5,488,640 | 5,537,792 |
| [section-resize](oracle/baselines/pre-handoff/lane_updates/oracle/section-resize.csv) | +17.73% | +13.63 to +20.40% | -1.47% | 5,783,552 | 5,914,624 |
| [section-sparse](oracle/baselines/pre-handoff/patch/oracle/section-sparse.csv) | +22.82% | +20.72 to +23.69% | +0.04% | 5,111,808 | 5,455,872 |
| [section-dense](oracle/baselines/pre-handoff/patch/oracle/section-dense.csv) | +14.12% | -2.04 to +26.31% | -1.33% | 5,275,648 | 5,537,792 |
| [section-position](oracle/baselines/pre-handoff/position/oracle/section-position.csv) | +14.56% | +12.93 to +15.83% | +0.64% | 3,751,936 | 3,784,704 |
| [section-fixed](oracle/baselines/pre-handoff/simple/oracle/section-fixed.csv) | +33.72% | +26.84 to +59.55% | -2.14% | 4,931,584 | 4,997,120 |
| [section-flex](oracle/baselines/pre-handoff/simple/oracle/section-flex.csv) | +32.92% | +30.44 to +40.65% | +1.43% | 5,177,344 | 5,029,888 |
| [section-flow](oracle/baselines/pre-handoff/frame/oracle/section-flow.csv) | +16.35% | +15.46 to +16.75% | +0.30% | 3,850,240 | 3,850,240 |
| [section-frame](oracle/baselines/pre-handoff/frame/oracle/section-frame.csv) | +12.45% | -20.68 to +15.60% | -1.53% | 3,850,240 | 3,784,704 |
| [joined-solve](oracle/baselines/pre-handoff/oracle/joined-solve.csv) | +63.89% | +61.84 to +68.00% | -0.79% | 3,833,856 | 3,981,312 |
| [lane-resume](oracle/baselines/pre-handoff/oracle/lane-resume.csv) | +167.69% | +116.03 to +199.50% | -0.95% | 4,161,536 | 4,358,144 |
| [lane-cold](oracle/baselines/pre-handoff/oracle/lane-cold.csv) | +30.19% | +29.47 to +32.44% | -0.05% | 4,063,232 | 4,259,840 |
| [joined-append](oracle/baselines/pre-handoff/lane_updates/oracle/joined-append.csv) | +37.22% | +31.46 to +63.08% | -2.36% | 5,488,640 | 5,849,088 |
| [joined-resize](oracle/baselines/pre-handoff/lane_updates/oracle/joined-resize.csv) | +43.66% | +38.74 to +79.09% | +3.68% | 5,865,472 | 6,209,536 |
| [joined-sparse](oracle/baselines/pre-handoff/patch/oracle/joined-sparse.csv) | +45.81% | +37.46 to +47.99% | -0.80% | 5,128,192 | 5,455,872 |
| [joined-dense](oracle/baselines/pre-handoff/patch/oracle/joined-dense.csv) | +32.64% | +9.44 to +46.60% | -1.42% | 5,439,488 | 5,668,864 |
| [joined-position](oracle/baselines/pre-handoff/position/oracle/joined-position.csv) | +75.64% | +54.88 to +84.06% | +2.12% | 3,784,704 | 3,981,312 |
| [joined-fixed](oracle/baselines/pre-handoff/simple/oracle/joined-fixed.csv) | +118.34% | +85.23 to +128.95% | +0.53% | 4,997,120 | 5,488,640 |
| [joined-flex](oracle/baselines/pre-handoff/simple/oracle/joined-flex.csv) | +129.27% | +115.80 to +136.58% | -0.79% | 5,193,728 | 5,373,952 |

The two provider sections have different harnesses. Each uses
11 pairs, ranks 3 and 9, and a Rust control. The initial standalone
tracks invocation stopped at `Set RUST_TREE to the Exact3 reference
checkout`. Supplying the same pinned reference directory that the
root runner sets completed both benchmarks in a disposable copy.

* [Track carry](oracle/baselines/providers-9d7587d8/tracks.json)
  timed 524,288 calls after 8,256 preflight cases. The median change
  was +122.89% with ranks +113.13% and +127.93%. Rust control changes
  ranged from −3.22% to +5.66% at those ranks. The median peak for
  each arm was 2,539,520 bytes.
* [Axis sizing](oracle/baselines/providers-9d7587d8/sizing.csv)
  ran the two fractional-track assertions for 2,000 one-credit jobs
  per sample. The [summary](oracle/baselines/providers-9d7587d8/sizing.json)
  gives +16.98% with ranks +13.16% and +25.94%. The Rust control
  ranged from −7.19% to +5.58%. Median peak RSS was 3,784,704 bytes
  for Rust and 3,719,168 for K. This harness reverses the two Rust
  samples around K, which always runs second. An order effect could
  move its result.

The final comparison verified the checksums, alternating order and
reported order statistics for all 420 pairs in the main table. The
two provider sections add 22 pairs. For the ten complete workloads,
the median regression ranges from +30.19% to +167.69%. The lower
rank for dense repair is +9.44%. The largest allowance for noise
comes from sharing the machine during the run. For example, the
position control ranged from −16.91% to +29.80% at ranks 4 and 12.
Differences between successive builds cannot establish a causal
improvement from removing repeated exports.

### Binding profile and an experimental change

[observed] The [separate instrumented build](oracle/calls.py) counts
entries in generated Rust wrappers with relaxed atomic increments.
It omits error translation and requires the uninstrumented Rust
checksum for every batch. The [counts](oracle/baselines/pre-handoff/oracle/binding-calls.csv)
include sessions and calls outside the timed region. They show how
often a wrapper runs. They cannot assign elapsed time to a wrapper.

One-credit lanes made 327,168 entries, including 83,968 frame charges
and 45,568 lane dispatch checks. Full-credit lanes made 44,800 entries.
The ordinary solve made 153,472 and the fixed and flexible transaction
batches made 273,936 and 301,696. These totals include work that the
compiler might inline on the Rust side. The two lane schedules can
take different solver paths.

[observed] The [last-credit trial](oracle/baselines/last-credit/README.md)
let the K charge result signal that no credit remained. On a normal
loop exit the adapter could yield immediately. Existing child questions
and published answers kept priority. This removed 40,960 charge calls
from one batch of resumed lanes, or 320 per solve. Tree and credit
checks passed, including an additional mutation of the flag. In the
original packaging, the one-credit median moved from +169.03% to
+166.99% against Rust. The intervals overlap widely. Unaffected
workloads also moved by several percentage points. The extra protocol
bit has no established benefit and stays out of the default build.

[inferred] The ordinary solve spends many calls projecting live API
values. Try keeping a typed contribution and its axis state together
through successive steps, ending the loan before each child callback.
Use identical per-poll traces, including refusals and last-credit
completion. Measure both the narrow section and the full solve again.
A faster name parser and a noisy tie in the name-only block comparison
do not establish solver parity. Keep Rust in production.

## Geometry and placement handoffs on 9d7587d8

[observed] The merge of 49a000de2 brought in two broader group
checks. The assigned paths and the shared records stayed fixed.
The root now counts [names](coverage.csv) and the eleven other
[ledgers](oracle/groups.py) once per path. The production join
approved 3,859 proof sites and kept 2,114 run-time checks. The prior
join had 3,769 and 2,108. These are totals over different programs.
The seven geometry files plus guards, codec and entry point have
1,185 approvals and 508 residual sites on each of native and Wasm.
None of the new counts justify disabling a bounds or arithmetic check.

### Comparing the live geometry operations

The earlier retained stack minimized transfers, but used a narrower
projection of lengths and errors. The new [interface](geometry/README.md)
provides raw ratio bits, authored percentages and calculation table
fields in the disposable API. These readers contain no grid branches.
K now handles the order of fallible lookups, including an invalid
second operand that a successful first operand can skip. Rust retains
typed inputs and translates an empty answer back to a panic. A private
panic message can differ from the Rust index panic. The geometry group
checks all 27 operation tags. The parent uses the direct K style
bindings and the full call interface for geometry. A missing-root
[guard](geometry/oracle/full/guards.lsrk) checks the bounded traversal.

The cost of that interface includes temporary Rust vectors, projecting
style fields and returning to K for a requested child. K replays a
bounded prefix each time. The two natural-height timings now call the
same private item decision on each side, on trees with 0, 1, 2, 7,
31, 32, 64 and 65 children. One uses default hints and the other forces
unproven hints on both arms. Every decision matches before timing.
The checksum now covers the item answer. The private budget still has
a separate targeted test. The previous natural-height timings measured
a different entry point and cannot establish a change in cost here.

### Cancellation and ownership

[observed] The earlier placement test checked order, charged work and
publication, yet missed deferred release work. Dropping the unpublished
K session left the Rust arena with too few items to retire. After ten
steps the reference queued ten and the adapter queued zero. The first
run failed with the following comparison.

```text
assertion `left == right` failed: unequal release queue lengths
  left: 370
 right: 0
```

That count combined 190 of 225 sparse prefixes and 180 of 215 dense
ones. The corrected [owner](place/owner.lsrk) checks the reply loan,
counts pending heap entries, wide entries, cursors and both key sets,
and consumes the live session once. The host transfers exactly those
batches to the arena. Published items remain with the caller. After
dropping each object, the [comparison](place/oracle/stock/retirement.json)
drained the queues one step at a time. All 440 prefixes matched,
including the two completed trees. Each of the five
[omission tests](place/oracle/stock/mutations.tsv) independently
reproduced a mismatch. The native placement overlay also passed 65
grid and 192 enabled block tests.

[observed] The first combined rerun stopped after the 472 placement
replays. The isolated runner had omitted two files from its scratch
copy. The Python diagnostic was `FileNotFoundError: [Errno 2] No such
file or directory` for `oracle/arena_replay.py`. The checked-in runner
now stages that module and its Node driver, `oracle/table.js`.

### Sub-RFC for checked batch returns

[inferred] The current `edit dst: Slice[u32]` interface makes a
five-count reply concise. A synchronously borrowed result still
requires handwritten checks for length, field order, aliases and use
after retirement. A typed, fixed-size owner reply could reuse the
shared numeric record layout. Have the generated binding validate its
storage before the first state change. Require one atomic transition
from live to retired. Keep all five fields separate, including zero
counts. Reject a second call and short storage without modifying state.
Test this with the same 440 queues and each omission before comparing
owner release latency and peak memory against both current baselines.

[inferred] The geometry interface would benefit from a checked borrow
of the initialized prefix and a continuation with explicit depth and
remaining visits. Preserve lookup order on every resumed child and
invalidate the loan before consulting the host. Validate all 27
missing-call controls and the two hint regimes. Measure the complete
solver before proposing any language change. The requested panel
seats remain open because the lane brief excludes reviewers.

### Paired measurements after both handoffs

[observed] These are fresh native comparisons at f33ada5af on the
same pins and with the same pairing, controls and RSS procedure as
the preceding table. The natural-height driver uses the private
method shim in 077963594. The 28 rows contain 420 alternating pairs.
Each median and both ranks were recomputed from its CSV. Each
summary includes three peak process readings per arm. The ten joined
checksums match the preceding run. The unchanged track and sizing
providers retain their separate 22 pairs on compiler 9d7587d8
[above](#paired-measurements-before-the-last-two-handoffs).

Both arms use the same layout API. The control compiles the shipping
grid source. The joined run uses optimized Rust with ThinLTO for the
reference and carrier. The isolated geometry build disables Cargo LTO
for both arms. The measurements include the cost of getting data to
and from K. A Rust rewrite using exactly the K storage choices remains
unmeasured. Microbenchmarks can be dominated by timer noise. In
particular, the hinted Rust loop often took only a few microseconds
for 2,048 calls. The rank range is correspondingly wide.

| Workload | Median change | Ranks 4 and 12 | Rust control median | Rust RSS in bytes | K RSS in bytes |
|---|---|---|---|---|---|
| [repeat-template](oracle/repeat-template.csv) | -18.61% | -24.23 to -16.69% | +2.09% | 3,112,960 | 2,752,512 |
| [block](oracle/block.csv) | +0.50% | -12.08 to +27.28% | -0.83% | 5,128,192 | 5,160,960 |
| [alignment](geometry/oracle/alignment.csv) | +221.71% | +156.07 to +233.30% | +0.03% | 2,637,824 | 2,654,208 |
| [solve](geometry/oracle/solve.csv) | +212.35% | +205.57 to +258.57% | -0.21% | 3,866,624 | 4,014,080 |
| [natural-item](geometry/oracle/natural-item.csv) | +4725.00% | +2221.88 to +28959.96% | -1.79% | 2,867,200 | 2,949,120 |
| [natural-walk](geometry/oracle/natural-walk.csv) | +2632.48% | +2599.79 to +2950.35% | -0.14% | 2,867,200 | 3,194,880 |
| [placement](place/oracle/placement.csv) | +76.40% | +64.43 to +150.94% | -0.14% | 3,096,576 | 3,031,040 |
| [waterfall](lanes/oracle/waterfall.csv) | +448.34% | +203.06 to +664.24% | +18.93% | 2,490,368 | 2,506,752 |
| [columns](support/oracle/columns.csv) | +185.63% | +183.63 to +201.28% | -1.28% | 2,506,752 | 2,523,136 |
| [section-append](lane_updates/oracle/section-append.csv) | +9.23% | +7.91 to +9.78% | -0.79% | 5,750,784 | 5,521,408 |
| [section-resize](lane_updates/oracle/section-resize.csv) | +17.26% | -14.46 to +48.68% | -0.31% | 5,849,088 | 5,849,088 |
| [section-sparse](patch/oracle/section-sparse.csv) | +13.72% | -60.50 to +23.86% | -0.88% | 5,341,184 | 5,472,256 |
| [section-dense](patch/oracle/section-dense.csv) | +6.97% | -9.44 to +36.47% | +1.51% | 5,390,336 | 5,488,640 |
| [section-position](position/oracle/section-position.csv) | +18.06% | -31.89 to +76.86% | -22.22% | 3,784,704 | 3,817,472 |
| [section-fixed](simple/oracle/section-fixed.csv) | +45.36% | +22.45 to +77.09% | -1.88% | 5,046,272 | 5,095,424 |
| [section-flex](simple/oracle/section-flex.csv) | +31.97% | +22.82 to +70.40% | +2.95% | 4,964,352 | 5,259,264 |
| [section-flow](frame/oracle/section-flow.csv) | +15.38% | +8.98 to +61.32% | +2.38% | 3,784,704 | 3,866,624 |
| [section-frame](frame/oracle/section-frame.csv) | +16.30% | -3.35 to +52.62% | -8.94% | 3,850,240 | 3,817,472 |
| [joined-solve](oracle/joined-solve.csv) | +282.49% | +238.85 to +625.94% | -0.77% | 3,801,088 | 4,227,072 |
| [lane-resume](oracle/lane-resume.csv) | +249.59% | +243.60 to +413.14% | +0.11% | 4,161,536 | 4,489,216 |
| [lane-cold](oracle/lane-cold.csv) | +173.23% | +165.37 to +179.62% | -1.06% | 4,128,768 | 4,341,760 |
| [joined-append](lane_updates/oracle/joined-append.csv) | +323.12% | +256.01 to +359.00% | +0.80% | 5,734,400 | 6,275,072 |
| [joined-resize](lane_updates/oracle/joined-resize.csv) | +217.85% | +185.11 to +285.43% | -0.77% | 6,029,312 | 6,258,688 |
| [joined-sparse](patch/oracle/joined-sparse.csv) | +229.20% | +226.26 to +349.33% | -1.45% | 5,193,728 | 5,799,936 |
| [joined-dense](patch/oracle/joined-dense.csv) | +228.95% | +169.09 to +379.66% | -0.55% | 5,308,416 | 5,849,088 |
| [joined-position](position/oracle/joined-position.csv) | +212.54% | +146.86 to +249.77% | -0.63% | 3,768,320 | 4,063,232 |
| [joined-fixed](simple/oracle/joined-fixed.csv) | +883.84% | +820.77 to +1322.07% | -0.70% | 5,062,656 | 5,619,712 |
| [joined-flex](simple/oracle/joined-flex.csv) | +1094.58% | +865.74 to +1301.00% | -1.29% | 4,997,120 | 5,652,480 |

[observed] All ten joined workloads have a positive lower rank. Their
medians range from +173.23% to +1,094.58%. The repeat-template section
was faster. The name-only dependent block edit is inconclusive. Large
Rust control changes in individual runs limit any claim to precision.

The new [binding profile](oracle/binding-calls.csv) has 141,056
entries for the ordinary batch, including 23,168 geometry calls.
Resumed lanes made 316,928 calls and full-credit lanes 38,656. The
fixed and flexible batches made 220,112 and 247,872, with 87,552 and
94,272 through the general geometry entry. Lower total call counts
coincide with slower solves. The counts omit the number of fields
packed and the cost of each call.

### Reserving geometry input storage

[observed] A [separate trial](oracle/baselines/capacity/README.md)
changed only the initial capacity of temporary input vectors. It
matched all 214,893 polls, the 1,024 lane comparisons, the live
handoffs and the timed checksums. I reran the four geometry and ten
integrated comparisons, including memory. The ordinary solve took
133.15% longer than Rust, down from 282.49% in the earlier run.
Its median process peak was 4,063,232 bytes against 3,833,856 for
Rust in the trial. The unproven natural-height walk remained costly.

[observed] I then alternated the two compiled variants over six rounds.
The median time for the ordinary solve fell 45.06% relative to the
default K overlay. The unchanged Rust median moved +0.89%. Eight of
ten workloads improved in all six rounds. Resumed lanes and resize
had at least one reversal. Even with the improvement all ten joined
medians still favor Rust. The trial has narrower correctness coverage
than the default and remains an experiment.

[inferred] A typed input buffer with one initialization pass is worth
testing before changing the traversal algorithm. Compare it against
both measured variants and inspect every returned diagnostic as well
as the charged work. Keep the shipping solver in Rust.

## Base snapshot refresh after 74a884c05

[observed] The root check at abbec50ed still selected two files
from snapshot 002. The full files differ from the current publication
even though this directory was absent from the old stale-file list.
I stopped the in-progress check and restarted from 51e9d9f94 with the
unmodified text and number modules from snapshot 006 and the companion
fields module. Grid uses only the UTF-8 prefix before the case tables
and the integer reader. The 2,757 selected bytes from each snapshot
have the same SHA-256.

```text
4edb04237803097e30828ef6b1ff609d7ed956038e9d619b0c13512634cf0a60
```

[observed] A [source check](oracle/base_snapshot.py) now compares
complete files with the published digests and, where the repository
is present, the newest numbered snapshot. I substituted the old text
module, added a comment to the number module and simulated a newer
published fields module in a separate scratch directory. Each build
stopped before compilation. The unchanged copies passed. The native
owner source and production join kept their hashes. The joined build
without a Rust source directory approved 3,859 sites and retained
2,114 checks. Shared API declarations still match upstream. The
[layout dependency experiment](#dependency-experiment) concerns
the separate pinned layout implementation.

[observed] The [comparison rerun](oracle/baselines/merge-74a884c05/README.md)
covers all 30 workloads and 442 pairs. The ten joined medians ranged
from +162.97% to +905.84%. The 16-child solver took 267.33% longer
at the median, with ranks 4 and 12 at +263.58% and +280.58%.
The named template section improved by 28.46%. Its dependent block
edit remained inconclusive. All ten binding count profiles matched
the preceding measurements. The 180 additional pairs before the file
refresh have matching checksums and iteration counts. The data do
not support adoption.

## Compiler update 5 on 91ed8193

[observed] The deployed compiler changed during the first comparison
at e195c7c2d. The ordinary matrix recorded 91ed8193 after the earlier
build had used 9d7587d8. I stopped both jobs and discarded that set.
The repeat started in two clean archives with the new compiler and
Lean checker. The audit now checks the active revisions, including
the separately recorded handoffs, ordinary matrix, mixed lanes,
stress tests and placement fixtures. It refused the stale compiler
revision and an altered Rust revision, then caught all 19 altered
fields across seven separate files in scratch. The matched snapshots
passed the same comparison.

[observed] The unchanged production join went from 3,859 to 3,861
Lean approvals. Runtime checks fell from 2,114 to 2,112. Both counts
cover 5,973 sites. The [import test](oracle/groups.py) still passes
all 30 records. Imported edited arguments, nested and boolean fields,
and a generated owner importing a record still fail. These errors
keep the join in [the plan](PLAN.md).

[observed] A native owner now accepts both read and edit Slice[i64].
Its Rust binding returned six signed values including both extremes,
left the second output word alone and refused a call after destruction.
Both empty slice cases and reuse after recreation passed. The private
waterfall picker takes signed depths already. The job protocol carries
mixed fields. An initialized Arena[i64] prefix still lacks as_slice,
so the bounded copy remains. The lane's BLOCKERS.md has the examples.

[observed] I reran the [30 workloads](oracle/baselines/compiler-91ed8193/README.md)
and checked 442 pairs. All 420 alternating pairs kept the preceding
checksums, iteration counts and order. The ten binding profiles matched
byte for byte. For the 16-child solve, K took 337.60% longer at the
median. Ranks 4 and 12 were +249.69% and +481.80%. Median process
peaks were 3,817,472 bytes for Rust and 4,161,536 for K. All ten
integrated medians favored Rust, from +146.24% to +1,162.87%.

[observed] The isolated template lookup took 29.79% less time at
the median. The dependent block edit, track carry and axis sizing
intervals all cross zero. The second Rust measurement for track carry
shifted by −38.75% at the median. Host load and fixed order in sizing
make small effects hard to resolve.

[inferred] Changes between these two runs cannot isolate the cost of
the compiler update. The matching call counts offer no evidence that
the overlay performs less work at its boundary. Keep shipping Rust.

## Placement audit merged in 513a16a27

[observed] The new [placement handoff](place/AUDIT-RESPONSE.md)
removes an unreachable extent check. After the checked addition the
difference between high and low cannot be smaller than the signed
minimum. The new equality test distinguishes a reachable refusal at
that minimum. I stopped the first full Update 5 suite when this
source landed and restarted from 5643e3ad4. The new join has 5,972
sites, with 3,860 approved and 2,112 checked at runtime. The frozen
records are unchanged.

[observed] The [macOS run](oracle/placement-macos/evidence.json) and
[Linux run](place/evidence.json) passed 578 placement cases on each
of the three builds and on Wasm. Each host used the WebAssembly
linker bundled with Rust. The K-only presence control can reject
an edit that the Rust boundary cannot observe. The other controls
exercise a private negative minimum, an insertion at the limit and
the reachable signed equality. The adapter rejected the original 24
skipped calls plus omitted retirement and release.

[observed] The [separate cancellation comparison](oracle/placement-macos/retirement.json)
matched all 2,924 prefixes across 18 schedules. Both hosts agreed on
the queue lengths and refusals. I checked each missing release batch,
the four boundary controls and the totals against the combined
snapshots. The aggregate audit refused a missing schedule list,
the earlier 440-stop total, one omitted release control, four extent
cases in place of five, and an empty set of boundary controls.

[observed] Only the 40 lines.lsrk entries of the placement sample
changed in the lead table. Five now need explanations. The separate
neighbor tests agreed byte for byte with the [Linux result](place/oracle/stock/linux/neighbors.json)
for all ten placement edits in the group's own sample. Those checks
are supporting evidence. The aggregate sample still contains 1,116
edits, with 1,081 refused and 35 explained survivors.

[observed] I reran the [442 timing pairs](oracle/baselines/merge-513a16a27/README.md),
the binding profiles and the full differential matrices. The order,
iterations and checksums on all 420 alternating pairs and the binding
call counts matched the preceding comparison. Placement took 65.07%
longer than Rust at the median. The integrated 16-child solve took
250.54% longer, with ranks 4 and 12 at +227.92% and +263.28%. Median
peak resident memory was 3,817,472 bytes for Rust and 4,259,840 for K.
All ten integrated medians favored Rust, from +156.31% to +965.42%.

[inferred] The two shared-host comparisons cannot assign a speedup
to removal of the dead guard. The isolated template lookup remains
faster and the dependent block edit remains unresolved. The integrated
regressions rule out adoption.

## Geometry and sizing after 7ed7c602a

[observed] The lead and the geometry lane had both published
geometry/evidence.json. I accepted the integration copy. Group
commands now run in scratch with their sibling imports. The lead keeps
the current [geometry run](oracle/geometry-run.json) and [mixed lane
result](oracle/mixed.json) under oracle. The audit checks the active
pins separately from the historical group publications. The merged
geometry vectors include optimized point coordinates and checked
subtraction cases. The fresh replay covered 10,384 helper comparisons
and 46,454 full calls.

[observed] Sizing now passes a signed line through an output slice
and returns its presence separately. The 87 public edge examples
matched Rust in each build mode. All ten required K calls and the
finalizer had negative controls. I tested a copy of the owner with
the assignment to the failure flag inverted at line 86. The clean
owner refused the retry. The altered one accepted it, failing the
assertion in refusal.rs at line 24. Seven other initial survivors
match the fixed tests by source position and replacement. The
[sample](sizing/oracle/kmutate.tsv) retains the ten initial survivors
and the [follow-up](oracle/provider-mutation-sample.tsv) identifies
the two equivalent edits.

[observed] The deployed compiler changed during the combined run.
I discarded that run. With 335a4d45 the setter, boolean and nested
record examples in BLOCKERS.md passed on all three test targets.
The State owner built with an imported record declaration. The signed
arena loan still failed with LSR0107. The depth picker retains its
bounded copy. Executable owner helpers still share one entry file.
The section needs no new language change for the merged interface.

[observed] The [updated comparison](oracle/baselines/merge-7ed7c602a/README.md)
used the same Rust source, checksums and iteration counts as the
previous integrated run. All ten binding profiles were unchanged.
The 16-child solve crossed the generated interface 141,056 times
over 128 solves. Its median time increased by 693.53% relative to
shipping Rust, with ranks 4 and 12 at +260.21% and +2,866.87%.
Peak process RSS at the median was 3,784,704 bytes for Rust and
4,128,768 for the overlay. The sizing median was +82.61% over
eleven pairs with ranks 3 and 9 at −34.24% and +115.13%.

[inferred] The shared machine and concurrent checks make the size
of the slowdown uncertain. Changes in elapsed time across compiler
versions cannot be attributed to the sizing edits. Rust led all ten
integrated medians. Keep shipping Rust. An integrated optimization
pass should measure the cost of batching calls at the same credit
boundaries and repeat the ownership and cancellation checks.

## Cross-group ownership on 335a4d45

[observed] The [inventory](SEAMS.tsv) was taken before the sizing
lane reopened its row. The three interfaces involve six distinct
source files with 5,325 newline characters. One row, lib.rs, appears
in all three. These are interface consumers. Adding those counts to
coverage would double count work. The [export list](EXPORTS.md)
freezes the new layouts separately from the original 30 records.
The [API requests](NEEDS.md) concern the lifetime and identity of
the solver's existing objects.

### Placement, child traversal and baseline distances

[observed] Placement already had the two endpoint tables. Enumerating
their entries into Rust maps forced another publication step and moved
release into the reader. Retaining the key lists in the placement
session gives sizing a read-only lookup until retirement. Absence and
a stored zero must stay distinct. [All 2,924 prefixes](oracle/seam-runs/coverage.json)
matched the Rust release queue. Skipping a lookup or returning zero
for every delta failed the comparison.

[observed] The frame retains a choice across suspension. A function
parameter cannot represent this lifetime. A u32 selector stored in
GdChildWalk is matched once, when a cursor is created. The
[layout API implementation](vendor/layout/api/tree/children.lsrk)
owns nested traversal. Its [scanner](vendor/layout/api/tree/scan.lsrk)
compares source identity, version and byte offset across partial
reads. The adapter answers requests against the borrowed tree. A
36-step principal traversal and a 27-step measured traversal matched
the original Rust walker at every step, including suspension. The
[controls](oracle/seam-runs/walk.json) reject an uninitialized cursor
and the other traversal mode.

[observed] Four signed-distance maps moved from Rust vectors to lazy
GdBaselineMap sessions. A separate presence bit preserves zero,
negative values and both signed extrema. The K store checks capacity
and merges by maximum. A hole in a grown arena remains absent. The
[map probe](oracle/baseline_probe.rs) compared 16,416 replies against
Rust ordered maps and checked both wide indices and frame reuse.
The [combined run](oracle/seam-runs/baseline.json) rejected a missing
write, a missing read and a substituted zero.

[observed] An initial baseline mutation erased the push inside a
length-controlled loop. The native mutant stopped making progress.
I terminated its two running test executables and discarded the
sample. The revised loop fixes its end at the checked key plus one.
A one-byte arena now tests refusal. The fresh [sample](oracle/shared-sample.tsv)
contains 112 edits to five files. It rejected 110. The two
[equivalent edits](mutation-survivors.tsv) change an unused value
on a miss and rewrite an equal distance. The mutation runner checks
each copied implementation against the original cases.

### Language and measurement

[observed] Direct imports work for preconditions on u32 indices and
for the arena of public cells on both targets. A native owner must
still include executable helpers in its entry file. The group
sources remain separate. The [scratch assembly](oracle/seams.py)
adds the functions to the owner and checks that each replacement
matches the expected input. The selectors depend on private types
of an existing layout module and use one joined copy of it.

### Sub-RFC for owner calls to shared functions

[inferred] Permit a generated owner to call the same imported
function over a borrowed arena that an ordinary linked K test can
call. Check the definitions and the precondition before the edit.
Keep the arena inside the session and end the borrow before growth,
retirement or another host call. Reject any exported borrowed arena
and any returned row that retains a reference into it. The baseline
fixture is a small acceptance test. Require the native owner and
ordinary Wasm test to agree on growth, a failed push, absent rows
and signed extrema. Compare compile time, emitted code size and
lookup cost with the current single-entry build. No compiler change
was made in this lane.

[observed] The [initial measurements](oracle/baselines/grid-seams/cost.json)
used the three interfaces before the later sizing merge. The median
16-child solve took 304.06% longer than shipping Rust, with ranks
4 and 12 at +266.72% and +570.88%. Median peak RSS was 3,883,008
bytes for Rust and 4,112,384 for the overlay. There were 15 pairs
per workload and three fresh processes per arm for memory. All
ten medians favored Rust. The [raw pairs](oracle/baselines/grid-seams/cost.csv)
include the Rust repeat and dispatch order.

[inferred] Crossing the native boundary for each new tree read
can offset savings from removing Rust maps. The integrated comparison
cannot isolate either cost. A fused operation could batch reads only
until the next observable charge or host request. Check the cursor,
cancellation, release counts and response to a changed text source
at each boundary before timing that experiment. Keep shipping Rust.

### Sizing integration at 549c1a092f

[observed] The incoming sizing publication marks sizing.rs partial.
The coverage map identified in that row is now borrowed directly
from placement. The merged arithmetic handles signed products using
the build profile supplied to the K owner. The updated sample has
19 initial survivors. Twelve correspond to fixed tests. The two
[lead probes](oracle/sizing_followup.py) distinguish failed candidate
allocation from arithmetic overflow and enforce the owner's default
release arithmetic. The [five remaining cases](mutation-survivors.tsv)
have equivalent results. The lead's handoff records the exact row
for the sizing writer to use after the full verification.

[observed] The base refresh verified that fields, number and text
have identical bytes in snapshots 006 and 007. The first archive
still referred to 006 in the root coverage ledger. Its inventory
check failed on the missing text path. I updated both names inputs
to 007 and restarted the whole check.

[observed] The first merged sizing run passed 103 tests on all three
arms and compared one million finalizers and one million axes in each
profile. Its fixed mutation stage then failed. Extracting only
test_gd_sz_indefinite_free omitted the preceding helper, yielding
`[LSR0102] unknown K function gd_sz_free_after`. This was a harness
failure. The lead now prepends the original helper to that single
test in scratch. The targeted rerun compared all staged K input bytes
with the publication. All eight final seeds failed their named tests.

### Results after the sizing merge

[observed] The isolated sizing adapter matched 91 edge probes, the
ten required operations, 64 traces and the original grid and block
suites. Each profile tested 226,524 axes with saturated factors.
The finalizer comparison saw 563,327 checked panics in debug and
none in release. Rust and K agreed on the result category in each
profile, including overflow. Supplying altered K answers stopped
both the axis and the finalizer comparisons in both profiles.

[observed] In the [second integrated run](oracle/baselines/grid-seams/README.md)
the 16-child solve took 261.78% longer than shipping Rust at the
median, with ranks 4 and 12 at +249.56% and +289.76%. The
[paired CSV](oracle/baselines/grid-seams/merged.csv) preserves the
dispatch order and checksums. The 11 isolated sizing pairs had a
median change of +20.52%, versus +12.89% for the Rust repeat.
Median peak RSS was 3,833,856 bytes for each sizing arm.

[observed] The separate [binding profile](oracle/binding-calls.csv)
counted 148,096 entries across 128 ordinary solves, up from 141,056.
The walk contributed 5,248, the baseline sessions 4,608, the coverage
loan 1,024 and the profile selection 256. The former frame path had
4,096 more entries. The new path adds 55 calls per solve on this
fixture. It opens two baseline sessions per solve and reads 32 keys
without writing a distance.

[inferred] A K fast path for an empty map could defer that allocation
until a first store. Keep the missing-value decision in K and test
both empty and populated grids before making any timing claim. A
simple count of generated calls cannot give the time spent in them.
All ten integrated medians favor the unchanged Rust solver. The
experimental adapter remains outside shipping Exact3.

## Compiler update 7 on 3214567e

[observed] I merged e8e8008207 and ran the checks on a clean archive
of 3ea90ba12e. All grid runners requested one entry per test command.
There was no second file that the earlier compiler had silently skipped.
The [report check](oracle/test_entries.py) now compares the requested
paths in order, requires a complete entry with at least one test and
recounts passes and failures. It applies to expected failures too.
The disposable sizing runner still requires its exact named failure in
text mode. The native timeout is one hour per executable. Two real
reports, one passing and one failing, passed validation. Changing a
path, entry, status or count in 26 negative cases stopped the validator.

[observed] With identical joined K source, Lean approvals rose from
3,958 to 3,960 out of 6,092. The GdNames owner gained the same two
approvals, from 256 to 258. Its total stayed at 427. The build succeeded
with the Rust reference directory set to a missing path.

[observed] The updated sizing generator exported [25 owner cases](sizing/oracle/cases.tsv)
using Rust release arithmetic. The K owner matched all 25. Of one
million axes per profile, 226,291 now use saturated factors. The
finalization comparison still saw 563,327 debug panics and zero release
panics. The extra fixed mutation suppressed a refusal when the list of
dirty rows could no longer grow. Its new test failed as intended. The
sizing group passed 104 tests per build and rejected all 105 fixed
faults. No production K file changed in this update. The sample for
the shared code remains the one taken when those files changed.

[observed] The [paired results](oracle/baselines/grid-seams/README.md)
cover ten integrated workloads and isolated fractional sizing. In the
ordinary solve, the adapter and K together took 270.64% longer than
shipping Rust at the median, with ranks 4 and 12 at +264.37% and
+273.41%. Median process peaks were 3,866,624 bytes for Rust and
4,227,072 bytes for the overlay. The Rust repeat median was −0.47%.
The isolated sizing median was +19.55%, with ranks 3 and 9 at
−11.78% and +80.92%. The same ranks for the Rust repeat were
−35.48% and +84.43%, with a median of +11.78%.

[inferred] The sizing run cannot separate a small change in the cost
of the algorithm from machine load. The ordinary solve and each of
the nine other integrated workloads still favor shipping Rust. Keep
the port experimental. A compiler comparison would need the same
generator on each side and paired compiler versions. These samples
pair each solver with Rust and cannot isolate a compiler effect.

[observed] After these group and shared checks, the root harvest
failed with `error[E0463]: can't find crate for exact_layout_grid`.
I had run the sizing benchmark with LTO disabled in the same Cargo
target directory as the original ThinLTO reference. Cargo reused the
path of the top-level library while the harvester still named the old
dependencies. The lead now gives the reference build its own target
directory for the entire run. The first run earned no integrated pass.

## Placement and sizing adoption on 3214567e

[observed] After the merge at 03cc742837, [placement](place/coverage.csv)
and [sizing](sizing/coverage.csv) both publish the coverage loan. The
[lead assembly](oracle/seams.py) builds the exact cells owner used by
placement. It checks each adapter for the borrowed read instead of
inserting another copy. The old owner rewrite and Rust map removal
are gone. Both groups' installers previously expected to update the
same two frame expressions. The [staged sizing runner](oracle/groups.py)
verifies the installed flag and loan before running the three coverage
controls. Skipping the lookup, replacing the reply and asking about
the next line each broke the original grid suite.

[observed] The macOS and Linux placement runs agree on the production
sources, all 578 tests and the Wasm results. They each reject a forced
zero delta and a skipped read. I replaced just the 40 placement owner
sample entries with [the writer's updated sample](place/oracle/stock/linux/kmutate.tsv).
All 40 edits failed. The lead rechecked line numbers and source text
for all 77 sampled K files. The Linux publications ran 181 enabled
block tests with four ignored. The macOS grid run uses this lane's
stock 192 enabled tests with 21 ignored.

[observed] The vendored cursor and scan are byte copies of cc030652dc.
Joining the whole scan initially reported an unresolved
`la_tree_classify_stored`. The final page classifier consumes tree
admission code outside this solver. The join now takes every operation
through la_text_scan_step. The walk gained ten approvals and eight
runtime checks. The new production join has 3,970 approvals and
2,140 retained checks. Its 313 native exports are unique. The
[separate joined run](oracle/seam-runs/adopted.json) passed all 65 grid
and 192 enabled block tests. The [handoff run](oracle/handoffs.json)
again found the same assertion failure on uncached seed 1 with both
implementations. It also matched all 56 pool and 35 release cases.

[observed] The [latest integrated comparison](oracle/baselines/grid-seams/adoptcost.json)
uses c22aa7543e. All ten workloads retained the original iteration
counts and checksums. For the ordinary solve, the median change was
+265.54%, with ranks 4 and 12 at +255.69% and +284.77%. The control
median was −0.51%. Peak process RSS at the median was 3,866,624 bytes
for Rust and 4,276,224 for the K overlay. The binding counts across
the ten workloads did not change. K and its host adapter remain
slower on every integrated median.

[observed] The first [sizing and placement run](oracle/baselines/grid-seams/sizing-joined.csv)
overlapped with the group checks. The median was −53.30%, but ranks
3 and 9 ranged from −78.77% to +136.73%. The second Rust measurement
varied from −49.70% to +201.36% at the same ranks. With the checks
finished, I ran the same two binaries again in the same order. The
[second set](oracle/baselines/grid-seams/sizing-repeat.csv) had a median
of +16.07% with ranks 3 and 9 at +8.87% and +27.70%. The Rust repeat
median was +1.07%. Median RSS remained 3,833,856 bytes for Rust and
3,719,168 bytes for the two-owner overlay in both sets.

[inferred] The change in sign makes the first timing insufficient to
claim an advantage. The quieter repeat favors Rust. Keep both sets
visible and retain the shipping solver. The [binding counts](oracle/binding-calls.csv)
suggest measuring empty-map allocation separately before changing a
language feature or assigning the gap to a particular operation.

[observed] The combined suite and the independently built seam suite
agreed on all 16 replaced modules, 65 grid cases, 192 enabled block
cases, 2,396 forwarded support rows and the shared ownership checks.
The audit matched 4,205 tests per native, sanitized and Pilot build,
585 rejected fixed mutations and 1,404 rejected sampled edits. The
other 40 edits have individual equivalence arguments. The 466 group
files in the clean archive and the source checkout retained their
original bytes and modification times through the checks.

## Caller-visible arithmetic on 3214567e

[observed] The [earlier comparison](oracle/arithmetic-before-sizing.json) builds
the original grid source and the published adapters side by side.
The [probe](oracle/arithmetic.rs) fixes seed 6a09e667f3bcc909 and
retains the caller's two slices across catch_unwind. The driver sets
overflow checks and debug assertions independently at -O. It keeps
the layout Budget shape consistent with the debug flag and uses
unwinding on both builds. The initial release link failed on LLVM
bitcode from a different toolchain. Disabling LTO for these probe
dependencies allowed the same binaries to link. Stable rustc rejected
`cfg!(overflow_checks)` with E0658. The first scripted retry supplied
0 to -Cdebug-assertions and rustc rejected the spelling. The recorded
run uses true and false. No compilation failure counts as a case.

[observed] With just one flag set, 2,295 of 4,096 replies differed.
Case 0 returned LayoutUnit(233) on the wrapping side and panicked
on the checked side. The track share returned −2 when wrapping.
Subtracting 10 from i64::MIN while positioning a line returned an
absent edge when wrapping. Both operations panic with checks enabled.
The adapters followed the debug flag in all three comparisons.

[observed] With both flags set, the published adapter matched every
panic decision and still lost the changes to 2,165 caller slices.
The [scratch builder](oracle/arithmetic.py) first selected the
overflow flag explicitly and copied back the owner rows before
raising the arithmetic panic. That left three differences per
checked run. At input 1,188 Rust had already frozen track 2 before
negating the minimum weight. Moving the K guard below that write
gave equal replies and rows in all four runs. The published build
still exits 1 in this comparison. The [handoff](LEAD-NOTES.md)
records what each group must change.

[inferred] The mode belongs to the build recipe. The existing K
boolean argument suffices. Changing the record layout or introducing
a language primitive would leave the timing of the state writes
unaddressed. These high-weight cases exercise the arithmetic contract.
They do not estimate the frequency of panics in an ordinary layout.

## Public named-line responses

[observed] The [adapter](oracle/adapter/named_lines.rs) and the pinned
Rust source each define 13 public functions. The [probe](oracle/name_controls.rs)
constructs fresh receivers before the comparison. It checks the scalar
reply, returned owner or post-call state against the stock implementation.
For each entry it repeats the call while the generated session binding
withholds a write or changes a K reply. All 13 observations changed.
Each check also requires a visit to the selected binding.

[observed] In a separate build for each entry the [control](oracle/name_controls.py)
lets the adapter run and substitutes the answer from unmodified Rust.
Only these seeded builds can carry an extra Rust owner for formatting
an opaque return value. The first attempt at the setter also changed
with_explicit_tracks, which calls the setter. Its failure named the
outer operation and was excluded. Scoping the substitution to the
current public call produced [13 specific refusals](oracle/name-controls.json).
The tests require the exact entry in the assertion diagnostic. Compiler
errors, traps and missing calls do not earn credit for that diagnostic.

[inferred] The response must depend on K even when a real K invocation
can be counted. One witness per function demonstrates that dependency
on the selected path. The replay and stock tests still supply broader
inputs and the owner checks still cover retirement and poisoned drafts.

## Job interface check after aa4e82d684

[observed] The API published all seven requested operations across six
modules. The [join](oracle/job_loans.py) tests its originals with the
frozen layout schema and the grid schema. The [capture](oracle/job-loans.json)
records every file hash. The producer's current shared file appends
LaAcceptedRoot. None of these operations needs that record. The
existing vendored files stayed unchanged. All 29 new vendor files
match their source bytes. Three have an extra blank line at EOF.

[observed] The first child selector call supplied the edited walk
before its index and generation. The compiler required the edit at
the declared argument position. Starting the producer's two-page
walk with gd_child_begin then passed. Switching it to the measured
walk broke the expected text scan. Withholding a child replacement,
truncating a checkpoint, omitting a cancellation or retirement,
discarding an option flag and reusing a stale version each failed
its own control.

[observed] Both the list and frame code define la_child_empty. The
first join failed with LSR0102 and mismatched LaPlacedChild and
LaChildResult values. Following the API's own scratch rename fixes
the collision. The first frame loop also reported LSR1005. One
helper per mode kept both arenas local. A budget of one byte made
the first push fail for both factories on every arm. Using the same
arena_new(0) as the API frame tests allowed both to run. Wasm first
refused a public la_frame_push because the arena would cross the
call boundary. The temporary join now keeps frame and solver helpers
private. Each Wasm test creates and retires its own state.

[observed] The [provider case](oracle/provider_turns.lsrk) checks the
API stack with both factory modes. It exercises cold eligibility and
denial, exhaustion without a debit, a new ticket with one credit and
a reply refused after unwind. Forcing the opt-in to false failed the
case. All 16 tests passed on native, sanitized native, Pilot and Wasm.
All eight controls returned false on the three test arms. The
[separate arithmetic finding](oracle/arithmetic.json) remains open.

[inferred] The layout API can own the ticket and the provider can
own an indexed continuation. These tests establish that interface
through the first charged action. A live solver still needs to apply
the action to the same tree, interner, child store and graph queue as
its caller. The current integration keeps those calls on the Rust
job. The checks added no production work to the measured solver.
The previous timing and memory comparisons still describe that build.

## Checking saved fault results on 3214567e

[observed] The run at 3893bac253 exercised 585 deterministic faults
across 12 groups. Recomputing the [input and outcome hashes](oracle/fixed-inputs.json)
from that run and from the later grid checkout gave identical results.
The [combined driver](oracle/check.py) now checks the fixed replay's
K dependencies, private tests, vectors, scripts, compiler, Rust pin,
rustc and host. It checks the freshly harvested replay again before
publication. The lead stages the changes to each runner in scratch.

[observed] With two workers the full run took 43 minutes 9 seconds.
The later run reused the 585 refusals and took 18 minutes 5 seconds,
including the additional layout job checks. Both passed 4,205 tests
per arm, 65 grid tests and 192 enabled block tests. Each preserved
466 group files. The placement audit initially stopped on the changed
name of the compiler pin variable. Checking the recorded revision
and accepting both known command spellings resolved it. Nine edits
that changed a revision, removed a command or used an unknown variable
still failed.

[inferred] Shared machine load and the added job checks prevent
attributing the whole elapsed difference to the skipped loops. The
runs measure the cost of checking the port. Solver timing and adoption
decisions still use the paired comparisons above.

[observed] Each of 14 unaffected lead files passed its fast command.
The seven distinct full commands passed in a separate copy. The
[driver](oracle/sweep.py) skipped all 14 sample requests on those
unchanged inputs. Only a measured result enters the index with a
compiler, command, dependency hashes and raw outcome table. The
earlier 1,444 sampled edits remain historical. The original samples
had 1,404 refusals and 40 documented equivalents.

## Changed fixed cases after 3ac7c20ba1

[observed] Losing a hash match used to send the whole provider to
its fixed loop. A different compiler alone would have selected all
585 edits. The [eligibility check](oracle/fixed.py) now associates
each edit with its target and corpus. The first count found four
extra occurrences in helpers or a separate owner. Excluding all
helpers then missed gd_geo_error in the geometry Wasm entry.
The check now follows the provider's actual source set. It counts
three placement boundaries in repeat.lsrk and one in lines.lsrk.
Each of the 585 edits has one target. There are 68 files, with a
maximum of 27 edits in sizing/groups.lsrk. The cross-provider count
includes edits to shared math.

[observed] All 11 disposable group runners compiled after staging
the [native probe](oracle/seed_probe.py). Unchanged witnesses ran
through Laser for names, frame, sizing, place and tracks. These
included boolean cases and a sizing case that returns a u32 error
code. The [eight driver tests](oracle/test_sweeps.py) checked the
replay plan, separate corpora, bounds, invalidation and full fallback.
The synthetic mismatch test used controlled subprocess replies. It
earned no K refusal credit. No production K or vector changed.

[observed] Staging the matched results with the previous and revised
drivers produced identical hashes for 287 provider source and runner
files and the same named-line results. This comparison used the
combined check's ordinary path. It did not exercise a new fixed pass
or the coordinator's full freeze.

## Whole production build on aa4e82d684

[observed] The earlier build compiled the joined native library,
then tested record imports and the job loan examples. The Wasm
commands covered those examples. They never compiled the whole
production source for that target. The first full Wasm attempt
stopped at gd_baseline_store with `Wasm Arena, Pool and Handle
values must stay inside a call`. Removing public visibility on that
operation and gd_baseline_find in scratch fixed the boundary. The
group files and the importable declarations remain unchanged.

[observed] The first candidate also called the native owner builder.
Denying access to rustc exposed `native K build: Rust binding failed
to compile:`. The compiler checks generated Rust binding metadata
before it publishes a session. Its owner mode also rejected a
wasm32 target. The ordinary source build accepts all seven owner
declarations in a single module. Native binding generation now
belongs to the comparison path. The lane's BLOCKERS.md includes
both short reproductions.

[observed] The [build capture](oracle/build.json) identifies one
12,735-line K source with 77 production files, the shared declarations
and the required vendor code. All 49 owner methods enter the same
join. Native and Wasm each reported 4,107 approvals out of 6,307
sites. The earlier 3,970 out of 6,110 describes the core without
the seven owners. Runtime checks remain on the residual sites.
Inspecting the artifacts separately with nm and WebAssembly.Module
found the same 210 function names, including all 205 explicit ABI
exports. The Wasm binary had no imports. This does not expose a
persistent owner session to a Wasm host.

[observed] A clean local clone of port/exact3 at aa4e82d684 was
fast-forwarded locally to the candidate. The checkout remained clean.
With Cargo, rustc and Node unavailable and no Rust tree, the shell
entry completed in 10 seconds on d229550d73 and again in 10 seconds
on a294c7b232. An independent run of the Python build driver with
empty target and compiler caches took 12 seconds. The joined source
and Wasm bytes matched. These are individual wall times on the shared
machine. They measure the compile command only.

[observed] A third clean build on a7a57627e6 took 127 seconds.
During the delay the shell, a native linker, a Rust test binary
and Node showed no CPU time across repeated readings. They resumed.
The guarded build and the full check produced identical grid.lsrk
and grid.wasm bytes. Both native archives contained the same
131,328-byte object, SHA-256
`3fc8b4298e04e3feb5ce0488d68ce8775871ea942b1720d538a349a23c9d7325`.
The symbol table names `__.SYMDEF SORTED` and `__.SYMDEF` accounted
for the eight-byte difference in archive sizes.

[observed] In scratch, simulated tool failures, negative JSON status,
missing Lean verification, invalid site totals, absent files and
bad headers each stopped both targets. The Wasm branch also rejected
a different target and an incorrect byte count. The driver wrote no
success report in any of the [14 cases](oracle/test_build.py).
Two further controls caught a missing frame source and a duplicated
names source. The ordinary
combined path still runs the 30 record checks and 16 layout job cases.


[observed] I compared the clean integration revision aa4e82d684 and
a local fast-forward to 7deda19347 in the same clone. The Rust tree
path was absent. Temporary programs on PATH recorded any calls to
rustc, Cargo and Node and exited 85. On the integration revision
Laser requested `rustc --edition=2024 --crate-name laser_owner
--crate-type=lib --emit=metadata` for names.rs. The build failed
before reaching the record tests. On the lane revision both builds
passed in 12.61 seconds with an empty call log. The scratch build.json
matched the [capture](oracle/build.json) byte for byte.

The [regression test](oracle/test_build.py) now runs the real shell
entry separately under these restrictions. It checks for attempted
calls even if a parent ignores their exit status. It also checks both
compiler commands, both artifact sizes and the absence of generated
Rust files. No test runs inside the compile-only command.

## Independent arithmetic after 9103dc16d5

[observed] The [new run](oracle/arithmetic.json) compares the published
adapters and one change to the tracks arithmetic switch. The published
pair differs in two of four modes. Only the direct share probe differs.
Sizing matches all 16,384 generated comparisons including 4,590 caught
panics and every post-call row. The positioned edge matches in every
mode. See the [earlier run](oracle/arithmetic-before-sizing.json) for
the original three failures and the two stages of the proposed fix.

[observed] The checked stop and wrapping retry preserve the distinctions
between a returned result, an overflow during an edit and the state of
the caller's slice after unwinding. Neither a successful default build
nor a comparison of panics alone caught the earlier row differences.
The [sizing ledger](sizing/coverage.csv) keeps the remaining ordering,
diagnostic, API and capacity limits separate from this result.

## Costs after the sizing change

[observed] The [ten integrated comparisons](oracle/baselines/grid-seams/README.md)
used the session libraries from the independent joined run at df61003789.
The 150 pairs retain the earlier iteration counts, arm order and
checksums. Rust had lower median time and peak RSS in every workload.
The 16-child solve took 3.62 times as long. Its median process peak
grew from 3,883,008 bytes to 4,276,224. Fixed and flexible sparse
transactions cost about ten times the Rust durations. These comparisons
include the host adapter. They do not isolate the cost of overflow checks.

[observed] Fractional sizing ran twice on the same binaries. Median
changes were +50.83% and +3.22%, with second Rust runs at +30.31% and
−12.70%. Ranks 3 and 9 of the second set were −23.04% and +52.72%.
Peak RSS was equal at 3,784,704 bytes in the first set and slightly
lower for the overlay in the second. Both ran alongside group checks.

[inferred] Host variation is large enough to prevent a section parity
claim. All ten integrated rank 4 values exceed +100%. Keep shipping
Rust. The previous allocation study and boundary call counts still
point to reducing temporary storage and calls per transaction. A
scratch optimization must preserve state after each yield and panic.

## Inputs and fixed checks after 9103dc16d5

[observed] The earlier sizing sample names exact source lines that
moved when the owner changed. The audit verifies the old line, column,
token and follow-up hashes against [the files that changed](oracle/sizing-sample-42c0827ad8.json.gz).
It reads other inputs directly from the checkout. The 240 edits belong
to the old implementation. The placement publication has the original
280 edit identities and outcomes with new timings.

[observed] The [new stage record](oracle/refusal-stages.tsv) covers
all 147 eligible fixed edits. Each digest includes the seed's newline.
Of the 40 placement and 107 sizing edits, the native witness caught
143 at its first differing answer. The original negative test rejected
four more. Two extent edits failed in the shared phase group limit
test before the selected extent cases. The Linux comparison checks
the same edits and positive failure counts. The macOS quick path does
not count every failing test after finding the first.

[observed] The 5 unmeasured witnesses are axis_11 and axis_56 in
sizing/spread.lsrk, and axis_14, fraction_0 and fraction_4 in
tracks/math.lsrk. Their files and their vectors were unchanged.
The sizing join changed, so the old refusals cannot count for the
new build. The audit verifies their exact target, corpus and seed.

## Sizing diagnostics and cost at 2eb275736a

[observed] The owner now stores the first failing index and the length
of the indexed row. The [adapter](sizing/oracle/adapter/sizing.rs) asks
for both words after a refusal. It uses Rust indexing on a vector of
zero-sized values to raise the same panic as the reference. The same
call on a poisoned owner returns false. Keeping this state in the
session preserves isolation and avoids adding fields to the public
grid records. Rust still provides the panic and the host layout job.

[observed] A reversed range can be a valid input to the contribution
step even though a later step fails. For 1..0 in the public fixture,
the checked path reaches a subtraction on step 11. The wrapping path
reaches a bad index on step 13. The [span checks](oracle/audit.py)
compare the failing step and text on both definite and indefinite
axes. See the [group study](sizing/research.md) for the K forms and
the arena limit. No new public language feature was needed.

[observed] The new [paired measurements](oracle/baselines/grid-seams/README.md)
compare the same optimized Rust source and K overlay under two
scopes. The sizing comparison includes placement. The full comparison
includes adapters, calls and storage. I checked the input checksums,
iterations and arm order against the preceding 150 integrated pairs.
The ordinary solve cost 3.85 times as much as Rust at the median. Its
median process peak grew by 425,984 bytes. Even the fourth of fifteen
time ratios favored Rust in every integrated workload.

[inferred] The two sizing-only medians disagree in direction, and the
repeated Rust control in the second run moved more than the measured
advantage. Neither result establishes section parity. The integrated
gap remains large. Keep shipping Rust and measure any change to the
call boundaries with both failure modes and the same live owners.
