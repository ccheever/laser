# Web derive study

## Runtime selection

The K writer owns the four cache configurations. It borrows a caller
buffer and returns a length or refusal. All four exact-size writes and
one-byte-short retries, plus bad flags, passed on the three arms.
Both scope and journal mutations failed. The initial Rust harness takes
the private functions verbatim from derive.rs and events.rs, with the
original JS. This leaves linkage to the full crate to the integrated run.

The host allocates 512 bytes per K runtime result, converts it to an
owned String, and validates UTF-8. The largest result fits. K itself
uses no heap for runtime emission. Rust allocates an owned string and
intermediate replacements. The comparison includes their cost.

The import of WebSpan from the frozen declaration file avoids copying
the type. Explicit labels make byte writer chains long, but keeping
negative results through each append gives one publication point.

## Leaf updates

All 131 leaf cases match the original writers in an isolated plan
fixture. They include every combination of the six flags, exact output
bytes and the exact error for each missing or duplicate work and DOM
hook. The K test repeats each successful write with one byte too little.
The 4 KiB helper scratch holds only a fixed template with finite edits.
Neither the supplied code nor its resource indices need to fit there.
Shared base text snapshot 006 provides UTF-8 validation. The constant
hooks from bindings and shapes are embedded as literal matches. The
Rust harness reads the original hook spellings on every replay.

Node and arm triples replace parent references. The caller supplies facts
from projection, active and bindings. K walks ancestry and removes slots
on any incompatible use. The passive-list tests compare selection on
four real plans in both release modes. They still use Rust for access
and the lifetime of the slot set.

## Visit writes

[observed] Moving callback and branch joins into web_derives_join cleared
the earlier cutpoint failure. K owns vertex, edge, worklist, branch,
callback and local arenas for one call. Inputs are decoded instructions
and site facts. The adapter still resolves the original plan and maps
sink identities. It cannot yet transfer a whole generation by handle.

[observed] The initial arity fixture, like the K array, counted only
declared parameters. The generator in plan/build.rs adds the implicit
locale. The new replay includes every function and all nonempty
functions with one argument missing, in both graph modes. The graph
fixture uses the Rust stack walker and closure verbatim. A separate
native check compares one million deterministic text mixtures.
The thirteen targeted mutations each run an affected case. The first attempt
at a scope mutation ran only the unscoped, unjournaled fast path,
so that mutation escaped until the selector was corrected.

## Derive decisions and validators

[observed] The writer separates owner resolution and body lowering
from byte publication. K checks the immediate opcode suffix for fields,
keeps an input once by byte order, traces mutation continuations, checks
range writers by action and emits the validator map in settlement order.
The projected inputs also exercise top-of-navigation reads. The
declaration and invocation writers share flag values for a joined scope.
The private Rust writer fixture passes lowered syntax, slot facts and
scope frames. Tests in the linked scratch tree cover actual Contract plans.

[observed] The projection does not supply the full active walk, lexical
scope or generation caches. Rust still owns their orchestration. In the
first comparison with the real dependent, the same five routes tests
failed on the adapter and a separate stock checkout. The byte records and
the keyboard seed are not updated. See the two failure transcripts.

[inferred] Eagerly materializing active facts for the scalar boundary
can cost more than the original short circuit. Repeated traversal and
memory use by those temporary tables are unresolved. The remaining
scope and address providers belong to other web groups. Keep the
caller and shipping implementation in place. There is no proposed
language change from this section.

## Compiler and ownership audit

[observed] The rerun used K 335a4d45 and Rust 1.100.1. One leaf
cache search used a variable needle. The replacement compares the
whole candidate byte by byte. Four added cases exercise same-length
near misses and a real match following a near miss and non-ASCII text.
The first rerun failed test_web_leaf_67 and test_web_leaf_134. The
vector generator had printed JSON Unicode escapes in K byte strings.
Writing each non-ASCII byte with its hex escape fixed both cases.
The remaining eq_at has a literal needle and a length check. The
joined definition scan found no duplicate name. Release checking
rejects undeclared calls. The implementation uses no f32 arithmetic,
Slice[i64] or positive arena reservations. The largest local byte
array holds the fixed 4 KiB leaf helper. Arbitrary bindings and indices
are appended to the caller output. Numeric boundary cases cover both
signs of zero, NaN and infinity by classification.

[observed] K now pushes and pops pending bodies with an explicit
open-addressed set of (offset, length) keys. Pop marks a body, preserving
the first refusal under aliasing. The caller grows the stack on -1.
A byte arena unions unordered slot reads. A word arena could not lend
a slice at this pin. A byte mask avoids that loan and a sort, with a
full slot scan even for sparse inputs. K also marks the union of
action writes and parameters, then sorts reached sink keys by tag
and payload with a heap per site. The attachment owner supplies sites
in enumeration order. [The probes](repro/README.md) locate the three
unresolved owner contracts. Tagged rows and indexes carry data once
it is available. The missing operations require access to the parent
generation. No filesystem, network, clock or serde operation belongs
to these three production paths.

[observed] The [text generator](oracle/generated.rs) compared one million
draws each for token classification, first-sensitive selection, field
projection, input ordering and leaf emission against Rust fixtures.
It encountered 71,424 invalid UTF-8 inputs and 697,581 hook refusals.
It checks public hook error bytes and the boundary refusal for invalid
Rust strings. A [second generator](oracle/writers.json) compared a
million calls, definitions and boot validator outputs each, including
71,424 invalid encodings. Its fixed vectors still come from an unlinked
Rust executable. The generators exercise the projected interfaces.
They cannot replace stock-plan comparisons.

[observed] A [third generator](oracle/structures.json) checked one
million sets of decoded rows against Rust collection models. It
compared slot positions, write and parameter masks, sink order and
uniqueness, and 24 million interleaved stack and seen-set operations
including retries. It checks projected facts and data structures.
Rust still resolves those facts on live plans.

[observed] Update 6 permits nested records and borrowed arenas in
sibling calls. The current owner records still expose u32 indexes
without the tables. Rerunning all four probes gave the same diagnostics.
The first scratch comparison stopped on an unexpected pin difference.
Between 91ed8193 and 335a4d45 the standalone and joined native archives
and wasm modules were byte-identical. I stopped the older run after 30
completed integration targets when the pin changed. The old driver
exited 143. The full suite and benchmarks started afresh on 335a4d45.
The earlier leaf median was 2.743 times Rust. Every paired run on both pins favored Rust for that helper.
The new graph range crosses one.

## Timing and memory on 335a4d45

[observed] The [paired runs](baseline.csv) and [process peaks](baseline.json)
use the protocol in README.md. Columns below give the min, median and
max K/Rust elapsed ratios and the median of three process peaks in bytes.
The final column is the median ratio for a repeat Rust run.

| Section | K/Rust | K peak | Rust peak | Rust/Rust |
|---|---|---:|---:|---:|
| Derive cache runtime | 0.027 / 0.108 / 0.286 | 2768896 | 2867200 | 1.174 |
| Leaf helper | 1.613 / 4.548 / 9.043 | 2752512 | 3424256 | 0.766 |
| Two-store graph | 0.355 / 0.486 / 3.817 | 2719744 | 2850816 | 0.998 |

[observed] K loses every leaf pair. The fixed helper requires a 4096-byte
scratch array plus the output. The reference uses String replacements.
The runtime comparison includes fresh owned output on both sides. The
graph fixture feeds K a prepared program. The Rust code walker takes
an owned instruction sequence, which the fixture constructs each call.
Both use private graph storage. These are section measurements. The
resident peaks include the executable and allocator and the small plan
fixtures. They cannot resolve individual allocations.

[inferred] The leaf writer scans the same buffer for many hooks. In an
integrated optimization pass, profile matching separately from shifting
and the ABI. Preserve cardinality, failure order and the ability of
a later hook to see earlier changes. Include expression lowering and
program packing in the graph comparison. These microbenchmarks exclude full publication. Sustained memory
and production optimization settings remain unmeasured. No
replacement or performance parity follows from these samples.

## Author assessment

[observed] Flat integer descriptors are sufficient at this boundary.
The scratch join uses the expression group's dependency closure, with
base_compare from snapshot 006 beside its existing validation functions.
The standalone import of WebSpan from types.lsrk does not need source
joining. The graph fixture's small call-arity table is local. This
lane does not reimplement active, address_payloads, expression lowering,
plan generation or publication. It borrows projected results and uses
the reference providers for the linked trials.

[inferred] Separate control-flow helpers and fixed-width checked cursors
were sufficient. The missing work concerns provider interfaces and
end-to-end evidence. No distinct language change merits a sub-RFC here.
The lane brief excludes reviewers. Astra, Fable and Neon have no reviews
in this handoff.

## What the checks establish

[observed] The stock crate regenerated 107 answers from inputs alone.
This includes all four derive runtime edits, 59 disabled, turn, wire
and work cases on the real shop and saves plans, and 44 autofill
classifications. Two private operations need test-only accessors.
The original Rust sources are byte-identical prefixes before the
test-only additions. Only this subset earns differential credit for
the three partial sources. The other 537 inputs use isolated Rust
functions and fixture types. Their agreement is useful for debugging
but cannot establish full plan behavior.

[observed] All 644 vectors and seven additional checks passed on
optimized native, native with ASan and UBSan, and Pilot. Standalone
and joined wasm each made 1,020 calls. Each of thirteen targeted source
changes was refused. The seeded kmutate sample refused three edits per
implementation file. All three sources remain partial.
The added cases for alias arities and boundary conditions cover faults
that earlier runs accepted. There are no survivors in the final sample.
The sample does not establish exhaustive mutation coverage.
All 34 individual wasm bypasses broke replay assertions. The linked
check separately requires each recorded test-to-export edge. An early
probe confused the input and inputs names. Matching complete tokens
removed that ambiguity.

[observed] For the first test recorded per linked entry, 18 bypasses
exited nonzero and nine were caught only by missing calls. The full
[bypass run](oracle/bypass-cases.json) tested every observed test and function pair. All 132 lost the expected
trace. Of those, 56 exited nonzero and 76 passed libtest. The credential
test with an elapsed-time assertion changed exit status between runs.
An exit alone cannot establish a semantic difference. The six entries
with no failing libtest when skipped were flat, hook_error, leaf_reads,
range, standalone and transaction. Keep the individual wasm assertions.
The adapter tests alone are insufficient for those behaviors.

[observed] A routes trace interrupted one libtest progress line. Counting
names only from those lines found four of five failures. Collecting the
last failure list per target recovered all five and excluded an inner
browser test from the stock comparison. Evidence uses the corrected
collector. The ordinary harness includes the generated writer and
collection checks.

[observed] The native adapter runs original Rust tests in a private
tree. It exposes a trace only on request. Some tests use an inlined
constant or stay in the engine or bindings. Three additional tests
drive those inputs through K, comparing the runtime template, modal
validators and definitions, and passive-list selections. The HTML for
both modal modes and the initializer page and the runner JSON from the
original fixtures agree byte for byte with an unmodified control.
The test files get replay credit only. This does not prove all three
builds for these fixture paths.

[observed] Like the standalone oracle, the scratch adapter cannot
make an opaque borrowed plan into a checked owner. It calls K on
projected inputs, ships the literal runtime as constant data and
still invokes Rust services and orchestration. No external library
algorithm was needed for these K routines. The local stdlib arities
come from the plan schema plus implicit locale arguments. Rust and
K graph comparisons exercise all arities, including the localized ones.

## Reproduction issue

[observed] The first optimized publication comparison put both copies
of the package in one Cargo target directory. The stock build succeeded.
The linked build stopped before sampling with the following error.

```
error[E0463]: can't find crate for `derives_k`
    --> web/src/lib.rs:1465:1
     |
1465 | extern crate derives_k;
     | ^^^^^^^^^^^^^^^^^^^^^^^ can't find crate
```

The rlib existed. The two packages have the same identity but differ in
the build script that passes its search path. The harness now keeps
stock artifacts under a separate control directory, also for the routes
control. The publication benchmark checks the web optimization level
in Cargo's artifact records and requires a traced K call in each linked
warm-up before accepting timed runs.

## Integrated cost

[observed] After separating the builds, the first JSON reader stopped
on a warning with `KeyError: 'profile'`. Only compiler artifacts carry
the profile. Parsing those records confirmed level 3 for the web library
and both tests on both builds. The warm-ups verified entry to K on the
linked side and no K calls on stock. Every timed run matched all exported
HTML bytes. [Raw samples](publication.csv) and [peak memory](publication.json)
cover nine paired runs per fixture. Ratios give minimum, median and
maximum elapsed time. Memory is the median process peak in bytes.

| Publisher test | Linked/stock | Stock repeat/stock | Linked peak | Stock peak |
|---|---|---|---:|---:|
| Modal release and development | 0.512 / 0.846 / 1.204 | 0.456 / 0.847 / 3.487 | 45285376 | 45547520 |
| State inputs | 0.710 / 0.981 / 2.089 | 0.629 / 1.118 / 1.394 | 42106880 | 42205184 |

[inferred] Both intervals cross one. Process startup and output storage
are included. The slowest repeat modal ratio was 3.487. The profile
keeps Rust assertions and the other packages' test settings. This measures a partial adapter with Rust still owning
the plan. Neither parity with shipping Rust nor a memory saving is
established. Keep shipping Rust. Profile hook scans and repeated plan
projections once the missing owner interfaces can support a full run.

## Integrated results and handoff

[observed] All nine Rust paths match the pin's line counts and the six
test files match byte for byte in the linked tree. Of 17 assigned cases
including hourly tests, 14 invoked K directly. The three indirect paths
above have supplemental probes. These focused runs overlap with the
ordinary suite. Do not add the columns across runs.

| Cargo run | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Assigned cases plus three probes | 20 | 0 | 0 |
| Default library including three probes | 458 | 0 | 117 |
| 86 integration targets | 585 | 43 | 133 |
| Doctest | 1 | 0 | 0 |
| Routes dependent | 86 | 5 | 21 |
| Stock routes control | 86 | 5 | 21 |

[observed] All 43 failing integration names occur in the
[lead's stock transcript](../oracle/failures/stock-exact-static-web.txt).
That comparison covers names only. It cannot exclude additional changes
inside a failing test. There are byte budgets, digest and layout
differences, retired Contract syntax, hostless comparisons and missing
prerequisites. Browser runners cannot load playwright-core. The source
archive lacks Git metadata for tracked app enumeration. Both routes
runs fail at the same sites with identical first panic lines for two
missing-region checks, a split byte record, the keyboard seed and the
source-line allowance. [Evidence](evidence.json) links each failing
Cargo command to its transcript. No reference expectation was updated.

[inferred] Rung 3 requires complete execution over K and passing suites.
The plan and scope owners must supply generation-checked tables. Active
must supply writable slots and transitive reads. The expression and
address owners must supply alternatives, sink identities and attachment
inputs. [The handoff](NOTES.md) describes the current boundary. Recheck
those interfaces before replacing the adapter's orchestration.

[observed] The aggregate repository gate exceeded its 60-second budget.
The terminal reported the following.

```
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.07s.
```

The four commands run separately passed seven budget categories, 22 of
22 regression tests, issue format, and the LLP validator with 328
documents, 2,169 references, zero errors and zero unchecked references.
