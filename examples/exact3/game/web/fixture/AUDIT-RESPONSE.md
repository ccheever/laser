# Audit response for game/web/fixture

## F4 · The registry needed its own fixed replay

The primary fixture vectors cover fixture.lsrk. The sibling registry now runs its fixed slot vectors first in both `./check.sh replay` and `./check.sh mutant`. The regular check runs them in all four modes. A new case fills the last slot while leaving room for another byte, refuses a different key without writing it, and still finds the existing key. Another covers the pool extent and a malformed row. The check explicitly seeds M3 through M5 and refuses each in the slot Wasm replay. M1 and M2 remain covered by the tick vectors.

Three additional probe vectors cover setup, presentation and the overflow panic. The dispatch comparison verifies three independent decisions against seven original native sessions. These are recorded under dispatch, outside the primary controls.

The registry sweep was repeated with the slot replay as the fast stage. It refused seven edits there and one by comparing with BTreeMap. The full check retains the million-operation comparison. The atlas branch delegates the deliberately invalid allocation to Rust. Its precedence relies on the same unconditional size refusal as in the pinned original. Shape loans, simulation callbacks and browser failures remain as listed in coverage.csv.

## F3 · Mutation inputs and totals

The previous seven mutations.tsv files contained 89 trials. Separate trace.tsv, window.tsv and registry.tsv contained eight each. The previous 113 included those 24. The current check verifies the digest of oracle/mutation-inputs.json, compiler and Rust pins, K files, vendored sources, vectors, harnesses and result tables. It checks the recorded source lines and recomputes the counts. The sweep section of evidence.json identifies every counted table. Historical initial.tsv is excluded. The same-pin samples are retained for unchanged implementations and vectors. Changes to adapter controls outside the mutation stage are covered by the current manifest.

| Table | Refused | Tried |
|---|---:|---:|
| oracle/dispatch.tsv | 8 | 8 |
| oracle/mutations.tsv | 8 | 8 |
| oracle/registry.tsv | 8 | 8 |

## F5 · Execution counts

39 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (32 vectors and 4 slots and 3 dispatch). Lean approved 387 of 605 sites, leaving 218 residual checks. The check rejected 13 directed Wasm edits. The Wasm run here used Node. The reviewer could rerun the three native modes only.

| Rust suite | Group | Passed |
|---|---|---:|
| stock fixture | stock | 10 |
| game/web/fixture/tests/native.rs | adapter | 6 |
| game/hosted/tests/contract.rs | adapter | 12 |
| sidecar | adapter | 4 |
