# Session fixture study

## Clock

The reference runs the two bodies from tests/state.rs, preserving both the
overflow and the following zero step. The seeded extension adds finite,
nonfinite, tiny and negative inputs. Each success or refusal checks the
clock bits before and after. No host arithmetic predicts an answer. The
replay borrows a single word and the production clock function edits it.
The real stateful graph and publication still require the integration run.

The portable suite ran four traces and 51 calls, including seven refusals.
A fifth test rejects incorrect prior, result and final values.
Lean approved 65 of 67 sites. The benchmark extracts the exact advance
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
projection with the original assertions. The separate forged route test calls the
copied engine/core-route port. It compares full positional encodings before
checking router acceptance, duplicate identity, undeclared URL and unit.
The two existing dependency tests run with it. The 40 files in
vendor/engine/core-route match the provider at 31a620780c. The wire
encoder comes from the lead's copy. The refreshed provider includes
the location inputs, hooks, index and base text.

The route-font replay checks all four variants in the original test.
Rust supplies the linked parser's scalar and guarded declarations,
including named-font flags for individual alternatives. K compares
the guard mask, classifies the binding and its gap, and decides
whether a text style is named. The test also checks the missing-link
count and ensures that the Rust map contains no other key. This is
test coverage at the boundary of the published selectors. Rust still
parses expressions and provides the style alternatives.

## Selection boundaries

The stock observer binds and reuses the original Rust page and member
callback conditions. The mounted observer records the full K request.
Two dictionary answers now retain the question bit. Additional inputs
in edges.tsv exercise all four region results on 256 rows. Another
142 inputs cover ten mount selections, 32 preparations, eight effects,
16 render combinations, 72 samples and four parent spans. They use
the reference fixture generator from session and the original sampled
method. Malformed K parent calls have a separate ABI test. See
AUDIT-RESPONSE.md for the individual witnesses and mutation names.

## Limits and results

Each portable test ran through optimized and forced-check native code,
Pilot and a separate Wasm replay. Both verification and Wasm builds
reported the same Lean counts. The final column counts deliberate edits
to provider bodies for which a completed test run failed.

| Graph | Tests passed | Lean approved / total | Edits rejected |
|---|---:|---:|---:|
| Clock | 5 | 65 / 67 | 6 |
| Boot and action bounds | 1 | 150 / 150 | 9 |
| Store | 1 | 124 / 134 | 4 |
| Route-font variants | 4 | 52 / 56 | 4 |
| Forged router and two dependency tests | 3 | 4,241 / 5,033 | 2 |
| Session traces, boundary cases and controls | 93 | 993 / 1,233 | 23 |

The native primitive write library reported 99 of 165 sites. The
regions library reported 71 of 96. The timer, live and session owner
builds use --lean but print no site counts. The suite checks the
version 2 test report, complete entries and the count returned by Node.

The portable replay of the forward slot alias and allocation-free
due-item cases sees only the mount decision. The clock case also has
a separate bitwise replay. The primitive write observer samples event,
settings and trap cases to avoid allocating in measured turns. The
ordered trace comparison preserves multiplicity. Individual portable
rows have independent scratch state. The native overlay keeps the owners
alive and exercises the original assertions over the real graph, book
and allocator. Neither the Rust harness nor any provider earns a
production coverage row here.

## Refusal coverage

The 18 boot inputs cross signed zeros, subnormals, the last exact
clock, its successor and nonfinite values with and without the metric
column. A bad clock wins over a missing column. The replay checks each
error byte, exact capacity and one byte short. The empty K clock slice
wins over a nonfinite delta without changing the sentinel. Nine action
inputs cover unknown ids at the extent and u32 maximum, unknown ids
with wrong arity, too few, too many and the valid call. The store
fixture retains the wrong type, oversized list, no-op, refusal and
successful save. The graph and transaction tests keep their original
Rust panic assertions. This assignment has no production panic body.

The generated extension adds a boolean slot to the event contract.
It passes 1,000,000 reproducible values of depth up to six to Rust
check_value and to K using the same serialized input. Destinations
are number, bool and string. Values include option, list and record
mismatches, nonfinite inputs, signed zeros and multibyte strings. K
checks the candidate against the primitive type. Rust encodes the
input. This comparison covers writes and makes no general parser claim.
Three additional strings have 67,108,863, 67,108,864 and 67,108,865
bytes. K accepts the first two and returns the string limit error
for the third. The portable test replays the real length header and
write verdict. Across all 1,000,003 inputs Rust and K agreed on 126,382
accepted, 851,155 wrong type, 22,465 nonfinite and one over limit.

## Faults

The full driver requires native returns from 15 projected session
entries. It omits each entry in a separate test process and checks
that the affected case is missing those returns. Some default replies
still satisfy the Rust assertion, so the completed-call counts matter.
It also changes a returned decision after the native call in each of
the 15 entries, requiring a failing test or a different trace.
Three further adapter faults skip launch, settings save and image
reads. The original budget, store and guard-switch assertions detect
them. Bypassing the direct primitive write check also fails at the
oversized boundary. These 34 controls are independent of the 48
deliberate source edits above.

There are no local production K files. The three K helper templates
were swept with kmutate in copies of core-plan. Early survivors prompted
negative cases for clock state, mount and dispatch, tentative and final
time, individual router outcomes and oversized writes. The recorded
sweeps used a limit of 40 faults per file and two jobs. The fast
Wasm probe refused 68 of 89 changes. The remaining 21 also passed
the native and Pilot comparison. None timed out. A nonzero kmutate result
can include a compiler rejection. The separate deliberate edits count
only test failures. See mutation-manifest.json for pins, hashes and
commands, mutation-results.tsv for every outcome and
mutation-survivors.tsv for the reasoning about each equivalent outcome
on these fixed fixtures.

## Reproduction

The clean checks used git archive and compared SHA-256 lists of every
group file before and after execution. The replay also unsets RUST_TREE.
Both modes run with KPORT and LANE_ROOT unset after sourcing the tools.
The host here is macOS arm64. Linux x86-64 was unavailable. The driver
uses a fresh Cargo target for each overlay, optionally copying cached
debug artifacts on Darwin. A failed clone falls back to a fresh build.
An early shared-target trial reused stale artifacts. See BLOCKERS.md.

The optimized stateless clock baseline uses nine alternating pairs
of 700,000 calls. The median paired K/Rust time ratio was 1.164 and
both median peak resident sizes were 1,654,784 bytes. Each pair agreed
on its checksum. The large timing variation limits interpretation.
This measures the clock in isolation. The serial cost test separately
measures the first retained revision.

The initial Wasm router frame exceeded 65,536 bytes. The router now
uses 8,192 heap words. The refreshed provider has one new trailing
blank line diagnostic in vendor/location/input.lsrk at line 35.
The snapshot preserves the provider's exact bytes.

## Integration

The archive at 0e41744e03 contains the new invoke and numeric write
observers. The harness checks all eleven Rust files against the pin
after applying each overlay. The completed-call controls catch five
omissions for which the original tests pass, in candidate, effects,
prepare, render and spend. The trace comparison catches altered
results in effects, prepare and render even when the assertions pass.

All 458 exact-core-plan verdicts matched. Each Cargo run exited 101
with 457 passed and only app_and_declared_fixture_plans failing at
tests/census.rs line 344. The original diagnostic is
"census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger".
The candidate bytes match exactly across the two runs. The comparison
accepts this known failure only on equal results and equal bytes. It
records rung_3_passed as false. The only case without a K counterpart
is the private layout check on the host's MountedRegion and Prepared.

Both exact-core-cost packages passed 35 and ignored 17. Before the
regions adapter was included the one-row test failed at 155,024 bytes.
See heap-regression.json for the original diagnostic and repeated
measurements. Serial runs on the merged archive measured 149,552
bytes stock and 154,800 bytes mounted. At 10,000 rows the readings
were 81,677,636 and 81,682,884 bytes. Both reported 8,153 bytes per
additional row. The one-row margin is 200 bytes on this host.
