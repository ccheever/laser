# Styles experiments

## Fixed colour

The first comparison uses the unused token in hello/bound_display.rs,
then varies the value, kind and query. Rust reads the original Plan through
THEME.colour. K borrows a flat row table and returns the original byte
span. Its lookup validates spans and UTF-8 and preserves first-match
semantics. Neither lookup allocates. A separate generated comparison
changes one million inputs in the value slot. Plan construction and
conversion are outside the benchmark. Keep shipping Rust. Peak RSS
includes the executable and plan and cannot isolate a borrowed slice.

The first native baseline on the release pair measured a median K/Rust
time ratio of 10.71. The results in baseline.json vary widely. The Rust
input is already trusted while the K ABI checks the complete byte ranges
it reads. The benchmark includes the ABI but excludes packing. There is
no evidence of performance parity.

## Staged operations

The standalone join uses the same bound types and requests as session.
The num decimal grammar and binary conversions are from the num port,
and the font range, overlap and keyed schedule come from core. The
selected core declarations are taken from the copies under vendor/core.
The lead already supplies the bound definitions, Num records and base
text helpers, so join.txt omits those standalone dependencies.

A fixed storage slot for the column dispatch id suffices for replacement.
The typed static host callback still needs representation in a shared
store. K cannot reclaim the Box leaked by the Rust adapter. For panes,
separate saved and candidate sets keep a rejected core turn from
overwriting the old style. The session must still loan an ordered store
and publish the candidate. A local observation starts from gaps supplied
by the caller. It does not prove that the caller walked the correct tree.

## Differential coverage

The oracle links the stock exact-core-plan library and reads the theme
entry in tests/hello/bound_display.rs and the percent cases in
tests/hello.rs. Private predicates are extracted verbatim from the
pinned files into a separate scope. They cover heading classification,
numeric display, font resolution, stack parsing, translation axes and
href. The scene cases feed the same rules to the pinned core StyleIr
and LayoutProgram and compare every emitted byte. This is limited
fixture harvesting. No claim is made for whole Rust test files or for
a private function exercised only through an extracted copy.

The 348 rows include 90 style ids, 72 colour cases, 37 stack strings,
36 calculated lengths, 22 other literal cases, 21 translations, 21 font
sizes, 19 links, 14 field numbers, 14 level checks and two layouts.
The test generator uses raw float payloads. The absence marker for a
CSS number is outside the finite domain. It does not treat the sign
of a computed NaN as meaningful. The number formatter compares bytes,
including NaN, signed zero, infinities and the smallest subnormal.
The optimized generated comparison changes a million colour inputs
and another million sets of scalar, literal, translation, offset, stack,
percent, href and detent arguments. It also challenges invalid UTF-8.
Those loops run on the native release library. They are separate from
the smaller three-build replay. No platform transcendental function
is used by these paths.

The first fixed-colour baseline used a single warm-up pair, then nine
pairs. Median elapsed time was 235,785,208 ns for K and 26,388,167 ns
for Rust. Median peak process RSS was 1,824 KiB on both arms. The
median within-pair ratio, 10.71, differs from a ratio of medians.
The shared host was under load. These are observations for that slice.

## Mutation findings

The committed kmutate logs are historical samples, without cache reuse.
Across 110 attempted changes, 104 were initially refused and six exposed
gaps in tests. Columns covered all 14 enumerated mutations. The first
theme and field samples took 40 each. The other eight implementation
files took two each. This is far short of an exhaustive campaign. A
kmutate refusal can include a compile failure. The separate seeds.tsv
gate requires a complete compiler test entry and an actual failing test.

| Survivor | Regression |
|---|---|
| field line 35, unconditional host-style branch | Ordinary fields and each absent description input |
| literal line 40, omit missing name guard | Unknown token, scalar and fixed literal |
| resolve line 61, skip every table | Unrecognized contextual table |
| resolve line 73, recognize metadata without a contextual host | Head in an image-only product |
| root_font line 54, ignore mounted and stateful gates | Absent mount and disabled state |
| scene line 9, weaken the capacity disjunction | Each slice one entry short, untouched sentinel, all three operator positions |

## Dependencies and remaining work

base 007 provides the Unicode whitespace data, UTF-8 reader and
number writer. fields.lsrk and number.lsrk are whole copies. The
standalone builder selects required definitions from text.lsrk. The
parent supplies the base declarations only once. The num copy supplies
CSS and binary parsing. Local theme.lsrk implements span trimming and
literal.lsrk handles the presentation units. family.lsrk implements
stack tokenization and comparison. resolve.lsrk handles the contextual
catalogue additions. The core snapshot provides range, owner overlap,
keyed ordering, text interning, layout schema and binary encoding.
The selected VM declarations are checked against their vendored files.
The adapter never reads stock Rust to generate production K.

The display and paint dispatch fragments are checked against the
landed sibling sources when present. shared/bound_types and shared/bound
are copied for the standalone build. The group manifest defers to the
parent for all four. The first record of an early compiler diagnostic,
the remaining session boundaries and a callback reproducer are in
BLOCKERS.md. The current approach to publishing a typed callback uses
a borrowed Rust provider on each side of the K request. The callback
target cannot be retained as a public K function parameter.

The standalone field adapter maps the untyped input to a tag, then K
decides the operation and prepares any diagnostic. It does not replace
the core Turn. The scene driver still asks Rust for node kinds, rules
and encoded StyleIr. A successful descriptor replay cannot demonstrate
the correctness of plan lowering. The display form table accepts
lexical ranks from a provider and cannot by itself validate that the
provider found every guarded choice. The split carrier encodes equal
StyleOperands with the same loan. It cannot recover an unpublished
candidate after the external provider retires that loan.

The Rust overlay is a measurement tool. It serializes finite inputs
for fixed-width slices and has no segmented protocol for a packed
pool over u32::MAX. That limitation and outstanding loan lifetimes
prevent a full claim. The per-entry controls return a binding error
before K runs and require a named original test to fail. They only
cover entries observed in passing tests. They do not prove that a
replacement returning the original answer would be detected.

## Reproduction details

The differential run tested the production source and twelve internal
checks. All 360 cases passed on all three laser test arms and wasm32.
The 23 explicit mutations each produced at least one failing test in
a complete test entry, including each previously surviving condition.
The production Lean result is 752 approved and 623 residual. The
instrumented integration adapter adds one residual site in a scalar
bridge. The wasm32 suite had 3,072 approved and 631 residual, including
the generated tests. The native production counts rose from 321
approved and 270 residual as the graph grew.

The integration control came from the same unmodified pinned tree.
For the expanded run I kept the stock logs and reused the first
adapter's isolated workspace and target after replacing the adapter,
regenerating the bindings and rebuilding the archive. The clean check
creates fresh scratch directories. The first overlay ran 457 plan
tests successfully and failed the census check. The original and
adapted exact-core-cost tests each passed 35, with 17 ignored.
The initial record preserves both the diagnostics and the two hashes.
The CLI parity gate compares named outcomes and the census. A parity
result cannot advance a row through the known upstream failure.

The expanded adapter also matched the stock cases by name. It reached
457 passes with one stock census failure and 35 dependent passes with
17 ignored. The two 16,499-byte census outputs agree. Of 36 binding
entries, 25 had a passing Cargo test that failed after a forced early
return from that entry. One further entry was observed only on the
already failing census path. The remaining ten were unobserved.
Direct ABI probes ran on those eleven entries separately. Each probe
passed with the generated binding and refused its own early return.
The geometry probe also compares against the original OwnerBlock for
positive and negative gaps, cover and consumption. These probes add
no Cargo test counts. The direct controls and named cases are listed
separately in evidence.json. A repeat of the literal, resolve, root
font and scene samples found no survivor in eight attempts.
