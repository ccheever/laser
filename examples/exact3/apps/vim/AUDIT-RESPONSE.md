# Audit response: apps/vim

This answers `AUDIT.md` (round 2, opus, revision `513a16a27`) and
`AUDIT-2.md` (neon, revision `f871cbfb9`). Every check named here runs from
`./check.sh` in this directory unless the line says otherwise. STEER named
compiler `91ed8193`; Update 6 of `COMPILER.md` moved the pin to `335a4d45`
during this round, and the branch merges `origin/port/exact3` at that pin.
The final check ran under `335a4d45` with Rust 1.100.1. Its counts are in
`evidence.json`.

## AUDIT.md

### F1. `vim_ex` trapped where Rust answers (`lines==0`)

- Change: `lib.lsrk` saturates as Rust does: `if lines==0: n=0`, else
  `n>=lines` selects the last row. The adapter no longer reaches a trap.
- Added the failing inputs first:
  - `test_ex_empty_lines` sends `1`, `5`, `0` and `+1` with no lines.
  - `oracle/ref.rs` clears `VimHost.buffer.lines` through the public field
    and asserts row 0 and the message "line 1" for the same four
    commands. `through_k` runs the same code against K.
  - `oracle/generated.rs` now fuzzes `vim_ex` against the numeric branch of
    Rust `execute_ex_command`: 1,000,000 commands, with `lines` drawn from
    0, 1, 2, 10, `u32::MAX` and random values.
- Covered by: three-arm `tests.lsrk`, Wasm, `generated`, `through_k`.

### F4. VM1 and VM2 passed the whole check

- VM1, the overflow guard `/10` → `/10+1`: `test_ex_plus_overflow` sends
  `18446744073709551615` (row 9 of 10) and `18446744073709551616` (not a
  number).
- VM2, the lone `+`: the same test sends `+` (not a number) and `+3`.
- Both mutations and the auditor's V2 are in `oracle/mutations`, which the
  full check must refuse on all three native arms.
- `generated.rs` fuzzes `vim_ex` (above), so the reader has a
  million-input comparison (R11).

### F2. The adapter bypass

The audit inferred the gap for vim. The check now has the same call probe
as caltrain/data:

- `oracle/calls.tsv` lists every public adapter method that claims K
  work and the K functions it must reach. `call_probe.py` refuses an
  adapter that calls a `k::` function no row requires.
- The control replays the Rust-derived vectors, the adapter unit suite
  and the original `tests/vim.rs` against an adapter whose generated
  bindings log each successful K return. Every required pair must appear.
- Covered by: `./check.sh`, `adapter_calls` in `evidence.json`.

### F3. Stale vendored base and Markdown

- `vendor/base/003` was replaced by `vendor/base/006`, the newest snapshot.
- `oracle/verify_vendor.py` runs first in the check. It refuses a base
  older than the newest snapshot and any copy that differs from the shared
  bytes. Vim vendors no Markdown.

## AUDIT-2.md

- F1: as AUDIT F1.
- F2: as AUDIT F2.
- F3 (41 wrong `base_case` scalars in base 003): base 006 is vendored.
  The check compares `base_whitespace` with Rust on all 1,112,064
  scalars.
- F5 V1, `vim_edit` UTF-8 refusal: `test_edit_utf8_guard` sends a
  truncated four-byte sequence, then the full one. The mutation is
  seeded.
- F5 V2: as AUDIT F4.

## Found in this round

### K answered where Rust panics: undo after public line edits

The new seeded edit scripts (below) found it. `Buffer.lines` is public.
After a caller removes or clears lines, Rust `undo`/`redo` indexes the
recorded row and panics. K kept row-relative offsets and answered in 4
of 8 such states. `vim_history` in `buffer.lsrk` now refuses, before
changing anything, exactly where Rust's `apply_delta` indexes a missing
row, slices past a line or splits a character. The adapter's assertion
then panics as Rust does. The scripts mark each of these calls, 596 in
total, and require K to refuse.

### K trapped or looped where Rust answers: public view sizes below the minimum

A kmutate survivor in `vim_cursor` led here. `VimHost.view_cols` and
`view_rows` are public. The constructor and `on_resize` clamp them to at
least 10 and 4, but a caller can assign smaller values. Rust then still
answers: `text_rows` is `max(view_rows-2, 1)` and the cursor and command
row saturate. K did not:

- `vim_cursor` and `vim_top` subtracted 3 and 2 from the row count and
  trapped below 3 rows;
- `vim_frame` refused fewer than 10 columns or 4 rows, so the adapter's
  grow-and-retry loop never ended;
- the adapter passed `view_rows - 2` to the reducer.

The failing vectors came first. Cursors with the first visible row far
above the cursor and with 3, 2 and 0 rows, views at 9×3, 1×2 and 0×0, and
seeded walks at 9×3, 12×2 and 5×0 failed 162 vectors against the old
K. `vim_text_rows` in `lib.lsrk` now gives Rust's row count to all
three, and the adapter calls it for the reducer. `calls.tsv` requires it
from `process_key`. `test_frame_bounds` had asserted the old refusal; it
now requires a frame at 9 columns and at 3 rows.

`lib.lsrk` was sampled again under 335a4d45 after the fix.

## Every implementation file under kmutate (STEER 2)

`kmutate` ran on `lib`, `buffer`, `message` and `wire` with every
condition and arithmetic fault plus 30 constants, seed 2. The samples are
in `oracle/kmutate`. The first `buffer.lsrk` sample left 130 survivors,
mostly in the undo history. After the history refusal changed the file,
it was sampled again and left 56. The answers:

- `oracle/ref.rs` `edit_scripts`: 52 seeded scripts of 40, 120 and 700
  calls through the public `Buffer`. They use insert, newline, backspace,
  delete, replace, open line, yank, delete range, paste, undo, redo, a
  register assignment, a line assignment, removal, clear and save. After
  each call the hash takes the returned position, the dirty flag, the
  register and every line. `vim_script` in `oracle/test.lsrk` drives
  `vim_edit` with the arguments each adapter method passes.
- 14 directed scripts follow the seeded ones. They:
  - undo and redo joins, splits and pastes of a lone LF, also after a
    public line edit;
  - undo past a shortened or multibyte line, where Rust panics;
  - undo and redo records of different sizes;
  - yank across lines.
- Each yank now hashes the message `yank_range` returns.
- `walks`, `scripted`, `cursors` and `ex_ops` in `ref.rs` compare reducer
  states, frames and ex parses.
- K tests:
  - `test_buffer_guards`, `test_intent_codes`, `test_reducer_steps`,
    `test_intent_positions`, `test_fault_text`, `test_frame_bounds` and
    `test_frame_exact_loan`;
  - `test_edit_loans` lends the document, history and scratch loans one
    byte short and then exact, for each guard of an edit, undo and redo.
    It also checks that a new edit drops the undone history bytes;
  - `test_scratch_loans` covers deletes and yanks. It also checks that
    operations outside 1 to 12 are refused.
- `vim_historycase` cycles three letters. With two, the 257-edit history
  repeated with period two, and an offset error of two bytes went
  unseen.
- `vim_commit` and `vim_history` write `m[13]` to `m[15]`, which no code
  reads. The writes are left in place so the committed sample still
  matches the source line for line. A survivor row records them.
- `mutation-survivors.tsv` gives the reason for each equivalent change.

`python3 oracle/recheck.py oracle/kmutate/*.tsv` reapplies every survivor
to the current source. Its output is `oracle/rechecked.tsv`: every row is
`refused` or `equivalent`.

Counts: 1167 sampled changes, 1102 refused at once, 65 survived, none timed
out. On recheck 38 are refused and 27 are equivalent. The recheck
ran under 335a4d45.

## Coverage

- `src/buffer.rs` complete, rung 2.
- `src/lib.rs` partial, rung 2. Rust still owns the Ibex module, its call
  signature and shapes, the `ModalState` and frame `Value` conversions and
  the terminal links.
- `tests/vim.rs` replayed, rung 2. `build.rs` and `src/main.rs` untouched.
