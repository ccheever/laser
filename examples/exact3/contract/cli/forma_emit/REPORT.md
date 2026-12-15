# Forma conversion lane

**Blocked at differential coverage. Keep shipping Rust.** Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Laser 335a4d45. The last
integration merge was b6a8643bd. No compiler or reference-tree changes.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 3 | 1,726 | Partial generation tests and two untouched suites |
| 1 | 0 | 0 | |
| 2 | 5 | 2,104 | Four partial source files (2,095 lines) and one replayed golden (9) |
| 3 or 4 | 0 | 0 | |
| Total | 8 | 3,830 | Row sizes include Rust still in use |

K owns 27 entries covering argv, Unicode binding names and admission,
five binding writers, baseline policy, operation JSON, request checks,
CSS fragments and marker replacement. See README.md for ownership,
coverage.csv for the row claims and NOTES.md for the handoff.

## Verification

- 500/500 under native O3, ASan/UBSan and Pilot. 578 Wasm comparisons.
  Lean approved 1,090 of 1,710 sites per target with 620 residual.
- Five Rust captures, 2,224,128 native Unicode comparisons and eight
  million parser comparisons. The 27-entry bypass failed 402 cases.
  Nine targeted faults were refused. The additional 85 sampled faults,
  one manual timeout, four equivalents and regression work are described
  in research.md. One in-flight shell read an edited audit script and
  reported a syntax error after writing its tables. The corrected runner
  completed the plan resample with 5/5 refused.
- Stock and adapted runs each printed 1,813 passes, 82 failures and
  one ignored case. All 19 dependent tests passed. The same test names
  and outcomes appeared, including 10/10 generation, 4/4 export,
  1/1 import and 10/10 Forma CLI. Motion was 10/10 and icons 23/24
  through the existing compiler. These two suites do not establish K
  coverage. The grouped icon assertion failed on both isolated runs.
- Cargo failed compile_cost, it, llp1248_wave1, pages, ported and vnext.
  The it process overflowed its stack. Unreported cases are unknown.
  See evidence.json and oracle/*-failures.txt and oracle/*-icon.txt.
  The component runs were recorded separately and combined with the
  check driver's result parser. The stock shell lost the exact Cargo
  exit code. Its six-target failure is retained. Adapted Cargo exited 101.
- Paired median K/Rust time ratios were 1.450 for camel and 1.503 for
  screaming. Peak output capacity was 153 bytes for K and 64 for Rust.
  Parity is unproved. No integrated speed claim or adoption.

## Remaining work

Missing design and parameter producers, DTCG export and reimport,
isolated import and the overlay compiler prevent the command handoffs.
Rust retains the file and cleanup sequence, resolved values and export
filtering, request decoding, CSS cascade and retry. The sibling types,
layout, compilation and edit paths prevent full replay of three test
files. See BLOCKERS.md for details and the LSR1005 workaround. Resume
with the producer and completion interfaces, then rerun the unmodified
suites before any adoption. The lane forbids reviewers. Astra 6.3,
Fable and Neon seats remain open.

## Repository check

The first npm run check passed all seven budgets, 22/22 cap tests and
issue format. It ended with "LLP references and metadata: spawnSync
python3 ETIMEDOUT" and "Gate exceeded its 60-second budget." Running
python3 ref-check separately passed with 328 LLP documents, 2,171
references, zero errors and zero unchecked.

The retry also exceeded the gate budget (60.59s). The budget scan
passed. The cap tests, issue check and reference check each reported
ETIMEDOUT. All components passed either in the first run or separately.
The combined gate remains failed.
