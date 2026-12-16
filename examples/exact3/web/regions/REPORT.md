# Web regions handoff

**Keep shipping Rust.** The independent audit refuted the loader's
overlapping-slot behavior. [The response](AUDIT-RESPONSE.md) records the
three original failures, the repair, guard tests and exit-status fixes.
The loader now has a complete experimental implementation within its
u32 slice ABI. Seven source rows still need Rust services and neither
the crate nor either dependent passed in full. The coordinator has yet
to re-audit these changes. The lane permits no additional reviewers,
agents or remote commands, so the Astra 6.3, Fable and Neon seats stayed
open.

| Highest rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 3 or 4 | 0 | 0 | No integrated acceptance |
| 2 | 8 | 3,288 | One complete loader of 126 lines and seven partial rows of 3,162 lines |
| 1 | 3 | 440 | Unchanged continuation, scalar and shared-document tests |
| 0 | 2 | 413 | Published typed and cold inputs, browser comparisons blocked |
| Total | 13 | 4,141 | Each assigned path occurs once across the coverage tables |

[Coverage](coverage.csv) names the exact remaining Rust work. The group
has 1,866 lines in twelve implementation files. The [scaffolding
counts](README.md) exclude generated bindings, vendored code and vectors.

## Audit checks

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 ran on macOS arm64
with rustc 1.100.1 and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
All nine base files match snapshot 007. The [combined build](combined.json)
at e8e8008207 exposed 68 region functions. Native64 and wasm32 each
recorded 4,021 approved and 1,852 residual checks. All 189 calls passed
on the 490,787-byte module. Seven [boundary examples](BLOCKERS.md)
passed optimized native, ASan/UBSan and Pilot.

The second run used a fresh Rust workspace. The compiler changed during
the stock Rust phase. Before the first K build the harness read the actual
revision from `laser --version`. The launch environment had named
335a4d45. The isolated release build on 3214567e recorded 2,239 approved
and 1,052 residual checks with a 303,087-byte Wasm module.

All 747 K cases passed optimized native, ASan/UBSan, Pilot and wasm32.
The Rust oracle regenerated 108 loader vectors and 565 observations.
All 565 matched through the adapter. The 25 active unchanged region
tests passed with one ignored. The substitution stream included 200,000
cases with a shared slash among a million inputs. Ordered alternatives,
template offsets, path overlap and integrity each had another million.
[Route probes](paths.json) compared three further entries with Rust,
including duplicate names and missing keys in the draft index.

The deterministic check rejected 97 seeded changes including all twelve
from the audit. The [original mutation sample](oracle/mutation) on
335a4d45 returned 1 with 92 refusals and 40 survivors across 132 changes.
Five changes were equivalent. The other 35 now have failing witnesses,
including each possible column of repeated operators. No timeouts counted
as detections.

The first full command returned 1 because it counted nested browser
server reports as extra Cargo targets. Commit 7bf9b0e5ab preserves the
result. All six regression-gate tests passed after the correction.

The repository command `npm run check` exceeded its 60-second limit.
The four components passed separately on the merged tree. Budget checks
covered seven categories, all 22 caps tests passed, issue format passed
and ref-check reported 337 LLPs, 2,288 references and no errors or
unchecked references.

## Remaining providers

* Literal regions need settled route arms, the active access stream,
  rendered markup and snapshot facts.
* Cold entries need projected controls and activation, stack values,
  prelude and resource lookup.
* Drafts now build a K name index. The host still matches compiled URL
  patterns and owns hint values, rewrites, templates and publication.
* The main splitter needs timer reads, plan traversal, VM evaluation,
  local delivery, scope checks and publication.
* Eligibility needs transitive operations and URL, stack and control facts.
* Name guards need decoded bytecode, active walks, plan cache and VM
  completions.
* Scalar scripts need access sets, expression lowering and helper code.

[Lead requests](NOTES.md) and [reproductions](BLOCKERS.md) identify
the owning services. Browser launches need playwright-core, which the
checkout lacks and the lane cannot install. No multi-GiB allocation was
attempted. Growth and saturation were tested arithmetically.

## Timing and adoption

[Eleven paired samples](baseline.csv) each used 10,000 calls to the
five-slot loader. Median batches took 10.163 ms for optimized shipping
Rust, 17.900 ms for K and 10.175 ms for the Rust control. Median paired
K/Rust was 1.877. The second and tenth ordered ratios were 1.729 and
2.202. Rust won every pair. For 293 output bytes, retained capacity was
377 bytes in K and 512 in Rust. These are buffer capacities, excluding
peak and integrated memory. [Research](research.md) records variability,
comparison limits and profiling work. No adoption or parity claim follows.
