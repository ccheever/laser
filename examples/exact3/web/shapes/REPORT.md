# Web shapes lane report

Both shapes.rs and markup-row.rs now use the shared K readers.
Both remain partial at rung 2. Keep shipping Rust. The assigned eight rows
cover 3,160 Rust lines.

| Highest rung | Status | Files | Rust lines |
|---|---|---:|---:|
| 0–1 | None | 0 | 0 |
| 2 | Complete source | 2 | 949 |
| 2 | Partial source | 3 | 1,520 |
| 2 | Replayed Rust tests | 3 | 691 |
| 3–4 | None | 0 | 0 |

## Shared plan and JSON on 3214567e

The reference is Exact3 fa6a2bcc with Rust 1.100.1. The capture
observed 23,655 calls and 3,552 distinct rows before edge fixtures.
Each of 18 input families ran one million comparisons, including
743,092 invalid UTF-8 slices in the encoding check.

The five new operations read candidate chains, parse expression literals
and write records, nested groups and property signatures in K.
The Rust capture passed 22 library cases and eight markup cases.
K replay passed 4,583 tests on each of native O3, ASan/UBSan and
Pilot, plus 4,426 vectors on Wasm. Both targets have
1,779 of 2,676 Lean approvals. The check caught the empty adapter and
the early return for each of 56 operations. The mutation audit covered
710 edits with 670 direct refusals, 19 supplemental refusals and 21
documented equivalences. All 17 assigned cases passed the focused
linked check. These include 543 returns from the five new operations.

## Baked row projection on 3214567e

The row uses the plan crate's published Value reader, independently of
the JSON literal reader. One million comparisons against Rust passed,
including non-finite numbers, signed zero, escaped keys, options and
failed field lookups. The projection passed 194 tests on three K engines
and 192 vectors on Wasm. Both targets have 526 approvals and 218 residuals.
The bypass and wrong-result controls failed as expected. The 40 sampled
edits split into 32 direct and eight supplemental refusals.
See row/evidence.json and row/project.lsrk.tsv. All four assigned row
cases stop at admission. The extra post-specialization plan test in
row/linked.json called the K projection once and checked two keys and
a repeated Markdown source.

## Integration and controls

| Suite | Passed | Failed | Ignored | Reproduced on stock |
|---|---:|---:|---:|---:|
| exact-static-web | 1,041 | 43 | 250 | 43 |
| exact-web-routes-check | 86 | 5 | 21 | 5 |

All 17 assigned tests passed in the unfiltered web suite. Its library
target passed 455 with 117 ignored. The full web run observed 13,733
completed calls to the five new operations. Neither unfiltered suite
called the baked projection. Only the additional linked probe exercised
it in a built application. Restoring the two complete Rust bodies
passed all 17 cases and correctly failed the K trace check.

Every failing case matched stock by name, panic location and first
diagnostic line. The failures include missing playwright-core, publication
bytes, script budgets, style syntax and route fixtures. The full check
and oracle/gates.py exit 1 on integration. Rung 3 remains open. See
evidence.json, dependencies.json, focused.json and oracle/failures.

The mutation sweep refreshed candidates.lsrk, literal_data.lsrk,
writer.lsrk and row/project.lsrk. The other samples retain their pins.
Across 750 edits, 702 failed directly and 27 failed supplemental checks.
The other 21 have documented equivalences. Three ownership probes and
the IPv6 resolution control also passed.

The final npm run check passed in 42.17 seconds. It verified seven
budget categories, 22 cap tests, issue formatting and 2,305 references
in 337 LLP documents. The first run timed out at 60 seconds during LLP
validation. All four components also passed separately. See
oracle/failures/{npm-check,individual}-3214567e.txt for the first run.

## Remaining ownership

K now drives the callback order, guarded expressions, slot and style
decisions and output of component_factories.rs and view-arms.rs.
External scopes and callbacks are forwarded by the host, which applies
the requested census changes. The Rust tests embedded in the factories
file stay Rust.

* shapes.rs still needs expression evaluation, runtime binding IDs,
  slot selection, list ancestry, owner and update projections. K handles
  children, Press arity, literal JSON, grouping and site order.
* markup-row.rs needs the source-mapped authored reader. Mixed ranges
  still need the original source identities. Rust retrieves the derive
  answer and retains syntax and parsed documents. K validates the list,
  finds the source, writes the key and controls cache insertion. The
  shared cache reader has a depth limit of 64. A duplicate PlanBytes
  declaration in bindings requires a separate K module for the reader.
* markup.rs needs URL resolution at lines 232–233. Including binding
  and lowering requests, 57/297 lines are affected. K owns scheme
  admission and unambiguous relative links. Rust resolves other URLs.

See BLOCKERS.md for line ranges and runnable probes, README.md for the
ABI and scaffolding, NOTES.md for lead requests and coverage.csv for
individual statuses.

## Current performance on 3214567e

On 400 baked rows K took 6.052 times the typed Rust time at the
median of nine pairs, with 3,424,256 versus 2,998,272 bytes of median
peak RSS. The ratio against Rust doing the same encoding round trip
was 1.225, with a broad second-to-eighth range of 0.562–6.993.
Declaration, view arm and factory ratios were 0.521, 1.111 and 2.953.
The integrated nine-case comparison had a median K/Rust ratio of
1.018 across nine pairs. The second and eighth ratios were 0.897 and
1.179. Median peak RSS was 111,050,752 bytes for K and 110,149,632
for Rust. The spread leaves parity unresolved. See pages.json for
the pairs and research.md for the scope and memory costs.

## Next work

Connect the plan and source-map owners requested in NOTES.md. Resolve
remaining URLs in K against the pinned Rust behavior. The web lead needs
a passing stock fixture environment before a new integration decision.
Keep Rust in production until the integrated comparison is resolved.
