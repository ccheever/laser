# Contract CLI graph handoff

The port is partial. Keep shipping Rust. All five source files have
a K implementation of part of their behavior, and all seven files
have an open provider or integration dependency.

| Highest rung | Files | Assigned lines | Physical lines |
|---|---:|---:|---:|
| 0, partial test capture | 2 | 669 | 667 |
| 1 only | 0 | 0 | 0 |
| 2, partial source | 5 | 2964 | 2959 |
| 3 or 4 | 0 | 0 | 0 |
| Total | 7 | 3633 | 3626 |

[Coverage](coverage.csv) uses the lead inventory, which includes one
final empty segment per file. No whole file is complete or replayed.
See [interfaces](README.md), [join instructions](NOTES.md),
[commands and counts](evidence.json) and [measurements](research.md).

## Checks

* Six modules verified and built against base 007. Their individual
  Lean checks approved 129 of 194 sites and retained 65 runtime checks.
* 119 tests passed on optimized native, sanitizer and Pilot arms.
  All 119 passed on Wasm. The oracle checked 54 code and design
  decisions, 27 static cases, 160 TypeScript searches, 50 revision
  hashes and 14 source graphs. The generated spec comparison matched
  one million seeded valid UTF-8 inputs.
* The final mutation sample refused 236 of 240 changes with no timeouts.
  The [ledger](mutation-survivors.tsv) explains four equivalent changes
  at three locations. Two earlier false successes on arena exhaustion
  now fail the tests.
* All 16 assigned Rust tests ran during capture and passed. Ten are
  from dataset and six from locals. They do not yet exercise an
  end-to-end K driver. The independent binding probes caught nine
  skipped calls. These probes alone cannot detect a caller that
  discards the result after calling K.
* The benchmark command completed. Static path checking and hashing
  regressed at the paired median. The trials do not establish parity
  for the integrated path. There is no adoption recommendation.

## Open work

1. sources.rs needs a session, member and scope producers, use fixes,
   normalization, checked types, module desugaring and target admission.
   imports and targets still publish only their assignments.
2. load.rs needs live declaration reads and package boundaries, partial
   parser results and diagnostic retention. The current walk consumes
   resolved documents.
3. data.rs needs TypeScript parsing and AST traversal equivalent to OXC,
   package resolution, local linking and view admission.
4. static_data.rs needs the policy reader and interner tied to the live
   declaration store. Host read errors and attachment remain Rust.
5. tail.rs needs Forma folding, package design and library reads, lower
   icon, parameter and motion data on the same source generation.
6. dataset.rs needs the manifest, driver, lowered plans, hatches and
   runner. locals.rs needs scope and type checks, VM, layout and runner.
7. The stock Contract suite fails. The nine adapter calls across four
   files cannot support a whole-file integration claim.

Join the import and target results with syntax and session leases
first. Then drive the K loaders with real requests, attach declarations,
run the same tail over live assets, and repeat both full suites. Leave
Astra 6.3, Fable and Neon review seats open under the lane brief.

## Repository checks

Both attempts at npm run check reached the 60-second limit during
reference checking. The output was "LLP references and metadata:
spawnSync python3 ETIMEDOUT" and "Gate exceeded its 60-second budget."
All seven budget categories passed, 22 of 22 budget tests passed and
issue formatting passed. A separate python3 ref-check passed with
337 LLP documents, 2371 references, zero errors and zero unchecked.

## Integration results

The comparison gate finished with `failures []` and no added failures.
Both Cargo arms returned 101. Contract had 2275 passes, 116 named
failures, two ignored tests and one separately reproduced abort in
each arm. All 16 assigned tests passed in both. The dependent
exact-agent-mcp passed all 19 tests in each arm. The failure lists
are identical in evidence.json. The failed targets were compile_cost,
it, llp1248_wave1, pages, ported and vnext.

Selected output from the stock and adapter commands follows.

```
stock    apps/notes/app.contract: 34842712 instructions exceed 33762858; reduce compile work
adapter  apps/notes/app.contract: 34564687 instructions exceed 33762858; reduce compile work
both     fatal runtime error: stack overflow, aborting
both     error: 6 targets failed:
```

Each arm runs stack_depth::deep_whens_fit_a_small_stack alone first.
A SIGABRT there would otherwise stop the rest of the integration binary.
The remaining command excludes only that already-run case. Full logs
are in the cli-graph scratch target under reference.log, adapter.log,
reference_depth.log and adapter_depth.log. The local zsh logging command
tried to assign its read-only status variable after the runner finished.
That produced a shell error after the final evidence write. The script
itself and the separate replay checks recorded no failed steps.
