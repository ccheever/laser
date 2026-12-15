# Response to the game-data audit

The audit is `$LANE_ROOT/AUDIT.md`. It audited laser revision `7ed7c602`
and compiler `91ed8193`, and its verdict was VERIFIED WITH GAPS. Each
finding below says what changed and which check now covers it. The
commits are on this branch after `7ed7c602`. The compiler is now
update 6 (`335a4d45`), merged in `b6a8643bd`.

## F1. A required field held only as retired (slots)

The committed K was right. No test depended on the guard.

- `tests/audit.lsrk` `test_gd_required_active` drives
  `gd_slot_next` with a saved entry that is retired and carries a
  required tag. The test needs the skip with `written=2`, then
  `MissingField{ty:1,tag:7}` at position 1. With both entries saved
  it needs success, and `gd_select` must return the active row.
- `oracle/adapter/probe.rs` case "retired" runs the audit's E28
  through `step`, once for the original crate and once for the
  overlay. `run.sh` diffs the two outputs.
- The audit's mutant M5 is in `oracle/regressions.json`. The check's
  mutation stage requires the mutant to fail a K test.

## F2. `record_id` of an enum (migration)

The committed K was right. No test depended on the enum branch.

- `test_gd_identity_kinds` pins `gd_identity` for kinds 16 (enum,
  including id `u64::MAX`), 15 and 17 and two non-records.
- `probe.rs` case "enum" migrates an enum (`migrate::<OldEnum,
  NewEnum>`) and prints `record_id`, `source()` and `destination()`
  on both sides.
- Mutant M9 is in `regressions.json`.

## F3. The rung-3 control could not see an adapter that ignores K

`oracle/adapter/bypass.py` now runs a second control after the
bypass control. For each function in `oracle/adapter/required.txt`,
`GD_SPOIL=<name>` lets K compute its answer, then spoils it: a bool
is negated and an integer field is xored with 1. Every field of a
result record is spoiled. The probe and the dependent tests must then
fail or print a different answer. A function whose spoiled answer
changes nothing fails the check with "adapter answers not consumed by
the probe".

- The control found one gap of its own: nothing in the probe
  consumed `gd_variant_id`. The probe gained an enum-evolution case
  ("variant plan"). That function then left the adapter when the
  retired keying changed (see "Defects the new vectors found").
- The audit's seeded fault F12 was repeated in a clone. `gd_alt` and
  `gd_cursor_read` were called and their answers discarded. The
  check now fails with `adapter answers not consumed by the probe:
  ['gd_alt']`. The F12 shape is spoiled-answer tolerance, so the
  same control covers every entry in `required.txt`.
- Counts are in `evidence.json`: `rungs.adapter.spoil_refusals`
  and `bypass_refusals`.

## F4. Above 4 GiB, step and rewrite trapped where Rust answers

Required by the coordinator. The overlay now gives Rust's answer or
Rust's own refusal value. It never traps.

- The reader's absolute position is a u64 in K: `GDReader.absolute`,
  `gd_advance(limit, pos, size: u64) -> u64` (the sentinel is
  `u64::MAX`). `gd_slot_next`, `gd_cursor_read` and `gd_cursor_end`
  take and return u64 positions. Rust's `step`, `rewrite` and
  `Cursor` therefore answer as Rust does at any position.
- The adapter hands K windows of the input, never the whole slice.
  `take` calls `gd_advance` only. The bool and `$name` reads use
  bounded windows. The migration header is copied in 1 MiB chunks.
  A slice longer than `u32::MAX` given to a K byte routine is
  refused with `DecodeError::TooLong{capacity: u32::MAX, len}`, a
  value of Rust's own error type. Rust answers those calls (`len()`
  on zeroed bytes gives `Ok(0)`), so this is a stated refusal, not
  Rust's answer. It applies to `len`, `count`, `bytes`, `str`,
  `section`, `decode_list`, `Shape::decode` and value `skip` when
  more than 4 GiB remain after the position.
- `oracle/adapter/wide.rs` runs a zeroed 2^32+8 byte input through
  `step`, `renamed(..).rewrite` and `Cursor` at positions 2^32-2,
  2^32-1, 2^32 and 2^32+1, on the original crate and on the overlay.
  `run.sh` diffs the two outputs. The evidence records
  `wide_cases_equal`. `wide.rs limit` asserts the refusal on each
  side of the boundary: `len()` on 2^32-1 bytes succeeds; on 2^32
  and 2^32+1 bytes it refuses.
- `test_gd_absolute_positions` pins `gd_advance` at and past 2^32 in
  the K suite on all arms.
- The limit is stated in README.md under "Storage contracts" and in
  the notes of the codec, slots and migration rows of coverage.csv.

## F5. A truncated default stream in the direct-ABI decoder

`test_gd_default_prefix` gives `gd_decode` every prefix of a default
stream from 4 to 9 bytes. A truncated stream must refuse with
`MissingField{ty:1,tag:7}` and write nothing. The whole stream
decodes the default byte 42. Mutant M13 is in `regressions.json`.

## The vendored paths

`coverage.csv` names `vendor/base/text.lsrk`, `number.lsrk` and
`fields.lsrk`. All three exist and equal snapshot 006, the newest
under `examples/exact3/base/snapshot/`. `refresh.py` checks them on
every run. `$KPORT/STALE-BASE.tsv` lists nothing for this directory.
The `001/` and `002/` paths in the coordinator's note come from older
revisions of the ledger. Commit `dbb7fb400` moved the copies to
snapshot 006 and renamed the rows, before the audited revision. The
check now also fails when any `k_paths` entry of coverage.csv does
not exist.

## kmutate on every implementation file

PLACEHOLDER-KMUTATE

## Defects the new vectors found

PLACEHOLDER-DEFECTS

## The check itself

- `check.sh` takes every tool and tree from the environment. It names
  no lane path, and neither does any script it calls. It runs from a
  clean clone.
- Generated K (`escape.lsrk`, the replay pages are regenerated per
  run; the committed `oracle/golden.txt` sample lets
  `./check.sh build` build both targets with no Rust tree present).
- R9: the bypass and spoil controls. R10: the crate and adapter use
  no serde, threads, sockets or files. R11: the differential runs a
  seeded million-case generated grammar through schema decoding,
  reading, text, spans, headers, value decoding, skip, conversion and
  diagnostics. R12: see F4. R13: see "The vendored paths". R4: NaN
  results compare by class.

## Rerun on update 6

PLACEHOLDER-RERUN
