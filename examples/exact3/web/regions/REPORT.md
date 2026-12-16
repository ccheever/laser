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
has 2,407 lines in fourteen implementation files. The [scaffolding
counts](README.md) exclude generated bindings, vendored code and vectors.

## Shared interface checks

None of the six requested rows reached complete. The [lead requests](NOTES.md)
name the missing facts for each source. The implementation now uses the
shared plan view and publication map, the active group's instruction
walk, base JSON and the route owner's compiled pattern table. It also
writes positional stack data and the publication report in K.

On 3214567e the [combined build](combined.json) exposed all 81 region
functions with 12,657 approved and 5,509 residual sites on each target.
All 189 embed calls passed on the 1,291,097-byte Wasm module. The build
needed controls, hooks and events with active, plus an explicit join of
base JSON to avoid a collision with Markdown JSON. The wider build at
aa4e82d684 reported 10 conflicting declarations in other groups. The
same 10 remained without regions. [Details for the lead](NOTES.md)
identify the nine route names and one split-stack name.

The isolated build had 4,589 approved and 1,779 residual sites and a 487,511-byte module.
All seven boundary examples passed after moving two writes ahead of a
slice loan in the eligibility example.

The scoped check passed all 25 active unchanged tests with one ignored.
The adapter matched the 565 private observations and 20 extra cases.
The first form comparison caught three duplicate index construction
visits. The plan records its first index build once. The test adapter
reports the work of converting a warm plan into a private route image
separately. See [the study](research.md) for costs and limitations.

The isolated bypass probe detected all 75 skipped bindings. It changed
61 answers, failed ten tests and caused four panics. Four typed entries
including the new settled value writer each matched a million generated
Rust inputs. All 761 replay cases passed on optimized native, ASan/UBSan
and Pilot, then on wasm32. All 102 seeded fault placements failed
as required. A faulty loader also failed the seeded unchanged continuation
test, and the control passed. The generated comparisons covered five
loader and string operations, three route predicates or lookups and
four typed entries, with one million cases per entry.

### Full comparison

The [full comparison](evidence.json) returned 0 with no regressions
and `rung3_passed=false`. The first launch was interrupted during
the stock build to include the final census writer. The second ran
`python3 -B oracle/check.py check` in the same private workspace with
the check.sh environment. It reused Cargo artifacts and repeated
harvest, stock, builds, replay, mutation, integration and bypass checks.

| Suite | Passed on each | Failed on each | Ignored on each |
|---|---:|---:|---:|
| exact-static-web | 1,041 | 43 | 250 |
| exact-web-routes-check | 86 | 5 | 21 |
| exact-session-web | 7 | 73 | 1 |
| Explicit typed navigation | 0 | 1 | 0 |
| Explicit loading publication | 1 | 0 | 0 |
| Cold entries | 0 | 2 | 1 |

Failure names and counts agreed. Equal names alone cannot show whether
the underlying causes agreed. The explicit browser cases failed at
launch because the pinned checkout lacks playwright-core. Other failed
tests include byte budgets and publication assertions. The matrix test
from the previous audit passed in both builds this time. The earlier
failure remains unexplained. [The bypass record](bypass.json) gives
the result of skipping each binding.

Only access.lsrk and manifest.lsrk changed in the implementation.
Their [two samples](oracle/mutation) refused 19 of 24 mutations on
the first pass, with zero timeouts. One survivor was equivalent because
the final status boundary overwrites intermediate ends. Four new cases
refused the other four, including both occurrences of the mutated text
on the fallback line. The [equivalence record](mutation-survivors.tsv)
and [runtime witnesses](oracle/refusals.tsv) retain these results.

The repository command timed out at 60 seconds. Its components passed
separately with seven budgets, 22 caps tests, issue format and 2,371
references across 337 LLPs with zero errors or unchecked references.

## Earlier audit checks

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2 ran on macOS arm64
with rustc 1.100.1 and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
All nine base files match snapshot 007. The earlier combined build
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

* Literal regions need settled route arms, constant expressions, rendered
  markup and snapshot facts.
* Cold entries need projected controls and activation, settled stack and
  top values, route prelude and resource lookup. K encodes those values.
* Drafts need page projection, template closure, scalar lowering, census
  storage and original parse diagnostics. The host converts the route
  image again when another caller already has an index.
* The main splitter needs timer traces, component uses, VM evaluation,
  local delivery and the enclosing publication transaction.
* Eligibility needs field and type metadata, validation candidates, URL,
  stack and control facts.
* Name guards need the plan cache lifetime and VM completions.
* Scalar scripts still need access sets, expression lowering and helper code.

[Lead requests](NOTES.md) and [reproductions](BLOCKERS.md) identify
the owning services. Browser launches need playwright-core, which the
checkout lacks and the lane cannot install. No multi-GiB allocation was
attempted. Growth and saturation were tested arithmetically.

## Timing and adoption

[Eleven paired samples](baseline.csv) each used 10,000 calls to the
five-slot loader. Median batches took 10.168 ms for optimized shipping
Rust, 40.919 ms for K and 10.185 ms for the Rust control. Median paired
K/Rust was 1.727. The second and tenth ordered ratios were 1.445 and
5.410. Rust won ten of eleven pairs. For 293 output bytes, retained capacity was
377 bytes in K and 512 in Rust. These are buffer capacities, excluding
peak and integrated memory. [Research](research.md) records variability,
comparison limits and profiling work. No adoption or parity claim follows.
