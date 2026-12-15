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
and command names. Base snapshot 006 supplies UTF-8 validation, JSON
parsing, binary64 truncation, ceiling and half-away rounding. The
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

The 5,403 records include 13 alternate schema answers, seven schema
refusals, 21 JSON errors and one source-log descriptor. The 22 source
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
The build-time compiler reads raw plan and scene JSON bytes through
base 006. It follows decoded keys, keeps the last duplicate, uses the
reader's bounded stack and emits typed rows into temporary buffers.
No Rust source or schema files are needed to compile the K library
or run the committed replay. At Cargo build time the host reads the
two original files and supplies them to K. It renders the results in
Rust syntax for the old consumers. The group runtime uses precompiled
format 7 masks and schema constants. The matrix checks the regenerated
tables against that snapshot and the original build script. Future
kernel schemas still need the corresponding field types and bindings.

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
were 10,878,383 ns Rust, 13,104,525 ns K, and 12,247,918 ns for a second
Rust control. The K median was 1.20 times the first Rust median. The
machine was shared and the samples varied widely. This does not
establish an application speed ratio. The input used 262,144 bytes,
the K archive was 152,298 bytes, and the combined process peaked at
23,808 KiB RSS. Neither predicate allocates per call. RSS includes the
Rust harness and cannot isolate K heap consumption.

The separate differential takes binary64 integral operations from
Rust libm 0.2.16. All 314 raw inputs, including both signs of zero,
non-finites and values around half and integer thresholds, matched.
NaNs compare by class. Every other result compares bit for bit.
On this Linux x86-64 host the platform predicate, round and ceil each
differed from the libm result on zero inputs. Maximum bit distances
were zero for all three.

## Earlier differential results before the independent audit

On compiler 2f0700f0 the library had 560 sites approved and 326 residual.
Wasm including replay had 1,131 approved and 486 residual. The native
optimized, sanitizer, Pilot and freestanding Wasm runs each passed 89
batches, including malformed-input and publication checks. A separate
run of check.sh replay used a scratch copy of the group and types.lsrk,
an empty output directory and no RUST_TREE.

kmutate with seed 71 selected six faults per production file. All 60
were refused by the Wasm comparison or build. This is a sample of 2,856
candidate faults across ten files. Compiler refusals are included in
kmutate's count. The additional bypass check replaced the body of each
exported catalogue function in turn with a zero or false return. All
44 variants compiled, ran and produced a failing Wasm batch. These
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
The original native matrix compared 140,864 ordered rows across all
128 masks. It checked full NODES, PROPS, STYLES, STATES, ROLES, KEYBOARDS
and PAGE_TABLES entries and keys for SUPPORT, LIST_SUPPORT and UNREAD.
The audit led to the full payload comparison below.
The earlier three-arm success was insufficient evidence for native
target selection.

The expanded target comparison initially passed laser test and
failed the Wasm Lean cutpoint check for cp_catalogue_batch. Moving
the entire target case into cp_catalogue_target kept all assertions
and verified on all arms. The replay now batches eight target vectors
at a time. This is separate from the desktop Rust integration, which
uses the portable target.

## Build and integration audit

A clean archive at 2cd287f34 included the group, the frozen types
file and published base snapshots. With RUST_TREE unset, an empty
target and a new compiler cache, the K tool regenerated schema.lsrk
byte for byte. All 112 batches passed on all four executions.
The latest integration join at 74a884c05 passed laser check across
the eleven landed groups with zero diagnostics.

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

## Compiler update and schema rerun

The previous pass used compiler 2f0700f0. The silent findings for core-plan list seven false alarms
and zero real or unchecked cases. The joined declarations have no
duplicates. Compiler checking resolved all calls. The runtime has no
arena exports, Slice[i64] values, f32 literal arithmetic or large local
arrays. The checked nonliteral eq_at calls have a length check or an
offset into validated storage. New unequal, short and matching needle
tests run on every arm. Signed zero, NaN and infinity are distinguished
explicitly in the replay comparator.

The schema input remains a byte slice through the adapter. K builds
a flat index while consuming base_pull. Each node has a tag, the index
after its subtree and two payload words. Decoded strings share a pool.
An object scan keeps the final matching key as serde_json::Value does.
This is input-sized scratch, independent of call stack depth. The
decoder's nesting limit follows serde_json. The request protocol
publishes only after both document projections succeed. A short
workspace, unsupported format, unknown header codec, missing heading,
unknown state property or absent valued state is a refusal.

Thirteen compact alternate schema cases use the unmodified stock build
executable as the oracle. The first vector-enabled fixture omitted
vector_version and caused the original scene selector to panic at
scene/vector_build.rs:45. The fixture now supplies the required data.
The K compiler also checks these prerequisites. The first capacity
probe expected a refusal at 32 bytes. The three pool labels together
require 30. The corrected probe checks success with 30 and refusal
with 29. A mutation that removed the final array bound in the tuple
reader survived the initial six generator faults. The nested array
test now tries to read through a one-element tuple into its sibling.

The native generator uses seed 0x174cb562a0d39. Its plan and scene
streams each contain one million documents. Each stream has 460,335
JSON refusals, checked against serde_json::from_slice into Value.
The grammar varies nested objects, duplicate keys, numbers,
whitespace, UTF-8, surrogate pairs, control characters, truncation,
the recursion limit and each possible suffix byte. Successful
documents compare ordered row counts, groups, decoded names and
both payload words. Refusals compare label, status and byte offset.
The other
million cases call the original catalogue, support, terminal, source,
link and feature code and compare the corresponding K entry points.
The generator prints the first mismatch. This is sampled semantic
coverage. It does not enumerate every possible schema or Rust panic.

The first capacity probe and the first mutation sample produced the
following diagnostics before the test corrections.

```text
FAIL test_cp_catalogue_documents: pilot=Ok(6) arm1=`test_cp_catalogue_documents 0 6` arm2=`test_cp_catalogue_documents 0 6`
SURVIVED generator.lsrk:66  `at>=t[arr+1]` -> `false`   if at>=t[arr+1]: return 0
```

## Independent audit and compiler update 4

See [the response](AUDIT-RESPONSE.md) for all eight findings and
the regression inputs. The major correction was separating the
admission macro arguments from the materialized runtime cache.
The first version had no derivation for the cache. K now consumes
the argument lists from rules.lsrk, sorted kernel names and kinds
and two existing K functions. Paint supplies cp_field from
paint_field.lsrk. Schema supplies sc_length_spec from node.lsrk.
The standalone join selects these from unchanged vendored copies.
They are absent from the runtime join because the runtime consumes
the compiled table.

The admission input lists retain the original ordering of RHS
expressions, independent of property enumeration. Explicit rules
win over default dispositions. The compiler checks the SVG grammar
but keeps the four coordinate endpoints as columns. It records
reader and carried rows independently, selects native metadata and
field-event groups, assigns the two ranges of unread bits and computes
the FNV slots. Group 6 is used for runtime lookup, so the matrix also
queries it directly for every selected key.

The union at mask 11 uses 721 rows, 3,607 metadata words including
the two-word header, and 6,997 name bytes. Tests cover publication
at exactly those capacities and one unit short in either buffer.
The mask gate now checks 183,296 ordered rows across fourteen tables,
including every Lower and UNREAD value. The comparison compiles a
single stock superset of the expressions used by the 128 builds. An
unseen expression or differing key order fails the comparison.

The new adapter probe compiled the private modules in the overlay
with the same stock dependencies as the harvest and a disposable
instrumented ABI. It regenerated identical records. Disabling each
of the 32 default runtime bindings in turn produced a mismatch or a
failed assertion. The original Rust tests run separately without
the instrumentation. Only the default Rust target runs the full
integration suite.

The initial replay failed with a repeated helper name at the join.
The new rule lookup now has its own name. The Rust probe also needed
a writable view of Plan's data before putting a byte into its pool.

```text
[LSR0102] duplicate function `cp_catalogue_pair`
error[E0599]: no method named `push` found for enum `Cow<'static, [u8]>`
```

On 9d7587d8 the library had 708 approved and 386 residual sites.
Wasm including the replay had 1,548 approved and 592 residual sites.
The additional checks cover the enlarged build compiler and tests.
The remaining checks stay enabled. The native three-arm test and
Wasm each passed 112 batches. All 74 kmutate samples from 3,634
candidates, both audit faults and 46 individual K entry bypasses
were refused. This is a sample of comparison, constant and control
flow edits. It does not exhaust the mutation space.
