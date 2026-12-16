# Audit response: apps/caltrain/data

This answers `AUDIT.md` (round 2, opus, revision `513a16a27`) and
`AUDIT-2.md` (neon, revision `f871cbfb9`). Every check named here runs from
`./check.sh` in this directory unless the line says otherwise. STEER named
compiler `91ed8193`; Update 6 of `COMPILER.md` moved the pin to `335a4d45`
during this round, and the branch merges `origin/port/exact3` at that pin.
The final check ran under `335a4d45` with Rust 1.100.1. Its counts are in
`evidence.json`.

## AUDIT.md

### F2. A Rust-answer adapter passed the whole rung-3 check (R9)

- Cause: `trace.py` counts only direct K tests. `early.tsv` shows that an
  adapter method runs, not that it calls K.
- Change: `oracle/call_probe.py`, `oracle/observe.rs` and `oracle/calls.tsv`.
  - The check compiles a second copy of the adapter in which every
    generated ABI binding logs `K_RETURN <method> <function>` after a
    successful return.
  - `calls.tsv` lists, for every public adapter method that claims K work,
    the K functions it must reach. `call_probe.py` refuses an adapter that
    calls a `k::` function no row requires.
  - The control replays the Rust-derived vectors and runs the unchanged
    Rust unit suite and the caltrain application suite against this copy.
    Every required pair must appear.
  - For `train_progress` and `app_id`, the third column of `calls.tsv` holds
    the auditor's Rust bodies, the original Rust formula and the literal
    id. The check switches each body on in turn. It requires the same
    vectors, so the answers are equal, and it requires the K return to be
    missing. A substitute that goes undetected fails the check with
    `undetected Rust substitute`.
- Covered by: `./check.sh` stage "observed N required adapter K returns and
  caught 2 same-answer substitutions" (`adapter_calls` in `evidence.json`).
  The auditor's seed is also reproduced end to end by applying it to a
  clone and running the unchanged `check.sh` (see "Bypass seeds" below).

### Mutations CM1 to CM8

| id | result now | check |
|---|---|---|
| CM1 `lon<=180.0` → `<` | refused | vector 47 in replay; now also seeded in `oracle/mutations` |
| CM2 drop `f64_round(count)!=count` | refused | vector 56; seeded |
| CM3 `limit=0` → `1` | refused | vector 52; seeded |
| CM4 `j>0` → `j>1` | refused | vector 24; seeded |
| CM5 `>=1380` → `>1380` | equivalent | `mutation-survivors.tsv` `schedule.lsrk 102`: no departure minute equals 1380 |
| CM6 `speed=0.8` → `0.75` | refused | vector 37; seeded |
| CM7 `i==8` → `i==7` | refused | vector 80; seeded |
| CM8 tie `<=` → `<` | equivalent | `mutation-survivors.tsv` `schedule.lsrk 114`: all 48 times per direction checked distinct for all nine offsets |

The seeded list `oracle/mutations` is run by the full check on all three
native arms. Each entry must fail at least one test.

### F3. Vendored copies

- caltrain/data already vendored base 006 and the shared libm.
- Change: `oracle/verify_vendor.py`, run first by `run.py`. It compares
  `vendor/base/<n>` with the newest snapshot under
  `examples/exact3/base/snapshot`, and compares `vendor/libm` and
  `vendor/seam` byte for byte with `base/libm` and `data/seam`. It refuses
  any vendored directory it does not know.
- Covered by: `./check.sh`, first stage.

### NOTE answers

- `constants.rs` still mirrors the Rust `pub const` items `STATIONS`,
  `DAY_START_MS` and `DEFAULT_LOCATION`. No adapter path answers a query
  from them. `calls.tsv` requires `ct_query`, `ct_draw`, `ct_metadata`,
  `ct_distance` and `ct_progress_of` of the methods that compute answers.
- `app_id` keeps a `OnceLock`, filled from `ct_metadata`. The probe requires
  that return under the original tests.

## AUDIT-2.md

### F2. Structural `trace.py` gap

Same fix as AUDIT F2 above.

### F3 and R13. No check of vendored snapshots

Same fix as AUDIT F3 above: `verify_vendor.py`.

### F5. C1 and C2: UTF-8 refusals of `ct_query.src` and `ct_draw.surface`

- Change: `test_reject_invalid_names` in `oracle/test.lsrk` sends a
  truncated two-byte sequence to each, then the valid sequence.
- The auditor's two mutations are in `oracle/mutations`.
- Covered by: three-arm `tests.lsrk`, Wasm and the seeded mutations.

## Every implementation file under kmutate (STEER 2)

`kmutate` ran on all seven implementation files with every condition and
arithmetic fault plus 30 constants, seed 2. The samples are in
`oracle/kmutate`. The first run left survivors in six files. The response
to each survivor is either a Rust-derived vector or K test, or a row in
`mutation-survivors.tsv` that says why the changed program is the same
program.

Added for survivors:

- `oracle/ref.rs`: location shapes (records of one and three fields,
  lists, numbers and strings) for stations, nearest and station, search
  for `""` and `"a"`, progress boards with non-departure entries and a
  draw at progress exactly 0.
- `oracle/test.lsrk`: `test_metadata_capacity`,
  `test_progress_and_draw_refusals` and `test_skip_truncated`.

`python3 oracle/recheck.py oracle/kmutate/*.tsv` reapplies every survivor
to the current source. Its output is `oracle/rechecked.tsv`: every row is
`refused` or `equivalent`.

Counts: 681 sampled changes, 642 refused at once, 39 survived, none timed
out. On recheck 22 are refused and 17 are equivalent. The recheck
ran under 335a4d45.

## Rust still doing work

None found. The adapter decodes K replies into `Value` and holds the
station constant declarations, as above.

## Coverage

All three rows stay `complete` at rung 3. The rung-3 evidence now fails
when an adapter method skips K, including a body that returns the same
answer as K.

## Bypass seeds

`scratch/tools/bypass.sh` in the lane root clones this branch, applies
the auditor's two seeds (`train_progress` replaced by the Rust body,
`app_id` replaced by the literal), and runs the unchanged `check.sh`.
The result is in the lane report.
