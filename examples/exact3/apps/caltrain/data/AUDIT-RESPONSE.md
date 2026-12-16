# Audit response: apps/caltrain/data

## Round 3: `AUDIT.md` of 2026-12-16 (opus, revision `03cc742837`)

The branch merges `origin/port/exact3` at `03cc742837`, which carries
compiler update 7. Every check below ran under `3214567e` with Rust
1.100.1. The counts are in `evidence.json`. `STALE-BASE.tsv` lists no
file of this directory: its `apps/caltrain` rows belong to the parent
crate.

### F1. `check.sh` failed from clean at the integration revision

- Cause: `vendor/seam` held 29 copies of `examples/exact3/data/seam`.
  The shared seam changed in `2a0e64f355`, so the byte comparison in
  `verify_vendor.py` failed. Nothing reads `vendor/seam`: no file in
  `order` names it, and nothing else builds it. The Rust seam crate is
  linked from the Rust tree.
- Change: `vendor/seam` is deleted, and `verify_vendor.py` no longer
  accepts a `seam` or `plan` directory. The vendored base and libm files
  are compared by content with the newest snapshot (`007`) and with
  `base/libm`, as before.
- Covered by: `./check.sh` passes from a clean clone of this branch at the
  integration revision (lane report, "Clean clone").

### F2. A Rust answer for one `query` source passed the check (R9)

- Cause: the probe recorded a K return once per (method, function) pair
  over the whole run. Since `query` reached `ct_query` for other sources,
  a `nextTrains` branch answered in Rust went unseen.
- Change, in `oracle/observe.rs`, `oracle/call_probe.py` and
  `oracle/calls.tsv` (byte-identical in the four app crates):
  1. Every invocation of an adapter entry opens a frame. A K return
     marks the open frames whose `calls.tsv` row names that K function.
     A frame that closes unmarked prints `K_MISSING <entry> <branch>`.
     The control (the Rust-derived vectors through the adapter, the
     adapter's unit suite and the caltrain application suite) must print
     none. A branch answered without K therefore fails the check on the
     first input that reaches it.
  2. Every entry now has a Rust substitute in `calls.tsv`, seven of
     seven. The substitute is the original crate, compiled as
     `rust_original` from the same portable source the vectors come from.
     With each substitute on, the vectors must stay equal and every
     invocation must be reported missing. `query` is labelled by source
     and `draw_2d` by surface, so the evidence lists each branch caught.
  3. Each entry, and each labelled branch, is run again with every K
     return inside it replaced by another answer K gave in the same run
     that fits the call's lent room. How the adapter reacts must equal
     the entry's row in the committed `oracle/dependence.tsv`. The table
     is a ratchet: an adapter that calls K and then returns another
     answer stops reacting, so its class changes and the check fails.
     The classes are listed in the README ("Adapter calls (R9)").
- `ref.rs` now draws half of the map boards through `Caltrain::draw_2d`,
  so its `map` branch is probed like `map::draw`.
- `ref.rs` also prints two `#adapter` lines after the map draws: the
  answer for the unknown surfaces `other` and `plot`, without a panic.
  The K replay skips such lines; the adapter run compares them. The
  earlier `ct_othercase` line panicked on any other answer, so it could
  not show one.
- `app_id` asks K on every call and keeps the first answer for the
  `&self` borrow. A later answer that differs is refused.
- Covered by: `./check.sh` stage "observed 7 required adapter K returns in
  7748 invocations ... refused 18 of 18 entries and branches ..., 16 by
  another answer from K, as oracle/dependence.tsv records"
  (`adapter_calls` in `evidence.json`):
  - All 7,748 invocations were answered by K.
  - Substitutes were caught on every invocation of all seven entries. For
    `query` that covers all eight branches (`board`, `defaultLocation`,
    `nearest`, `nextTrains`, `search`, `station`, `stations`, unknown
    source). For `draw_2d` it covers `map` and two unknown surfaces.
  - `swap:answer` for 16 entries and branches: another K answer changed
    the vectors.
  - `app_id` (`constant;alter:answer`) and `canvas_surfaces`
    (`constant;alter:panic`) have one K answer each, as their Rust
    originals return one literal. No swap can change them. Altered bytes
    show that the adapter reads K's bytes. They cannot show that it
    returns them. These two are the weak entries.
- Bypass seeds, applied to clones of this branch and run through the
  unchanged `check.sh` (`scratch/tools/bypass2.sh`; results in the lane
  report):
  - `nextTrains` answered by the original Rust without K (the auditor's
    seed);
  - `nextTrains` answered after K was called and decoded;
  - `train_progress` returning the Rust formula after calling K;
  - an unknown `draw_2d` surface answered with Rust's error after
    calling K.

### Rows

All three rows stay `complete` at rung 3. The adapter converts between
the seam's `Value` and K's wire bytes and replays K's canvas commands on
the host context. Every answer comes from K at run time.

### Mutation sweep

No K file, K test or replayed vector changed in this round. The only
vector lines added are the two `#adapter` lines, which the K replay
skips. The seven samples are kept with the compilers they ran under:
sampled under `91ed8193`, every survivor rechecked under `335a4d45`.
`oracle/kmutate/inputs.tsv` records the SHA-256 of what each sample's
replay read: the K file, the joined files, the vendored files,
`test.lsrk`, `edges.lsrk`, the vector lines the replay runs, and
`replay.py`. The check fails if any of these changes before the file is
swept again. The hashes were renewed in this round after checking that
every row matched its inputs at the previous commit: since then
`replay.py` gained only the filter for `#` lines.

## Earlier rounds

What follows answered the round-2 `AUDIT.md` (opus, revision
`513a16a27`) and `AUDIT-2.md` (neon, revision `f871cbfb9`), under compiler
`335a4d45`. Where it names `vendor/seam` or a per-method probe, the round-3
changes above replace it.

## Round 2: AUDIT.md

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

## Round 2: AUDIT-2.md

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
