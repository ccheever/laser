# Contract CLI manifest group report

The group owns eight files and 2,850 Rust lines at Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The check used Laser
3214567e49a7c269f30b969994aa3e2fde1541a2 with base snapshot 007.
The work is on lane/contract-cli-g-manifest.

## Coverage

| Rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0 | 1 | 118 |
| 1 | 0 | 0 |
| 2 | 7 | 2,732 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Counts use the highest evidence rung of each row. The three complete
sources are activities, watch and widgets, totaling 539 lines. The
four partial sources total 2,193 lines. Rung 2 on a partial row
covers only the behavior described in the ledger. The remaining test
file is untouched. Its four tests exercise Rust compilation and
formatting and therefore have no K replay credit.

## Checks

* Native builds passed Lean verification. The grant archive had 75
  approved sites and 47 residuals. The joined archive had 2,492
  approved sites and 1,570 residuals.
* The 56 grant tests and 1,318 manifest tests passed on native,
  forced ASan/UBSan, Pilot and wasm32. The 1,317 manifest vectors
  also matched at the native ABI with exact output capacity and
  returned the expected refusal with one byte less.
* The generated run matched one million JSON values or errors,
  one million inspections, one million secret grant outputs and
  one million diagnostic offsets. There were 355,681 syntax errors.
* The grant check refused 39 of 40 mutations. The remaining change
  treats zero as a failure where the size helper cannot return zero.
  See mutation-sample.tsv and mutation-survivors.tsv. The seeded samples across 14 joined
  source files refused 42 of 42 faults. Four directed faults that
  omitted a diagnostic or replaced its ID were also caught.
  The committed schema data is compared with the pinned schema.
  The sample is limited to three faults per joined implementation file.
* All 28 response checks observed K. All 28 deliberately discarded
  responses failed their corresponding assertions as required.
* npm run check passed the budgets, 22 cap tests, issue format and
  the reference check. The latter checked 337 LLP documents and
  2,371 references with zero errors and zero unchecked.
* The suffix benchmark measured 200,000 calls per sample. The median
  was 10.40 ms for Rust and 66.93 ms for K. Both borrowed the result
  with zero heap bytes per lookup by inspection. This narrow baseline
  does not measure a whole publication or compiler run.

## Integration

The full integration gate failed. Both Cargo commands exited 101.
The stock and adapter runs each passed 2,273 Contract tests, failed
118 and ignored four. Each passed all 19 tests of exact-agent-mcp.
Each passed the 13 manifest and four declared-source cases.
Some of the inline tests still use private Rust schema machinery.

The runs share 117 failures. Stock alone timed out in the action
parameter inference test. The adapter alone failed publication
recovery with `Too many open files (os error 24)` at inotify setup.
On the unchanged adapter binaries, publication recovery passed in
isolation and action inference failed in 5.41 s with
`action parameter inference did not terminate: some(a{i})`.
The original integration difference remains a failure. The group
directory contains suite-failures.txt with each failed target and
the first diagnostic from each test. The full stock.log and
adapter.log are in scratch/target/cli-manifest.

The initial baseline recorded 2,275 passes and 116 failures. A
growth threshold failed in the first overlay and passed on rerun.
The second baseline and 24-method overlay both recorded 2,274
passes and 117 failures. The 28-method run above supersedes both.
BLOCKERS.md records those diagnostics and the failed binding,
dependency search, control and disk space attempts.

## Evidence collection

Run `./check.sh` in the manifest group to execute all stages. The
committed evidence combines stages run separately on the same pins.
The group check originally reported `sample_schema` and
`sample_strings`, each with two refusals and a survivor. The added
nested equality vector and completed read error probe were followed
by fresh native comparisons, all manifest replay targets, the full
generated run and both affected samples. Prior findings are retained
in evidence.json. No K source changed between these checks.
The first control rebuild after the suites hit OS error 28. The
successful retry rebuilt the controls on the same overlay.
The suite failures and isolated failure keep the overall result red.

## Remaining dependencies

* Manifest selection uses K requests. The Rust workspace still
  supplies policy reads, canonicalization, captured paths and parts
  of the public read and error wrappers. Paths and session have
  not published a complete joined implementation for that state.
* Build-time auth checks on captured projections match the extracted
  Rust decisions. Source walking, grant discovery, plan call lookup
  and span resolution remain with the Rust compiler in integration.
  Their full upstream K producers have not been joined.
* Schema checking covers the fixed app.schema.json. The private
  introspection, dynamic pattern parser and regex compilation tests
  still use Rust. The K implementation has no general regex compiler.
* K orders strings reads and publishes the tables and errors. The
  workspace directory and read operations remain in the Rust shim.
  Distinct invalid UTF-8 filenames can merge in its lossy name map.
* The declared-source file requires the compiler and formatter.
  Those groups do not yet provide the complete K paths for the four
  cases. No Rust-only result was counted as a K replay.


## Next work

Join the workspace and compiler producers when available, preserve
raw directory identities, and implement or adopt a K dynamic regex
provider. Recheck the schema and declared-source cases through those
producers. Investigate the stock failures before claiming rung 3.
