# Diagnostics, lint and spelling inputs

Run `./check.sh` here after sourcing the lane environment.
The [observer](../corpus_cases/README.md) runs each original body
before any separate probe. Nine failures match the stock integration
suite. Seven additional probes submit 71 calls beyond those failures.
One reads all 29 app entry files in sorted order, including Shop.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| it/action_related.rs | 12 | 55 | 0 |
| it/assignment_diagnostics.rs | 2 | 2 | 0 |
| it/diagnostics.rs | 30 | 357 | 4 |
| it/diagnostics/authored.rs | 1 | 10 | 1 |
| it/inference_order.rs | 4 | 5 | 0 |
| it/lint.rs | 34 | 502 | 3 |
| it/spelling.rs | 7 | 24 | 1 |
| read_after_write.rs | 6 | 47 | 0 |
| Total | 96 | 1002 | 9 |

Both K targets scan 1,073 source inputs and check the returned plans
and diagnostic records. In addition to the source call digests,
extra.tsv pins the observed arguments, stdout, stderr, statuses,
names and size calculation. Temporary app roots are normalized
including JSON-escaped directory names.

The command tests consume 219 subprocess observations and check
the by-value error budget. The six u32 handles of CliCompileError
refer to data held elsewhere. The original Rust size assertion
remains in the test. The spelling cases exercise 382 provenance
rows, 26 motion properties, 13 rename hints and 12 direct spelling
inputs. The latter use the lowerer's spelling rules. Rust still
runs the compiler, motion parsers, runner and original assertions.

The mutations change lexing, plan encoding, successful JSON
classification and motion name acceptance. Each must fail.
