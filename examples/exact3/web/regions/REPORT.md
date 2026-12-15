# Web regions handoff

**Keep shipping Rust.** The loader has a complete experimental K
implementation at rung 2. The other seven source rows still depend
on Rust. Neither the crate nor a dependent passed the integration
gate. The loader timing also regressed. The brief bars reviewers,
agents and remote commands. The Astra 6.3, Fable and Neon seats
remained open. There was no independent review.

| Highest rung | Paths | Rust lines | Evidence |
|---|---:|---:|---|
| 3 or higher | 0 | 0 | No integrated acceptance |
| 2 | 8 | 3,288 | Loader 126 lines, seven partial sources 3,162 lines |
| 1 | 3 | 440 | Continuation, scalar and shared document test inputs |
| 0 | 2 | 413 | Browser publication inputs reached the adapter, browser assertions unavailable |
| Total | 13 | 4,141 | Each assigned path occurs once across the coverage tables |

Line counts cover full source rows, including parts still owned by Rust.
The group contains 1,815 top-level K lines in twelve files. The [coverage
table](coverage.csv) specifies the portions tested.

## What passed

* On compiler 91ed8193 with the matching Lean checker and rustc 1.100.1
  at Exact3 fa6a2bcc, both release builds passed. Native reported 2,151
  approved sites and 1,004 residual runtime checks. The wasm32 artifact
  was 294,852 bytes. The nine vendored base files match snapshot 006.
  An early failure on base_scale10 during rollout cleared when the
  matching checker arrived. [The reduced case](BLOCKERS.md) is retained.
* All 713 tests passed on native O3, ASan/UBSan, Pilot and wasm32.
  No test exhausted fuel. All 39 deterministic faults were rejected.
  Seven separate K examples distinguish missing provider inputs.
* Rust generated 104 loader vectors and 565 private observations.
  All 565 matched through the adapter. The 25 active region library
  tests passed with one ignored. The ignored route loading publication
  also passed when invoked explicitly. An injected loader fault caused
  the unchanged Rust hook test to fail on its first marker. Restoring
  the K library restored the passing test.
* Five million generated comparisons covered template offsets, SRI,
  path overlap, ordered substitution and selection. [Two million more](paths.json)
  tested literal routes and captured parameters. The [focused adapter
  comparison](bypass.json) adds one million comparisons each for typed JSON rows,
  continuation declarations and full loader assembly. All ten million
  generated comparisons matched.
* The expanded probe matched ten stock observations, including a form
  publication and isolated cover decisions. It detected all 61 early
  returns before K calls. Of these, 53 changed output, five failed tests
  and three caused caught panics. The original broad probe missed 18
  calls. Both records are retained. The focused check is part of future
  full checks.
* The [loader mutation sample](oracle/mutation) rejected 33 of 36 faults
  with zero timeouts. All four unmodified copies passed. The script
  constants had no candidate operators. The command returned 1 for
  [three equivalent changes](mutation-survivors.tsv).
* The joined embed, chunks, sanitize, routing, pages and regions build
  at 513a16a27 passed native and wasm32 with 3,646 approvals and 1,735
  residual checks each. It exposed 66 region functions. Embed made
  189 smoke calls. This verifies linkage and the smoke path.
* The repository check hit its 60-second budget during reference
  validation. Its four components passed in separate invocations.
  All seven budget categories, 22 cap tests, issue formatting and
  2,089 references across 310 LLP documents passed.

## Integration results

The [update 4 run](integration-update4.json) and [update 5 run](evidence.json)
used separate scratch trees. The broad command failed. The focused
session and bypass checks ran separately on the same production K.

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-static-web | 1,043 | 43 | 250 |
| exact-web-routes-check | 86 | 5 | 21 |
| exact-session-web with original temporary directory | 6 | 74 | 1 |
| exact-session-web with shorter temporary directory | 7 | 73 | 1 |

The web library alone passed 455 tests with 117 ignored. The 43 web
failures match the update 4 names and occur in the sanitize group's
stock web log. They span byte limits, snapshots, browser dependencies
and publication assertions. The original session run failed 74 tests.
The stock session log includes all but the reader A7 relaunch test.

The short [session retry](session.json) eliminated the macOS socket
length failures and restored the reader A7 relaunch test. Many of
the remaining failures report a missing browser driver. The routes dependent also failed on the local stock
control with the same five names. They concern two awaited records,
the split byte delta, keyboard seed and tabs line limit. Matching test
names alone cannot establish that all causes match.

Both cold-entries tests and the explicitly invoked ignored typed
navigation test failed at browser launch. Bun could not find
node_modules/playwright-core from tools/browser/launch.mjs.
The brief prohibits installing it. The earlier [publication inventory](integration.json)
records 208 builds for 52 cold cases, 16 stock builds and 31 of 32
additional route fixtures accepted. The remaining fixture returned
a credential-field refusal. Browser results remain unverified.

## Missing providers

[BLOCKERS.md](BLOCKERS.md) gives affected line ranges, fractions and
a K example for every partial source.

* literal_regions.rs needs settled URL projections and reachable reads.
* region_cold.rs needs page activation, control and runtime output.
* region_drafts.rs needs a match against the compiled route table.
* regions.rs needs timer guard results with tracked reads.
* eligibility.rs needs transitive active operations for resource inputs.
* name_guards.rs needs view and root VM evaluation results.
* scalar_region.rs needs expression lowering with helpers and diagnostics.

The host also retains the plan cache, file publication, query rewrites,
parts of JSON emission, control and resource lookups and full JavaScript
closure analysis. [NOTES.md](NOTES.md) describes the interfaces requested
from the owning groups.

## Performance

In [eleven pairs](baseline.csv) of 10,000 calls, loader-five took
longer in K every time. The median paired K/Rust ratio was 1.676.
The second and tenth ordered ratios were 1.573 and 1.794. Machine
contention limits interpretation. The 293-byte result retained 377
bytes in K and 512 in Rust. Peak memory, integrated timings and
performance parity remain unresolved. See [research.md](research.md)
for the method, ownership limitations and proposed profiling work.
