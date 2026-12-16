# Audit response for game/web/store

## F1 · A Rust status could bypass K

The old control stopped at the first request. Returning Session::done after the second request therefore escaped it. The adapter now captures the poison flag immediately before publishing the result, at the point where Session::code reads it.

In oracle/audit.py, gws_resume_0 still tests sequencing. A separate gws_status control allows both operations to finish, then rotates just the final K status among 0, 1 and 2. The harvest must change. The restore path returns the actual Session::done answer and must reproduce the original harvest. Both controls run in fresh processes. The reviewer's edit `return session.done(done);` failed the new check with `K answer unused` at gws_status. The real adapter passed both, plus the three original guard tests. This remains partial because the host makes both typed session calls and expands the macro.

## F3 · Mutation inputs and totals

The previous seven mutations.tsv files contained 89 trials. Separate trace.tsv, window.tsv and registry.tsv contained eight each. The previous 113 included those 24. The current check verifies the digest of oracle/mutation-inputs.json, compiler and Rust pins, K files, vendored sources, vectors, harnesses and result tables. It checks the recorded source lines and recomputes the counts. The sweep section of evidence.json identifies every counted table. Historical initial.tsv is excluded. The same-pin samples are retained for unchanged implementations and vectors. Changes to adapter controls outside the mutation stage are covered by the current manifest.

| Table | Refused | Tried |
|---|---:|---:|
| oracle/mutations.tsv | 13 | 13 |

## F5 · Execution counts

12 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (12 vectors). Lean approved 1 of 1 sites, leaving 0 residual checks. The check rejected 3 directed Wasm edits. The Wasm run here used Node. The reviewer could rerun the three native modes only.

| Rust suite | Group | Passed |
|---|---|---:|
| exact-game-web-store | stock | 0 |
| game/web/tests/guard.rs | adapter | 3 |
