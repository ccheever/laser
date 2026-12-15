# Route owner experiments

## Where the observations come from

The selector harness compiles the original private covered function
against an Entry fixture with the five fields it reads. Its 96 examples
include empty, sorted, shuffled and tied input, selected ranges, unmounted
visits, split columns and modal groups. The separate engine harvest runs
the original tests. Observers inserted in three scratch production files
record inputs and answers without changing the test files. The portable
configuration contributed 47,001 observations and the native configuration
44,642. Each capture was reproduced from the pinned Rust source.

The replay uses 550 distinct input and result pairs. They include 416
coverage selections, 118 projected entries, eight link admissions, three
navigation predicates, two spelling decisions, two resolved batches
and one projection with no route. The capture preserves multiplicity by
case. It loses order between observations. Order within each batch and
array is retained. The integrated reruns check the original turn order,
assertions, refusal text and panic expectations.

Of 34 assigned tests, 32 reach observations directly. Two test product
links before a session exists. Supplemental Rust probes compile the
same authored fixtures and call the test's product helper. They record
the property mask, admission flags and outcomes, checking the precise
refusal and panic messages. The K replay runs the engine group's tab
predicate and a test-only model of the debug bar assertion on those
inputs. The product constructor and that assertion belong to other
groups. These two observations give no evidence of route execution
inside a failed constructor.

## Checks and missed cases

The 104 K tests include grouped vectors and focused tests of capacities,
identities, release, cancellation, stale acknowledgements and retries.
The three Laser arms and the wasm32 suite passed. Lean approved 216
sites and retained 136 checks on each target in the routes graph.
The two provider programs have separate builds. The wasm run exercises
the group suite, not a complete wasm engine.

Eight targeted defects failed the suite. The separate kmutate sweeps
rejected 311 of 313 changes. Two cache mutations preserve a value at
equality, as detailed in mutation-survivors.tsv. Earlier runs exposed
missing exact-size cache and full string-table cases. A lookup of the
last name when both buffers are full now distinguishes end equal to
capacity from end past capacity. The cache cases pin a two-word interval
and the three-word empty set. All sweep files were generated under
335a4d4504. The four integrated negative controls return early from
entry projection, scroll judgment, dialog resolution or guard lookup
in scratch bindings. Each must break one named Rust test.

The additional optimized native comparisons use seed 1209. Of one
million string and outlet pairs, 359,038 had a usable navigation key.
One million further cases exercise command recognition, repeated names,
refusal rendering and dialog filtering. The retained order of 6,563,857
commands matched the original Rust BTreeSet and retain block. These
checks supplement the three-arm vectors. They exercise typed UTF-8
inputs after conversion. They do not test raw URL decoding independently
of the core-route provider.

Another million seeded deltas vary created, updated and removed slots,
generation, parent changes, duplicate keys and back controls. A typed
fixture supplies the scene properties to the original Rust movement
block, including the published key map. The ordered K changes matched
Rust on every case. There were 234,217 epoch-only results. The same
run checks the sorted slot cache at exact capacity, then changes one
word of each nonempty delta and requires a miss.

## Ownership and costs

The route provider owns navigation transitions, identity changes,
modal dismissal and split layout. Core-route in K supplies canonical URL
spelling. Both are byte copies compiled as separate prefixed archives.
The group uses base 007 for the unsigned integer reader and route text
support. The two base files match 006 byte for byte. The shared graph
provides state geometry and window attachment policy. Standalone
checks use the same functions from unchanged local copies. There is no
private fork of a dependency. The name pool, cache ordering and guard
traversal are local algorithms replacing Rust containers and iterators.

A group check lends typed session, projection and publication data to K.
Rust retains the shared containers, session orchestration, allocation
and transport listed in README.md. For example, serde_json carries
the typed router across the provider boundary. Keeping a projection
index avoids rearranging borrowed entries. Stable insertion and repeated
outlet scans can take quadratic time. The name pool does a linear scan
and the guard adapter materializes reader rows. A host should measure
those costs before adopting this representation.

The first grouped edit signature left two destinations read-only.
Explicit edit declarations fixed LSR1003. Generated calls with adjacent
boolean inputs needed their argument labels for LSR0108. The more
substantial cost was arranging the stock Rust loans and build variants
so the same cases exercised the portable, native and development paths.
See BLOCKERS.md for the integration failure.

## Paired timing and allocation baseline

The live selector runs six alternating pairs of 5,000 optimized calls
per order on the same 32 entries with a selected interval of 1..27.
Both implementations returned 110,000 nodes per sample. The harness
checks exact output before timing. The Rust counting allocator sums
requested bytes, including all argument flattening, scratch and output
buffers on the K path. The selector uses no additional K heap.

| Input | Rust median ms | K median ms | Rust requested bytes | K requested bytes |
|---|---:|---:|---:|---:|
| Shuffled | 3.474 | 3.737 | 3,200,000 | 5,120,000 |
| Sorted | 2.611 | 2.206 | 3,200,000 | 5,120,000 |

The K bridge requested 60% more memory on both inputs. The shuffled
median regressed by about 8%. The ordered median improved by about 16%.
The short runs use reduced records on a shared machine. They give no
whole-engine or peak memory estimate. Raw samples are in oracle/bench.txt.
