# Preflight and wiring cases

Source the lane environment and run `./check.sh`. This group
uses the [corpus observer](../corpus_cases/README.md). One template
location assertion fails on the pin. The separate location probe
records another 14 calls without bypassing the original assertion.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| it/miswiring.rs | 18 | 168 | 1 |
| it/refusal_remedies.rs | 12 | 96 | 0 |
| preflight.rs | 34 | 113 | 0 |
| preflight/regressions.rs | 21 | 70 | 0 |
| Total | 85 | 447 | 1 |

Each K target scans 463 calls and checks an additional 415 inputs
and responses. Those include 241 file observations, 166 preflight
or build subprocesses and eight local Bun binding replies. The
file checks include the Caltrain fixture and a malformed JSON
document. Each JSON parse must match the expected acceptance.
The process checks compare arguments and status with the stdout
and stderr protocol. The digest covers all normalized bytes,
including relative package references between temporary apps.

Rust runs the compiler, test setup, package checks and original
assertions. Bun runs the local API probes. K checks the source
and result records, file contents and response format. The
negative checks mutate tokenization, plan encoding, file suffix
matching and response classification.
