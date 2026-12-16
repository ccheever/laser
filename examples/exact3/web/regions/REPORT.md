# Web regions handoff

**Keep shipping Rust.** The [second audit](AUDIT-RESPONSE.md) confirms
web/src/regions/loader.rs complete at rung 2. Seven source files still
depend on Rust. The five replayed test files include two whose browsers
could not start. The lane prohibits additional agents, reviewers and
remote commands, so the Astra 6.3, Fable and Neon seats remained open.

| Highest rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 3 or 4 | 0 | 0 | No integrated acceptance |
| 2 | 8 | 3,288 | One complete loader of 126 lines and seven partial rows of 3,162 lines |
| 1 | 3 | 440 | Unchanged continuation, scalar and shared-document tests |
| 0 | 2 | 413 | Published typed and cold inputs, browser comparisons blocked |
| Total | 13 | 4,141 | Each assigned path occurs once across the coverage tables |

[Coverage](coverage.csv) names the exact remaining Rust work. The group
has 2,566 lines in fifteen implementation files. The [scaffolding
counts](README.md) exclude generated bindings, vendored code and vectors.

## Second audit checks

[Loader paging](stream.lsrk) keeps offsets wide, carries sanitizer state,
handles all five functions and sends bounded pieces to the host.
The early adapter probe matched 216 results. An adapter calling both
loader K functions and then returning Rust's answer failed the behavior
check even though its binding inventory passed. The new invalid-tag test
rejected N10.

With the TypeScript tool directory absent, the [control](tool-gap.json)
reproduced the reviewer's exact shop failure count on both builds and
detected all 79 binding skips. Missing bin/esbuild explains the local
failure. The Linux panic message was unavailable. Baseline comparison
requires matching live names and counts. A shared failure cannot kill a
seed or earn rung 3. All seven comparison-gate tests passed.

The partial scalar adapter now uses the active K decoder for three walks
and five slot queries. The [combined build](combined.json) on compiler
3214567e exposed all 85 region functions and recorded 12,775 approved and
5,563 residual sites per target. All 189 embed calls passed on the
1,303,261-byte Wasm module. The lead reports the ten earlier conflicts
resolved. The seven boundary examples and 889 Rust-free replay cases
passed on optimized native, ASan/UBSan and Pilot.

The loader_values and stream sweeps tried twelve faults each. Focused
Wasm replay rejected 23, with no timeouts. The survivor returned early
on an empty intermediate template. The remaining passes always emit
zero for that input. See [the ledger](mutation-survivors.tsv) and the
[hashes](oracle/mutation-inputs.json). All 103 deterministic placements
produced [runtime failures](oracle/seeded.json) on Wasm.

The repository check timed out at its 60-second limit. All four
components passed separately. The logs show seven budgets, 22 caps
tests, issue format and 2,475 references in 337 LLPs with zero errors
and zero unchecked references.

### Full comparison

The [full comparison](evidence.json) returned 0 with no regressions
and `rung3_passed=false`. The current `./check.sh` used a new private
workspace with offline, locked Cargo. The isolated production build
recorded 4,640 approved and 1,818 residual sites with a 493,221-byte
Wasm module. The driver re-created 108 vectors and 565 observations.
The adapter comparison also checked the 565 observations through the
installed bodies. All 889 tests passed on Wasm. Five loader and string
entries and three route entries each matched a million generated cases.
Four typed operations each matched another million generated cases.
The [independent verify invocation](verify.json) also exited 0.
The full run validated the 103 previously measured fault witnesses
against the current compiler, scripts, K dependencies and test hashes.

| Suite | Passed on each | Failed on each | Ignored on each |
|---|---:|---:|---:|
| Scoped region library | 25 | 0 | 1 |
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
the result of skipping each binding. The unmodified scope passed
all 25 active tests on both sides. All 21 extra cases matched, and the
79 skips produced 64 changes, 11 failed tests and four panics. A runtime
fault in the K hook failed the unchanged continuation test. Restoring
the original K made it pass.

## Previous shared-interface check

That revision changed access.lsrk and manifest.lsrk.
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
* Scalar scripts still need snapshot iteration, set unions, URL facts, expression lowering and helper code.

[Lead requests](NOTES.md) and [reproductions](BLOCKERS.md) identify
the owning services. Browser launches need playwright-core, which the
checkout lacks and the lane cannot install. No multi-GiB allocation was
attempted. Growth and saturation were tested arithmetically.

## Timing and adoption

[Eleven paired samples](baseline.csv) on the direct five-slot ABI
gave a median paired K/Rust ratio of 1.659. Median batches took 11.365 ms
for Rust, 23.728 ms for K and 10.279 ms for the Rust control. The second
and tenth ordered ratios were 0.672 and 4.935. For 293 output bytes the
caller retained 377 bytes for K and 512 for Rust.

The [actual adapter](paged-baseline.csv) had median paired ratios of
2.057 for five slots, 0.813 for a large field and 15.971 for a long
source split inside a marker. [Research](research.md) records the
workloads, memory costs, uncertainty and the proposed single-pass
profiling experiment. Neither integrated cost nor parity is established.
