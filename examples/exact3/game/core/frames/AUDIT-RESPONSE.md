# Frames audit response

The review confirmed the 16 coverage rows and found two gaps.
There was no stock Rust result mismatch.

## Action 8 in the publication edit cursor

Added the exact empty input at actions 7 and 8, the neighboring 9
case and a maximum-action case with nonzero cursors. The terminal
completion stays at 7. A malformed completion returns 8 without moving
the cursors. Changing `action>7` to `action>8` in a scratch copy gave
73/74 passed and failed `test_gc_frames_delta_limits` on all three
arms. The original implementation already answered correctly.
The change is retained in [faults.tsv](oracle/faults.tsv), and
[the ABI probes](oracle/adapter/probes.rs) test the same boundary.

## Stale joined library and codec evidence

After merging the sibling codec, `./check.sh inputs` detected both
old digests. The library began with 845e5f4bd203 and the extra replay
with f0c0773368f7, matching the review. The command recomputes the
digests from the actual joins, including the main replay and adapter.
It checks the compiler pin and runs without a Rust tree. The full
check regenerates [the receipt](evidence.json) in scratch, including
the measured Lean counts for both targets. No vendored base files
exist here or appear under this group in STALE-BASE.tsv.

## Host findings

The wrapper uses the selected SDK's linker through a scratch
`ld64.lld` link on Darwin. The wasm-ld search is unchanged. This
implements the reviewer's workaround and remains untested locally on
macOS. Core registration requires the game's pinned Bun or newer.
The wrapper checks BUN, the HOME installation documented by the game
and PATH before starting the long run. No test is skipped.

## Additional mutations

Ran kmutate with seed 13 on all seven production files, using the
[existing commands](research.md) with `--seed 13`. The sweep spanned
the compiler update. The new [samples](oracle/mutations/seed13/)
contain 264 changes, 251 initially refused. Five survivors were
equivalent, including the saturated sum at exact equality. Eight
required tests. The main and extra checks replay the distinguishing
mutations with the current compiler.

The new cases cover all 16 sparse overrides, capacity exhaustion in
the member loop, a malformed break count, an inactive entity, an
oversized active list or next bank and conflicting looks in a stored
row. The two identical `or` tokens in the bank validation line have
separate retained edits. One publication mutation stopped advancing
the edit cursor. I stopped that sample, added an explicit progress
check and direct cursor tests, and reran the complete publication
sample. No completed sample timed out.
