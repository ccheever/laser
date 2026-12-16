# Expressions audit response

The audit confirmed three source rows and found six gaps in the checks.
The other three source rows stay partial. The [coverage table](coverage.csv)
names their remaining Rust work. The audit found no incorrect output.

| Finding | Change | How to check |
| --- | --- | --- |
| F1. A literal base snapshot blocked a clean checkout | Reproduced the failure on 007. Refreshed all six base files and checked num, plan and engine copies against the integrated peers. The selected stdlib parser must still equal the source selection. | The standalone join compares the complete vendor file set with the newest snapshot by bytes and reports the matched snapshot for each file. |
| F2. Stale joined Lean counts | Assemble the current web sources, including active's walk and its private lookup dependency. The joined tests now distinguish lower's own test from the generated paint cases. | The default check verifies both targets, rebuilds both releases and writes the observed counts under `joined`. |
| F3. Accepted mutations | K replay and Wasm now test flat and non-flat reads, in-range and exhausted depth, call ids 62 and 63, pending resource, Return and truncated bytecode. The K boolean check also covers payloads 1 and 2. | `./check.sh mutate scope page` uses the reviewer's seed. The Wasm probe reads the changed file from the mutation copy. The pin ledger preserves previous results on unchanged sources. Partial files remain sampled. |
| F4. Incomplete bypass coverage | Enumerate every group ABI export from the implementation files in order, plus the two provider controls. Each generated binding can return default success without executing K. | The unchanged Cargo reference must pass. Each individual skip must print its own marker and fail the comparison. The check records the rejected names in `rung2.bypass_rejected`. |
| F5. Linker selection | Prepend the pinned Rust linker directory even when the system already has wasm-ld. Make a versioned link for clang under the check's work directory. | The check links the native and Wasm artifacts on Linux. The macOS host was unavailable for a direct rerun. |
| F6. Handwritten evidence and literal counts | The check derives its invocation from argv, records the repository commands and exits, and counts each successful field or program comparison after checking all CSS bytes. | Run `./check.sh`. Compare `evidence.json` with `oracle/check-parts.txt` and the generated comparison counters. Integration and repository failures are retained. |

## Shared plan and active walk

The adapter now converts the plan using the lead's shared adapter.
[plan_inputs.lsrk](plan_inputs.lsrk) imports the plan queries and
active walk. K chooses visible roots, expands resource pages and handlers,
and determines runtime dependencies and recovery. K also scans color
properties in the shared string pool. The harness exercises short
workspaces, suppressed arms, router exclusion, cyclic and nested reads,
status text, region keys and arguments. Its native control also compares
a compiled contract with a resource, action and live dataset against
the unmodified Rust functions.

The original constant evaluator, ordinary dataset map and paint effects,
layout lowering and snapshot publication still run in Rust. The new
tables expose code and plan rows. They do not supply evaluation results
or source ranges for expressions. [Notes for the lead](NOTES.md) specify
the missing data. No row is promoted on the strength of the new tables.
