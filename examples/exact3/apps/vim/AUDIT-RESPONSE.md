# Audit response: apps/vim

## Round 3: `AUDIT.md` of 2026-12-16 (opus, revision `03cc742837`)

The branch merges `origin/port/exact3` at `03cc742837`, which carries
compiler update 7. Every check below ran under `3214567e` with Rust
1.100.1. The counts are in `evidence.json`. `STALE-BASE.tsv` lists no
file of this directory. The unused `vendor/plan` copy is deleted, and
`verify_vendor.py` refuses it. The vendored base is compared by content
with snapshot `007`.

### F3. `vim_top` and `vim_cursor` trapped at `u32::MAX` where Rust answers

- Vectors first: `extremes()` in `oracle/ref.rs` sets `modal.row`,
  `modal.col`, the anchor and `top_row` to values at and near `u32::MAX`,
  in 11 combinations. It covers normal, visual, visual-line and command
  mode at 80×24, 10×4 and 9×3. For each it records Rust's
  `cursor_override`, the whole frame and the scroll after `on_resize`. At
  80×24 it also records the state after three keys from that state. That
  is 528 vectors.
- Before the fix, 212 of them failed in the K replay: 72 cursors, 116
  frames and 24 scrolls. The frame failures were a third trap the audit
  did not name: `vim_frame` added one to the row and column for the
  status line, and added `top` to the row index.
- Change, in `lib.lsrk`:
  - `vim_top` scrolls to `row-(rows-1)`, the same number as Rust's
    `row+1-rows`.
  - `vim_cursor` adds the gutter to the column in `u64` before the clamp.
  - `vim_frame` writes `row+1` and `col+1` through `vim_succ`, which
    prints 4294967296 at `u32::MAX`. A row past the document is blank
    without forming `top+i`.
- Covered by: the 528 vectors, on three native arms and Wasm, and through
  the adapter (`through_k`). The adapter run also covers `on_resize` and
  `cursor_override` of the public `VimHost`.

### F4. After Rust's undo or redo panic, the state differed

- Rust pops the history entry, then `apply_delta` panics before any line
  changes. K refused before popping, so a caller that caught the panic and
  retried got a different answer.
- Vectors first: the edit scripts in `oracle/ref.rs` now continue from the
  state a panic leaves (`b = trial`) and hash it. Before, they continued
  from the state before the call. The K replay in `vim_script` hashes the
  state its refusal leaves. Four directed scripts were added: the
  auditor's undo and redo shapes, after `lines[0]="é"` and then a restore
  and a retry; undo after the lines are cleared; and undo after a removed
  line. 52 script vectors failed before the fix.
- Change: `vim_drop` in `buffer.lsrk` removes the entry and its saved bytes
  and moves the later entries down. `vim_history` calls it at each point
  where Rust's `apply_delta` panics. The adapter already asserts on the
  refusal after K returns, so its buffers hold the popped state, as Rust's
  do.
- The mutation sample of `buffer.lsrk` then found that the vectors
  barely saw what `vim_drop` leaves. The changed program survived when it
  removed the saved bytes at another place, kept the wrong byte count, or
  moved the later entries wrongly. In those scripts each dropped entry was
  an insert, whose undo entry saves no text, and no entries lay above it.
  Three more directed scripts replace characters of 1, 2 and 3 bytes, so
  every entry keeps text of its own size:
  - an undo panics under two redo entries, which are then redone and
    undone;
  - a redo panics under three redo entries, and under two.
  In Rust two later redos also panic: their byte offsets fall inside a
  character that the dropped entry would have replaced.
  `test_dropped_entry_text` in `oracle/test.lsrk` checks the retained text
  count after the undo panic: 4 bytes, from Rust's stacks (`é` kept by the
  undo entry left, `w` and `z` by the two redo entries; 7 before the
  panic). That count is otherwise seen only by Rust's private
  `undo_retained_bytes`. With these, every `vim_drop` survivor is refused,
  except two that are the same program (rows in `mutation-survivors.tsv`).
- Covered by: the 73 edit-script vectors (607 calls on which Rust panics)
  and `test_dropped_entry_text`, in the K replay, on three arms and Wasm,
  and through the adapter.

### F2, inferred here: a Rust answer for one input of an entry

The probe files are byte-identical in the four crates, and caltrain/data's
`AUDIT-RESPONSE.md` describes the change. In short:
- every invocation of every `calls.tsv` entry must see a return from one
  of its own K functions, or the check fails (`K_MISSING`);
- each entry is run again with every K return inside it replaced by
  another answer K gave in the same run that fits the call. How the
  adapter reacts must equal the entry's row in the committed
  `oracle/dependence.tsv`. That table is a ratchet: an adapter that calls
  K and then returns another answer stops reacting, its class changes,
  and the check fails.

Covered by: `./check.sh` stage "observed ... invocations, each answered by
K; ... refused N of N entries and branches ..., as oracle/dependence.tsv
records" (`adapter_calls` in `evidence.json`).

Here: 27,333 invocations, all answered by K; 1 Rust substitute caught on
every invocation; and 31 of 31 entries and branches refused, with these
classes:
- `swap:answer`, 27: another K answer changed the answers.
  `buffer.rs::backspace`, `buffer.rs::clamp_pos`,
  `buffer.rs::delete_char`, `buffer.rs::delete_range`,
  `buffer.rs::from_text`, `buffer.rs::insert_text`,
  `buffer.rs::next_search_hit`, `buffer.rs::open_file`,
  `buffer.rs::open_line_above`, `buffer.rs::open_line_below`,
  `buffer.rs::paste`, `buffer.rs::redo`, `buffer.rs::refresh_search`,
  `buffer.rs::replace_char`, `buffer.rs::save`, `buffer.rs::set_search`,
  `buffer.rs::text`, `buffer.rs::undo_retained_bytes`,
  `buffer.rs::yank_range`, `lib.rs::build_frame`, `lib.rs::call`,
  `lib.rs::cursor_override`, `lib.rs::new`, `lib.rs::on_resize`,
  `lib.rs::open_file`, `lib.rs::process_key`, `lib.rs::with_module`.
- `swap:panic;one:answer`, 1: every return swapped crashes the adapter;
  one return swapped alone changed the answers. `buffer.rs::undo`.
- `swap:panic`, 3: the adapter crashes on another answer, and none of
  the first four returns swapped alone changed the answers.
  `buffer.rs::insert_newline`, `buffer.rs::line`,
  `buffer.rs::line_char_len`.

The weak entries are `buffer.rs::insert_newline`, `buffer.rs::line`,
`buffer.rs::line_char_len`. A crash or an altered byte shows that the
adapter reads K's answer. It cannot show that the adapter returns it: an
adapter that decodes K's answer and then returns another one would react
in the same way. The lane report lists them.

### R12: loans that double

The adapter's retry loans now double only up to `u32::MAX`
(`limits::grow`). A K refusal of a `u32::MAX` loan is the limit. The
doubling no longer panics at 2^32 first. `oracle/limits.rs` tests the cap
and the final refusal.

### Mutation sweep

The vim vectors and tests changed, so all four K files were sampled again
under `3214567e`, at seed 2 with the same fault classes as before: every
condition and arithmetic fault and 30 constants.

| File | Seeded | Refused at once | Survived |
|---|---:|---:|---:|
| `wire.lsrk` | 60 | 59 | 1 |
| `buffer.lsrk` | 728 | 709 | 19 |
| `message.lsrk` | 105 | 105 | 0 |
| `lib.lsrk` | 363 | 351 | 12 |
| Total | 1,256 | 1,224 | 32 |

- A first `buffer.lsrk` sample found eight survivors in `vim_drop`. The
  F4 section above describes the three directed scripts and the K test
  that refuse six of them. The other two are the same program. That
  sample was dropped and all four files were sampled again on the new
  vectors.
- In the `lib.lsrk` sample, `vim_ex` read `:` as a digit (`c>57` became
  `c>58`) and no vector saw it. `ex_ops` in `oracle/ref.rs` now also
  sends `:`, `1:`, `12:3`, `/`, `1/` and `9/9`, the bytes on each side of
  the digits, as 24 vectors. The generated ex commands in
  `oracle/generated.rs` draw `/` and `:` too.
- Those 24 vectors came after the samples. No K file or K test changed,
  so kmutate's seed 2 picks the same faults, and added vectors can only
  refuse more of them. `oracle/recheck.py` re-applied every survivor on
  the final inputs: 1 refused (the `:` fault), 31 the same program, each
  with a row in `mutation-survivors.tsv` (`oracle/rechecked.tsv`).
  `oracle/kmutate/inputs.tsv` records this, with the SHA-256 of the
  final inputs. The rows that moved with their lines keep their reasons.

### Rows

`buffer.rs` stays `complete` at rung 2, and `lib.rs` stays `partial` at
rung 2 with the same named remainder.

## Earlier rounds

What follows answered the round-2 `AUDIT.md` (opus, revision
`513a16a27`) and `AUDIT-2.md` (neon, revision `f871cbfb9`), under compiler
`335a4d45`.

## Round 2: AUDIT.md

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

## Round 2: AUDIT-2.md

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
