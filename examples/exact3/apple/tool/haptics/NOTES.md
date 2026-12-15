# Haptics

## For the lead

No shared layout change is required. The plan projection in
`../oracle/projections.py` drops `PLAN_HAPTIC_KINDS` from
`semantics/sources.lsrk`. Please include that constant so the local
`AT_HAPTICS_KINDS` alias can go away. The standalone checker compares
the alias against the vendored declaration byte for byte.

Admission should lend validated JSON to `at_haptics_for_manifest`.
Drive read requests to completion, keep the successful selection private
to the haptics job and pass its cue count to `at_haptics_admit`.
Only success or the refusal text goes back to admission. The scalar and
slice API and the file transfer format are described in README.md.
The check keeps the pinned Swift line ceiling failure on both adapters
and stock Rust.
