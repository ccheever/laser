# Catalogue study

The native import of CpAdmissionHost lets the viewport predicate use the
same representation as the joined library. The first 28 Rust calls cover
every host and column pair including absence. Comparison runs all three
arms. This pure predicate allocates nothing and establishes no facts about
schema selection or lowering. The reference harness compiles private modules
by path against the same dependencies as the linked crate.

## Selection and lookup

The immutable format 7 snapshot stores declaration order separately
from an open-addressed index. Property ids have holes. Searching sorted
ids avoids silently mapping a retired property to its successor. At the
first replay the harness used dense role indices for the image-inclusive
table. All arms rejected the first role after the omitted image and img
alias. The harness now maps those indices before checking the adjusted
ordinal and the text. All 4,173 rows then agreed in 41 batches.
The loader supplies the flags for scene admission, native readers, image
support and the no-std exclusions. Names and lowerings are K data.

Local dependencies include the format 7 TypeKind vocabulary, the fixed
list-row-inset metric projected from kernel/schema, style and field tags
and command names. Base snapshot 004 supplies UTF-8 validation. Snapshot
005 supplies binary64 truncation, ceiling and half-away rounding. The
core-eval wire roster and plan semantics supply call and host source
membership. The standalone join selects the needed declarations. The
crate join reuses its existing dependency definitions. Whole-package
speed and configuration parity are still open.

## Inputs and ownership

The final harvest links exact-core-plan and resolves Cargo artifacts
from the locked build's JSON messages. It compiles the original private
modules by path against those artifacts. The private Links receiver in
this probe carries only the capability bits read by rows.rs and a real
opcode function. Rust's table generator runs in scratch for all 128
combinations. These vectors compare the suffix, image eligibility,
selected nodes and property, role omission and ordinal adjustment,
keyboard presence, three conditional carried ids and two readers.
They sample the target-dependent data. They do not assert that every
key is present in every product.

The 5,362 lines include one source-log descriptor. The 22 source
queries reuse it. Lookup combines the nodes, properties, styles, support
rows and list rows with Stdlib, TypeKind, Opcode, the used and missing
keys of tests/census.tsv and deliberately bad names. The 971 lookup
rows each check default, terminal and eight host/viewport outcomes.
There are 1,002 numeric name queries and 741 link decisions across
13 capability masks. Terminal projection is instrumented for both
count and result. The 128 header combinations and 32 module combinations
compare ordered labels. Individual field rows distinguish semantic
presence, omitted defaults and paired gate visits. Interleaving across
multiple tables is exercised by integration. This is a projection of
crate test inputs. No Rust test path belongs to this group and no
complete test-file replay is claimed.

K owns the UTF-8 comparisons, sorted search, immutable data, probe
chain, numeric predicates, filters, decisions and the classifications
written into the caller's store. Sources scans the classification log
from the end. This preserves overwrite order when a module
shadows a fetch and the special case where a local provider is skipped.
Lookup in the source log costs O(n). Repeated source lookups on a large
plan may regress. Name lookup in K uses O(log n) comparisons. The
temporary copy from Rust tuples to a dense id slice costs O(n) per
adapter call. Native K callers can pass the same borrowed slice across
queries. The standalone benchmark does not measure either cost.

The static schema materializes pinned declaration order, payloads, the
hash index, reader/carried classifications and strings. In particular
the ordinal gap from retired properties stays visible. Plan TypeKind
and Stdlib names and kernel StylePropId/Field tags are local projections.
No schema generator, filesystem read or code emission happens during
a K build. The scratch Rust bridge marshals these values and calls K
at runtime for the original function bodies. The adapter's constants
executable calls K for the constant part of the original build. The
remaining Rust crate owns the Plan and calls its visitors. No generic
renderer or parser for a new version of plan/tables/format.json or
scene/tables/scene.json is provided here. This limits build.rs coverage.

## Testing lessons

The six survivors of the early fixed-seed pass were two group numbers
(CP_STYLES and CP_HEADERS), an invalid column, two UTF-8 conditions and
one insufficient-capacity condition. The revised checks exercise each
boundary, verify unchanged output on rejection and consume ordered
header labels. The flag reader also needed to ignore Cargo's final
build-finished event, which has no package_id. A stale dependency built
from a scratch copy caused a NotPresent build-script failure in an
early probe. The stock harvest, stock test suite and adapted test suite
now have disjoint artifact directories. The original source tree and
fixtures are immutable. These are harness findings, separate from the
reference failures in BLOCKERS.md.

The frozen record import avoids maintaining another admission-host
type. The ordered join keeps one definition of each symbol. We retain
the join for the lead's multi-group build and the selected vendored
declarations. The compiler update to 2f0700f0 arrived during a mutation
run. The earlier partial run was stopped and the whole gate restarted.
The two requests the K interface cannot express directly, a borrowed
field and a callback, have minimal examples in BLOCKERS.md.

## Integer predicate baseline

[Raw samples](baseline.txt) use 32 passes over 32,768 seeded u64
payloads in an optimized Rust executable. It calls either the original
vocab predicate or the generated K binding. Each sample has 1,048,576
calls and a verified count of 498,688. Across 11 pairs the medians
were 18,517,216 ns Rust, 26,979,759 ns K, and 18,257,286 ns for a second
Rust control. The K median was 1.46 times the first Rust median. The
machine was shared and the samples varied widely. This does not
establish an application speed ratio. The input used 262,144 bytes,
the K archive was 71,356 bytes, and the combined process peaked at
18,432 KiB RSS. Neither predicate allocates per call. RSS includes the
Rust harness and cannot isolate K heap consumption.

The separate differential takes binary64 integral operations from
Rust libm 0.2.16. All 314 raw inputs, including both signs of zero,
non-finites and values around half and integer thresholds, matched.
On this Linux x86-64 host the platform predicate, round and ceil each
differed from the libm result on zero inputs. Maximum bit distances
were zero for all three.

## Differential results

On compiler 2f0700f0 the library had 227 sites approved and 63 residual.
Wasm including replay had 660 approved and 206 residual. The native
optimized, sanitizer, Pilot and freestanding Wasm runs each passed 80
batches, including malformed-input and publication checks. A separate
run of check.sh replay used a scratch copy of the group and types.lsrk,
an empty output directory and no RUST_TREE.

kmutate with seed 71 selected six faults per production file. All 54
were refused by the Wasm comparison or build. This is a sample of 1,823
candidate faults across nine files. Compiler refusals are included in
kmutate's count. The additional bypass check replaced the body of each
exported catalogue function in turn with a zero or false return. All
42 variants had to compile, run and produce a failing Wasm batch. These
faults exercise each K entry. They do not prove that every Rust caller
makes the correct dispatch under every configuration.

## Selection regression

Checking the role, reader and Head samples alone missed a native-only
error. Comparing the complete SUPPORT key order for mask 1 found 350
K entries and 358 Rust entries. Head shares its Metadata lowering with
SvgCircle, SvgEllipse, SvgGroup, SvgLine, SvgPath, SvgPolygon,
SvgPolyline and SvgRect. Filtering that payload also dropped all eight
SVG keys. The K filter now compares the key itself. The target vectors
compare the total selected count and all eight lookups for each mask.
The additional native matrix compares 140,864 ordered rows across all
128 masks. It checks full NODES, PROPS, STYLES, STATES, ROLES, KEYBOARDS
and PAGE_TABLES entries and keys for SUPPORT, LIST_SUPPORT and UNREAD.
The earlier three-arm success was insufficient evidence for native
target selection.

The expanded target comparison initially passed laser test and
failed the Wasm Lean cutpoint check for cp_catalogue_batch. Moving
the entire target case into cp_catalogue_target kept all assertions
and verified on all arms. The replay now batches eight target vectors
at a time. This is separate from the desktop Rust integration, which
uses the portable target.

## Build and integration audit

The final clean run with RUST_TREE unset used an empty target and
passed all 80 batches on four executions. The join of index, catalogue,
bytecode, clocks and session checked with zero diagnostics. The
full join remains blocked in two other snapshots as recorded in
BLOCKERS.md. The shared schema is unchanged.

I compared the overlay to the immutable tree after preparation.
Of 153 files under engine/core-plan, only the six assigned paths and
the extra binding module declaration in src/lib.rs differed. All 32
files under engine/core-cost were byte-identical. The portable Rust
adapter still emits unused-item warnings for the public constant
tables and unused imports in configurations where the consumers only
call K. Warnings are enabled.

Both stock and K-backed executions had 457 passing core-plan tests
and one failing census, plus 25 passing and six ignored core-cost
tests. The 603-line, 16,499-byte candidate files matched. The
committed gate compares every byte, records both hashes and returns
failure for the outstanding fixture mismatch. See REPORT.md and
BLOCKERS.md for the diagnostic. This blocks rung 3.
