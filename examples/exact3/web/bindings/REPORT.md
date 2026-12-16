# Static web bindings · Update 6

The [audit findings](AUDIT-RESPONSE.md) have regression coverage.
K now owns the version input set. This is an experimental port.
**Keep shipping Rust.** The full [check](evidence.json) exited 1 and
the benchmarks do not establish parity. The integration snapshot was
b6a8643bd, the compiler 335a4d45, Exact3 fa6a2bcc and rustc 1.100.1.

| Highest rung | Files | Rust lines | State |
|---|---:|---:|---|
| 0 | 1 | 289 | Historical publication hashes missing |
| 1 | 0 | 0 | |
| 2 | 9 | 3,344 | One complete source, five partial sources, three replayed test files |
| 3 | 0 | 0 | Web and dependent tests failed |

## Audit and correctness

* Both native64 and wasm32 passed Lean verification with 3,602 sites
  approved and 2,059 runtime checks per target. The [vendor manifest](oracle/vendor.json)
  includes the seven updated engine files. All base copies match snapshot 006.
* The full comparison passed 16 million generated native inputs. The
  committed fixtures include 244 byte results and 3,251 query rows.
  All 984 tests passed on native O3, ASan/UBSan and Pilot. Production
  Wasm passed 5,048 calls. [The last replay](replay.json) ran with
  both tree variables unset. [Private tests](limits.json) passed
  16 cases on three arms and 5,062 overlapping Wasm calls.
* The check refused all 14 independent faults, 46 other mutations and
  29 export bypasses. The 560 seeded edits across 14 files include
  retained sweeps for three unchanged files. The current [recheck](oracle/recheck.json)
  refused 24 of 36 distinct candidate edits. All 12 accepted edits
  have [equivalence explanations](mutation-survivors.tsv).
* [Frame resolution](frames.json) passed 296 pairs. The [seven-group
  join](combined.json) passed four runtime, 22 invocation, 68 window
  and nine key checks. The 42-group join reported 34 conflicting
  declarations between sibling groups. The focused join with
  expressions failed Lean cutpoints in web_expressions_copy and callers.

## Linked tests

| Unmodified suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| [exact-static-web](oracle/exact-static-web.txt) | 1,038 | 46 | 250 |
| [exact-web-routes-check](oracle/exact-web-routes-check.txt) | 85 | 6 | 21 |

The web total includes 455 library passes and 117 ignored. The
[controls](stock.json) reran just the failures against restored Rust.
The [web](oracle/stock-exact-static-web.txt) and
[routes](oracle/stock-exact-web-routes-check.txt) controls reproduced
all 52 at the same panic locations. All 11 web cases that printed
assertion values matched. These failures still prevent promotion.

The full mechanism matrix passed 10/10. The [isolated publication
pair](matrix-repeats.json) passed 100/100 linked and 99/100 on stock
Rust. Stock reported BadColor on TextColor once. The previous linked
run had also seen this intermittent diagnostic. Its cause is unresolved.

## Remaining work

The [coverage table](coverage.csv) and [provider requests](BLOCKERS.md)
identify the boundaries. Rust still discovers version dependencies and
publishes first-use derives and retained rows. Membership needs lexical
frames and the lazy-window mapping. Stops need the overlaid source
parser, symbol resolution, serde and captured mapping. Styles need
finite-value lowering, census effects and Parts. Row elision needs
ordered scope spans, shape inputs and cross-call row storage. The four
active root-height tests passed. The ignored comparison requires
EXACT_ROOT_HEIGHT_MAIN and keeps the file at rung 0.

The [paired measurements](research.md) include raw samples, uncertainty,
capacities and peak RSS. Median K/Rust time ratios were 0.87 for
rollback, 2.31 for DOM, 1.40 for the version set and 3.20 for constants.
The constant comparison favored Rust across the central range. The
other comparisons remain unresolved. Integrated publication
performance is unmeasured. No panel convened under the lane's reviewer
restriction.

## Repository checks

The repository gate timed out twice. The last run reported
`LLP references and metadata: spawnSync python3 ETIMEDOUT` after its
60-second budget. The individual commands passed seven budget categories,
22 caps tests, the issue format check and 2,169 references in 328 LLP
documents, with zero errors and zero unchecked references.
