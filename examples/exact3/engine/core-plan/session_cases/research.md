# Session fixture study

## Clock

The reference runs the two bodies from tests/state.rs, preserving both the
overflow and the following zero step. The seeded extension adds finite,
nonfinite, tiny and negative inputs. Each success or refusal checks the
clock bits before and after. No host arithmetic predicts an answer. The
replay borrows a single word and the production clock function edits it.
The real stateful graph and publication still require the integration run.

The portable suite ran three traces, 46 calls, with four refused edits.
Lean approved 53 of 55 sites. The benchmark extracts the exact advance
method, with state absent, and links the release K scalar ABI. Nine paired
runs agree on the status and time checksum. Peak process memory includes
the driver and shared libraries. Large scheduling variation precludes a
performance conclusion. See baseline.json. No local dependency replacement.

## Ordered session replay

The reference and session overlay each ran the 86 original tests by exact
name. Their observed calls matched in order and value across 83 cases.
A 96-row dictionary compresses 5,011 operations. It retains repetition
and case boundaries. The projections include mount, action arity, selected
primitive writes, sample acceptance, region work, render selection,
preparation, effects, ticket disposition and the direct window parent
query. A new scratch owner receives each captured sample and both original
dispatch arms. Rust owns the graph, fixture counters, subscriptions, book
and transactional context. The tests retain their end-to-end assertions.
A matching projected trace alone cannot prove those other operations.

The settings fixture also drives eleven messages from the lead's store
projection with the original assertions. The separate route test calls the
copied engine/core-route port. It compares full positional encodings before
checking router acceptance, duplicate identity, undeclared URL and unit.
The two existing dependency tests run with it. vendor/engine/core-route
is an unchanged snapshot of the files selected by its order, with the
packing and comparison routines from its oracle. Source assembly follows
its check, including the three loop guards. The plan wire encoder comes
from the lead's copy. No production implementation or local stand-in.

## Limits and results

The portable graph results below count the full optimized, forced-check
and Pilot comparison once per test. The Wasm node runner repeats each.
Both verification and Wasm builds gave the same Lean counts.

| Graph | Tests passed | Lean approved / total | Seeded edits refused |
|---|---:|---:|---:|
| Clock | 3 | 53 / 55 | 4 |
| Store | 1 | 124 / 134 | 3 |
| Forged router and two dependency tests | 3 | 3849 / 4514 | 2 |
| Session traces | 83 | 441 / 637 | 10 |

Portable projections have uneven depth. The forward slot alias and
allocation-free due-item fixtures emit only mount decisions. They run
through the native session adapter with their original assertions. The
book, graph aliasing and Rust allocator still determine their outcomes.
The clock limit also emits only mounts in that projection and has a
separate bitwise replay. The primitive write observer covers only the
event, settings and trap cases to avoid allocating in measured turns.
Signal equality checks actual order. Isolating each row during portable
replay does not demonstrate cross-turn persistence. The native run keeps
the real owners alive.

No group-local production file exists for a kmutate sweep. The seeds edit
the actual provider bodies in scratch. Each mutated test entry must run
to completion and fail a test. No compiler failure counts as a kill.
Native owner builds with --lean give no per-owner site counts.

Two cases remain Rust-only. See NOTES.md for the missing style providers
and host layout assertion. The observed and mounted runs use temporary
probes in the program under test. The package control uses the unmodified
crate and the integration run removes all probes before applying only
the published adapter. All eleven test paths are byte-checked in each
copy. The pinned census fails at line 1 in both package runs with equal
output bytes. No ledger was regenerated.

The nine measured pairs have median K/Rust time ratio 1.962 and both
median peak resident sizes are 1,654,784 bytes. This is a stateless clock
microbenchmark. The cost of the retained session graph is unmeasured.
One earlier prototype used a shared Cargo target for two work trees.
The resulting stale artifacts and missing test binaries invalidated it.
Each overlay now has its own target. The first Wasm router frame was
82,496 bytes. Reducing its temporary heap to 8,192 words kept the same
coverage inside the default frame limit.

## Reproduction notes

The initial run collected the Rust projections, portable suites, stock
packages and owner overlay in separate scratch directories with matching
pins. The result compiler checked the exact test names, committed inputs,
observed calls and both census files. The default driver does these steps
in sequence in one scratch directory. The standalone replay was rerun
without RUST_TREE. Code and line counts exclude compiler output.

Two copied location sources end in an empty line. The full Git whitespace
check reports codec.lsrk line 227 and model.lsrk line 325. All 36 selected
files compare byte-for-byte with engine/core-route. Preserve the snapshot.

## Integration

All 86 assigned Rust tests passed in the original and adapted package
runs. The full exact-core-plan results matched test for test, with 457
passing and app_and_declared_fixture_plans failing at tests/census.rs
line 344. Both copies wrote identical census bytes. The failure says
"census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before
updating the ledger". Each exact-core-cost run passed 35 with 17 ignored.
The adapter seeds for launch, settings save and skipped image reads failed
the expected budget, store and guard-switch assertions with "skipped
launch", "left: []" and "left: [0]" respectively. The integration check
returns 1 because of the package failure. No file attains rung 3.
