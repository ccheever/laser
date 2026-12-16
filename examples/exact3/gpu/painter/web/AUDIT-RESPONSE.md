# Audit response for gpu/painter/web

## Browser comparison

The audit confirmed the native arms. Its host lacked wasm-ld. This run includes the Node comparison with 13 matching Wasm calls and the Rust waits witness. The three parent tests are stock controls. Full device validation and the negative trait check remain in Rust.

## F3 · Mutation inputs and totals

The previous seven mutations.tsv files contained 89 trials. Separate trace.tsv, window.tsv and registry.tsv contained eight each. The previous 113 included those 24. The current check verifies the digest of oracle/mutation-inputs.json, compiler and Rust pins, K files, vendored sources, vectors, harnesses and result tables. It checks the recorded source lines and recomputes the counts. The sweep section of evidence.json identifies every counted table. Historical initial.tsv is excluded. The same-pin samples are retained for unchanged implementations and vectors. Changes to adapter controls outside the mutation stage are covered by the current manifest.

| Table | Refused | Tried |
|---|---:|---:|
| oracle/mutations.tsv | 8 | 8 |

## F5 · Execution counts

24 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (24 vectors). Lean approved 143 of 208 sites, leaving 65 residual checks. The check rejected 6 directed Wasm edits. The Wasm run here used Node. The reviewer could rerun the three native modes only.

| Rust suite | Group | Passed |
|---|---|---:|
| parent control | stock | 3 |
