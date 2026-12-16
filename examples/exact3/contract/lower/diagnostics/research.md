# Contract diagnostics port notes

## What the boundary measures

A lint request can arrive before type checking succeeds. Replaying only
the successfully checked roots missed these calls. The harness therefore
intercepts parsing in a second copy of the six authoring test families
and runs all four lint modes against the original private implementations.
The integration run uses the six unchanged tests. A type-only refusal
still comes from its own provider. The test file earns replay credit,
and no coverage is taken for the other providers.

A warning-producing compile starts from a checked, expanded root and
may already have diagnostics. The K schedule selects each visitor and
marks fresh occurrences, keyed routes and transform ownership. It keeps
the order of equal-priority rows and applies the ordinary cap before
the platform list, uncapped notices, colour sites and final deduplication.
The clock analysis uses a monotone set of origin bits, an explicit
evaluation stack, separate action argument bindings and a second pass for
reporting. The colour visitor stores source ranges and aggregates theme
references by declaration. A label stays white on an accent only if every
literal qualifies. Two equal colours can have different spellings.

The host projects immutable syntax and service replies and implements the
typed call sites. It stores Rust results and reconstitutes expressions for
downstream Rust APIs. The K code has no access to the Rust tree at build
time and calls no Rust function. The combined adapter replaces the two
parent modules and installs the K tags and three warning groups. Their
implementations remain credited to those groups. Termination has no
direct call in these files. See [the interface map](README.md) for the
remaining Rust dependencies and the reply format.

## Source reuse and friction

The standalone join uses the lead's base modules, syntax, number code,
shared records and foundation. The colour parsing subset is copied from
the lead vendor tree. Both the K CSS scanner and the one-scheme scanner
are local. CSS handles quoting, escapes and parentheses. The colour
scanner separately splits top-level values and ungrouped theme words.
The CSS reserved words, motion longhands, SVG refusals and placeholder
edits are local projections. Spelling and repair literals are committed.
No source table is regenerated from the Rust oracle during a K build.

The compiler imports the live records from the frozen sibling module.
The group join retains private functions and constants. A borrowed slice
could not be stored in a K row. Using half-open offsets into a single
validated generation let the parser compare and print original spellings.
An integer arena also could not be lent as a mutable slice. Instead the
K selector keeps diagnostic records, compares them with the foundation
predicate and emits indices. This avoids copying text. Final distinct
selection can still take quadratic time. The layout and navigation
bridges both named a module forward. Only the scratch navigation module
and its imports are renamed.

The parent assembler now resolves the colour and motion conflicts
through reviewed vendor aliases. The standalone library keeps one
copy of each declaration. [Notes for the lead](NOTES.md) explain the
different joins and the private colour snapshot.

## Evidence and limits

The reference run has 30 tests. The 1,650 unique vector rows contain
1,029 directly encoded Rust answers and 621 additional intermediate
protocol observations. Empty replies use a dash. The latter observations
pin ordering, spans, selected indices and requests whose final native
outputs are checked against Rust. They are weaker than independent Rust
answers for every intermediate byte. A single substitution or order error
can affect the remaining calls, so the final comparison includes the
whole ordered list. Every nonempty vector also executes with one byte
less than the required space. A failed write is discarded.

Seed 10348305 covers one million CSS repairs and a million colour
classifications against Rust. It also checks one million malformed
tree extents and one million invalid UTF-8 inputs. It covers byte values,
embedded controls, escaped quotes, empty names, repeated declarations,
nested values, large spans, wide colours and degenerate pairs.
Seed 840193662 uses parsed lint files and checked roots. One million
lint results span all four modes. One million warning results alternate
the public and styled entry points. Both compare complete ordered lists.
The generator is sampled. It does not exhaust the syntax space or
establish allocation success near the full u32 address limit. Valid
semantic tree shapes are a producer invariant.

The first sweep exposed missing witnesses for view and statement bindings,
a computed rename, conditional arm removal, an imported name, a match
binding in a different arm, CSS gap relationships and a sibling just
outside a route. The new cases exercise those distinctions. The check
also disables each operation at the shared adapter call and separately
discards its reply after K returns. As an additional
control, suppressing the helper lookup makes the native comparison against
the original parent fail. The integrated K navigation visitor performs
the corresponding lookup internally.

The review stress run gave the following single timings on this shared
Linux host. They include projection and result conversion in the K path.
They exercise size growth without establishing worst-case upper bounds.

| Lint input | Rust ms | K ms | Errors |
|---|---:|---:|---:|
| Reverse component chain, 1,024 edges | 39.11 | 70.90 | 0 |
| 4,096 good and 21 invalid literals | 263.83 | 680.69 | 20 |
| 96 nested ternaries | 0.027 | 1.418 | 0 |

## Time and peak memory

[The first baseline](oracle/first.tsv) and [the later samples](oracle/bench.tsv)
use the same 50,000 event-name repairs in each arm. The later seven
paired samples have medians of 13.19 ms in Rust and 21.84 ms through
K. The second Rust control median was 17.88 ms. Median process peak
RSS was 4,608 KiB in both arms. K includes input packing, ABI calls
and conversion back to owned Rust errors. On this shared host that
path took about 1.66 times as long as the first Rust measurement.
The samples measure neither the full warning traversal nor incremental
memory per diagnostic. No time threshold gates correctness.


## Build and verification history

The five event forms came directly from the authored test loop.
Changing one word in the event repair failed all five. The early build
certified 904 of 1,529 sites, including dependencies. Widening gave 990
vectors in 22 tests and then 1,203 in 34 tests on the three builds and
Wasm. The first seven paired medians were 12.70 ms in Rust and 16.50 ms
through K. The second sample still favours Rust.

Two early supplemental fixtures failed to parse. A component use needed
parentheses and the list length operation needed its method spelling.
The first complete visitor join also revealed a stale Cargo script and
two stale harness assumptions. After navigation moved to K it no longer
called operation 17 through Rust. The helper is now checked explicitly
in the native comparison. The first Wasm runner only counted diagnostic
exports and missed four schema tests. It now exports and runs all tests.

## Final results

On Linux x86-64, compiler 3214567e and base snapshot 007 approved
7,756 native library sites and left 4,415 residual. The Wasm test build
approved 7,935 with 4,435 residual. Both totals include dependencies.
All 84 tests passed on optimized native, ASan/UBSan, Pilot and Wasm,
including four schema tests. All 34 targeted faults failed on each of
the three native and Pilot arms. The new sweep refused all 60 sampled
changes across ten production files. Six changes per file with seed
2401 leave other potential mutations unexplored. Replaying all 1,650
rows recorded 20,907 calls across all 79 production K functions.

The integrated lowerer passed 205 tests with three ignored. Its 50,653
diagnostic calls include 186 warning schedules, 186 colour passes and
189 clock passes. The dependent exact-core-eval passed 25 tests with
20 calls to diagnostics, including five unused-lint schedules and
five filter calls. That dependent exercises a narrower interface than
the lowerer. All 27 individual operation skips were detected in separate
guards. The unchanged authoring target passed all six tests.

The lead resolved the old colour and motion collisions with reviewed
aliases. The parent now assembles 589 files. The diagnostics check
builds its own dependency subset.

## Audit follow-up

A probe with one space on each side of `light-dark(red,red)` returned
zero where Rust returned one. The Rust contrast helper trims before
looking for a pair. The ordinary function guard inspects the original
spelling, so applying trim to every colour would have admitted
` rgb(1 2 3) ` too. K now takes a trimmed slice only for the pair.
Seven new Rust answers cover spaces, Unicode whitespace, mixed case,
unequal and transparent colours, extra arguments, trailing text and the
ordinary-function distinction. The generator also pads a subset of its
equal pairs. One targeted fault removes the trim.

The older compiler scan mentions route invariants in other copies under
lower. The diagnostics library uses none of those loops. It also
describes missed byte comparisons with dynamic needles. The replay now
checks every output byte explicitly, rejects a deliberately wrong byte
of the right length, and exercises all 16 bytes of a span separately.
Production prefix, family and span tests compare ranges. The opacity
calculation uses typed single-precision operands.

The reference check traces all 27 operations through the same adapter
as the integration run. Bypassing each operation in turn must break both
a focused ABI comparison and the native reference suite. A separate
replay counts each function call in a scratch copy of emitted C and
requires all the committed answers again. The copies linked into the
Cargo tests carry no function counters. A visit proves execution only.
It cannot establish that every branch was reached.

An [audit repeat](oracle/audit-bench.tsv) of the event benchmark gave
37.93 ms for Rust, 55.43 ms for K and 30.10 ms for the Rust control
with 4,608 KiB median peak RSS in both arms. Both implementations ran
more slowly on this shared host. This sample predates the colour-only
correction and uses the same event path.

The [Update 7 samples](oracle/update7-bench.tsv) use the same event
workload on compiler 3214567e. The seven paired runs gave medians of
24.27 ms in Rust and 40.28 ms through K, including transport. The Rust
control median was 27.97 ms and median process peak RSS was 4,608 KiB
for each implementation. K took 1.66 times as long as the first Rust
arm on this shared host.

A warm Cargo target reproduced the intermittent build script failure
`tags.rs: fn tag has no match name`. The cached binary still read
`src/tags.rs` while the staged script named `src/patterns.txt`.
Both stages now keep the original build script and identical vocabulary
data at both paths. In the replacement stage an explicit module path
compiles the adapter from `src/tags/mod.rs`. The original vocabulary
source remains outside the compiled module graph.

## Archived verification

I extracted contract/lower and base snapshot 007 at 914c97362b with
`git archive`. With LANE, LANE_ROOT and RUST_TREE unset, the combined
release build produced the same K text as the full check. The fast
replay also passed. After supplying the new sweep results in the
archive I tested seven independent changes to the recorded inputs and
outcomes. Each invalidated the sweep check. The restored record passed.
The [response](AUDIT-RESPONSE.md) details these checks and the remaining
platform and size limits.
