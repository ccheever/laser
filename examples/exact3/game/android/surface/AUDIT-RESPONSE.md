# Audit response for game/android/surface

## Android boundary

The audit confirmed the native table checks. The check compares the registry and both adapter calls. It does not execute JNI, a native Android window or an audio stream. The row remains an adapter.

## F3 · Mutation inputs and totals

The previous seven mutations.tsv files contained 89 trials. Separate trace.tsv, window.tsv and registry.tsv contained eight each. The previous 113 included those 24. The current check verifies the digest of oracle/mutation-inputs.json, compiler and Rust pins, K files, vendored sources, vectors, harnesses and result tables. It checks the recorded source lines and recomputes the counts. The sweep section of evidence.json identifies every counted table. Historical initial.tsv is excluded. The same-pin samples are retained for unchanged implementations and vectors. Changes to adapter controls outside the mutation stage are covered by the current manifest.

| Table | Refused | Tried |
|---|---:|---:|
| oracle/mutations.tsv | 36 | 36 |

## F5 · Execution counts

10 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (10 vectors). Lean approved 5 of 5 sites, leaving 0 residual checks. The check rejected 4 directed Wasm edits. The Wasm run here used Node. The reviewer could rerun the three native modes only.

No Rust test suite runs for this boundary. Harness comparisons are separate.
