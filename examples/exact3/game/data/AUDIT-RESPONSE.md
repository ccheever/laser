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

The audit sampled mutations by hand. kmutate was then run on each of
the 14 implementation files that hold logic (types.lsrk and the
generated escape table have no mutable logic): `--max 40 --seed 7`.
The run command was `oracle/fault.py`. It joins the mutated copy with
the private tests and the committed Rust answers and runs every test
that can reach the change, on all three native arms.

- 560 mutants: 435 refused, 2 hung (detected by timeout) and
  123 survived. Per-file counts are in
  `oracle/mutation-sample-7.tsv`.
- 88 of the 123 survivors are now refused by a new vector or K test.
  The new K tests are `tests/km_*.lsrk` (test names
  `test_gd_km_*`). The new vector families or cases are `sipword`,
  `evolution`, `pathname`, the extra `spans`, `view` and `convert`
  cases, and the probe's enum cases.
- 32 are equivalent. Each has one line in `mutation-survivors.tsv`
  saying why the changed program is the same program, at its current
  line number.
- 2 sat on lines that the evolution fix rewrote (`gd_retired` is now
  keyed by node). Fresh and/or/true/false mutants of the new lines in
  slots.lsrk and convert.lsrk are all refused.
- 1 (convert.lsrk:220, `frames.at(f+2)==0` to `false`) makes the
  conversion walker loop forever where Rust refuses a standalone
  variant descriptor. It is detected by timeout, not survived.
- The files edited after that sample (slots.lsrk, convert.lsrk,
  view.lsrk) were swept again: seed 11 for all three and seed 13 for
  convert.lsrk, 30 mutants each, plus hand-written mutants of every
  new function (`gd_plan_order`, `gd_unmark`, the rollback). Every
  survivor is now refused or listed as equivalent. Counts are in
  `oracle/mutation-resweep.tsv`. These runs found the defects
  numbered 5 to 7 below.
- Every refused survivor whose line is unique was added to
  `oracle/regressions.json` (199 pairs, including the audit's and the
  earlier lane's). The check's mutation stage applies each pair and
  requires a `test_gd_` failure. A compiler rejection does not count.
  Two pairs that first failed that rule were repaired. One used a
  wrong deletion form, which now applies correctly and is refused.
  The other was refused only by a full-replay vector, and the new K
  test `test_gd_km_schema_short_id` now refuses it.

## Defects the new vectors found

The new generated vectors found real differences from Rust. These
are wrong answers in rows marked partial, reached through the overlay
(`Shape::evolved`) or through the direct ABI (`convert`). Each one
failed as a vector first and was then fixed in K.

1. `gd_evolved` named the wrong owner for `Reshaped{ty}` under an
   Option, Seq or Array. Rust names the nearest enclosing record or
   variant, and K now walks up to it.
2. `gd_evolved` reported a plan refusal after a later field error.
   Rust records plans in post-order and stops at the first error. K
   now reports where it stopped (`reads`), and the new
   `gd_plan_order` lists the record and variant nodes that close
   before that point, innermost first. The overlay records plans in
   that order.
3. Retired tags were scoped by type id. Rust reads each record's own
   `retired` list, so a tag retired on one declaration of an id is
   not retired on another declaration of the same id. The retired
   pairs are now (current node offset, tag) in both `gd_evolved` and
   `gd_convert`.
4. `gd_convert` left partial output and placements after an error
   inside a reordered record. Rust leaves both unchanged. K now rolls
   back to the outermost reordered frame's saved counts.

`evolution` (512 generated old and new shape pairs with retired
tags, planned flags and per-record plans) and the conversion cases
pin all four.

Mutation work on the changed files then found three more:

5. `gd_path_names` stopped unwrapping Options after 65 levels. Rust
   has no bound.
6. `gd_convert` disagreed with Rust in every mode on a declaration
   held in memory that repeats a field tag. Wire decoding refuses
   such a declaration, but a caller can build one. In Locate and
   Filled modes K classified and reordered fields, which Rust's
   `locate` never does. In Write mode K let the last duplicate supply
   the field, where Rust uses the first. It also copied an
   unconverted span for the second current field, where Rust refuses
   with `MissingField`. A new `dupconvert` family (12 vectors) carries
   these declarations as decoded nodes with tag patches.
7. Fix 4 above was too broad. It also rolled back the output when a
   current field's default was missing while a reordered record was
   being written out. Rust keeps the parts it already wrote in that
   case. Only a failure while converting the parts rolls back now. A
   vector with an added field that has no default pins it.

## The check itself

- `check.sh` takes every tool and tree from the environment. It names
  no lane path, and neither does any script it calls. It runs from a
  clean clone.
- Generated K is committed. `escape.lsrk` is generated from the
  pinned toolchain, and the check regenerates it and compares the
  bytes. `oracle/golden.txt` holds the committed Rust answers, from
  which `replay.py` writes the replay pages.
  `(unset RUST_TREE && ./check.sh build)` builds native and wasm32 K
  with no Rust tree present.
- R9: the bypass and spoil controls. R10: the crate and adapter use
  no serde, threads, sockets or files. R11: the differential runs a
  seeded million-case generated grammar through schema decoding,
  reading, text, spans, headers, value decoding, skip, conversion and
  diagnostics. R12: see F4. R13: see "The vendored paths". R4: NaN
  results compare by class.

## Rerun on update 6

The whole check was rerun on 335a4d45 (macOS arm64, rustc 1.100.1,
Exact3 fa6a2bcc) and passed. evidence.json in this directory is that
run's output. The counts are:

| Quantity | Audit (91ed8193) | Now (335a4d45) |
|---|---:|---:|
| stock `cargo test -p exact-game-data` | 55 | 55 |
| Rust vectors / families | 5,543 / 38 | 6,195 / 43 |
| K tests, native three arms and wasm32 | 110 | 175 |
| Lean approved / sites, each target | 951 / 1,841 | 948 / 1,893 |
| differential tests / generated cases | 27 / 1,000,000 | 27 / 1,000,000 |
| mutants refused by the check | 110 | 281 |
| rung 3: data / dependent / bypass / spoil | 55 / 88 / 54 / none | 55 / 88 / 56 / 56 |
| wide (2^32) cases equal | none | 15 |

The vector sha256 is `fe47c82d7bc0d3a59ecd87ef8eb558ada5ada1f3f1eb0dc337dd0da59afe85aa`.

The final full check of this pass (2763c5cf7) ran on the pinned binary
3214567e (update 7) and passed with the same crate counts in every row
above. Its vectors.txt also holds the shared families, so its sha256 is
`cbdf66f944524f10cbf5b8897a40749d1f72334d63ce0a16c0e3f69a3272870c`.
evidence.json is that run's output, and adds a `shared` key for the
modules other crates vendor.
I did not run the check on Linux. The audit's Linux rerun was of the
earlier revision.

After the audit work, `Shape::path_names` moved into the overlay. Its
K version first gained an unbounded Option unwrap: it had stopped
after 65 levels, while in-memory declarations may be deeper
(`test_gd_km_path_deep_options` fails on the old bound). The probe
prints names along six paths, including through 70 nested Options, on
both builds. `gd_path_names` is in `required.txt`, so the bypass and
spoil controls cover it.

Coverage is unchanged in scope. 2 complete source rows and 8 replayed
test rows, 1,509 lines, are at rung 3. 8 partial rows, 4,256 lines,
are at rung 2, each with its remainder named. The codec, slots and
migration rows now state the 4 GiB limit.
