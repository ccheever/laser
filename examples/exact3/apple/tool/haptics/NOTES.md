# Haptics

## For the lead

The shared projection now includes `PLAN_HAPTIC_KINDS`. Haptics uses
that constant directly and checks it against the lead's copy. No shared
layout change is needed.

The lead join at e8e8008207 fails with missing `base_toml_get`,
`base_toml` and `base_toml_sorted`, including when haptics is absent.
The `catalogue_inputs` and `world` TOML readers are now byte-identical
16-word readers. `combined.graph` deduplicates by content but
`scoped_toml` renames the first reader's symbols for the old 13-word
layout. Please retire that rename for these identical readers. With
only that rename disabled in a scratch process, all 353 sources build
with 13,754 approvals and 7,734 residual checks. [joined.json](joined.json)
records the failed and control joins. No lead file was edited.

Both the Python entry point used by the lead and check.sh run the
storage controls. Read new reports from the isolated Cargo target under
`at_haptics/evidence.json` and `at_haptics/storage.json`. The checker
leaves the committed reports untouched.

Admission should lend validated JSON to `at_haptics_for_manifest`.
Drive read requests to completion, keep the successful selection private
to the haptics job and pass its cue count to `at_haptics_admit`.
Only success or the refusal text goes back to admission. The scalar and
slice API and the file transfer format are described in README.md.
The check keeps the pinned Swift line ceiling failure on both adapters
and stock Rust.
