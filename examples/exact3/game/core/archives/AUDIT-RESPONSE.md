# Response to the round 2 audit (AUDIT.md, verdict VERIFIED WITH GAPS)

Each finding, what changed, and the check that now covers it. Counts are
from the clean `check.sh` run recorded in `evidence.json` (compiler
`K_PIN` and `laser_sha256` are in that file).

## F1. `check.sh` exited 1 and `evidence.json` was stale

- Change: `oracle/evidence.py` accepts `partial` rows (status and rung are
  still validated per row and recorded under `rungs.1.statuses`). The rows
  themselves were then corrected (see "Coverage" below).
- Covering check: `check.sh` exits 0 from a clean clone and writes
  `evidence.json`, which is committed from that run. Every count in it is
  read from a log of the run (R12): replay totals, generated cases,
  corpus cases, recorded writes, mutation and skip refusals, cargo test
  totals and matched traces.

## F2. Four non-equivalent K mutations passed

| ID | Mutation | Change | Refused by |
|---|---|---|---|
| M2 | `tracker.lsrk` saturating generation to `+1` | `test_gc_archives_generation_cap` begins a commit from generation `u64::MAX` and requires `u64::MAX` | `mutate.py` fault `generation_cap` |
| M3 | `format.lsrk` `least=10` to `11` | `test_gc_archives_min_columns` (a root whose resource count sits at the 10-byte minimum) and the corpus base `GC_AR_CORPUS_RES` | `mutate.py` fault `min_columns` |
| M7 | `frozen.lsrk` first content error wins | corpus base `GC_AR_CORPUS_SX` (two content sections with bytes, Rust answers id 5) | `mutate.py` fault `corpus` |
| M8 | `names.lsrk` `c<=102` to `c<=103` | `test_gc_archives_name_digits` (names with `g`, uppercase and every digit boundary) | `mutate.py` fault `name_digits` |

Beyond the four samples, `kmutate` ran once per implementation file
(eleven files, 2,777 faults, see "Exhaustive mutation" below).

## F3. Five adapter skips passed (R9)

- Change: `oracle/providers.py` drives a provider scenario under a skip of
  every archives entry the host calls that `oracle/controls.py` does not
  already cover, including `attempt`, `tail_slot`, `sparse`, `dirty` and
  `reclaimed`. The scenario has a wide incompressible column over 640
  entities (so the sparse test chooses), a resealed root whose span is
  hash-valid but unassemblable (fallback), a rename fault and reopen
  (recovery) and a drop fault (debt). Entries only the crate's own unit
  test calls (`delta`, `push`, `hash`, `merge`, `read_span`) are skipped
  under that test.
- Covering check: `controls.log` (49 entries) and `providers.log` (31
  entries) each end in `refused`; `evidence.py` requires that every line
  does. 80 of the 97 exported entries are seeded. The 17 not seeded are
  called by no adapter file (grep count 0): `contains`, `seal`, `select`
  and `transformed` are reached only from other K, and `gc_chance_id`,
  `gc_clock_draw`, `gc_draw`, `gc_entity_words`, `gc_lz_candidate`,
  `gc_lz_compress`, `gc_lz_decompress`, `gc_name_words`,
  `gc_roll_key_words_u64`, `gc_saves_fits`, `gc_saves_head`,
  `gc_section_append` and `gc_section_capacity` belong to the lead's
  shared join.

## F4. A dropped queue reset hung the controls driver

- Change: `oracle/limit.py` runs every driver under a time limit and fails
  instead of hanging: `generated` (1800 s), both `controls` runs (600 s),
  each skip (60 s, a hang counts as a refusal and is printed as
  `hung-60s refused`), `providers`, `writes`, `prefix`, `corpus`,
  `corpus_run`, `writes_run`, `record`, `regressions`, the mutation
  replays and the two `cargo test` packages (3600 s).
- Covering check: `mutate.py` fault `queue_rules` (M5) is refused by
  `test_gc_archives_queue_rules`; `finish`, `next` and `shutdown` skips are
  refused by the limit.

## F5. Quadratic tally (disclosed, not a finding)

- Change: `gc_archives_totals` heap-sorts the attempt pairs and then tallies
  adjacent keys (`format.lsrk`), with no quadratic pass left.
- Covering check: `oracle/regressions.rs` `scaling()` takes the best of
  five opens at 2,000 and 64,000 distinct attempts and fails above a
  ratio of 400. Stock Rust gives about 32 and the K-backed build 61 to 75
  alone and 121 with three copies running beside it; the quadratic tally
  would grow about 1,000 times (32 squared) over that range. (A first bound of 60 over
  2,000 to 20,000 failed the clean check at 70.7 while cargo tests ran in
  parallel, so the range was widened.)
  `test_gc_archives_heap_order` checks the output order for every count
  from 1 to 40 in four key patterns, and `test_gc_archives_attempt_order`
  checks ties and the `u64` extremes.

## Prior-round findings

| Finding | State |
|---|---|
| Unsorted prior spans gave a wrong commit | Fixed in round 2 (`gc_archives_order`); `regressions.rs` `unsorted()` and the `radix`, `unsorted`, `equal_start` faults |
| Generation check unguarded | `saturation` faults |
| `least=13` unguarded | `min_columns` fault and the `GC_AR_CORPUS_COLS` base |

## Exhaustive mutation (STEER item 2)

`kmutate FILE.lsrk` was run once for each of the eleven implementation
files with the sweep command (`oracle/mutant.sh` with `ARCHIVE_SWEEP=1`:
every three-arm test, the whole Rust-labelled corpus and the recorded
writes, natively in one executable). Of 2,777 seeded faults, 2,474 were
refused at first. The 303 survivors were rechecked as vectors were added
(213, 134, then the final recheck). Vectors added for them:

- Corpus (`oracle/corpus.rs`, labelled by unmodified Rust, replayed by
  `oracle/corpus_tests.lsrk`): `GC_AR_CORPUS_MANY` (ten attempts out of
  order, a 1 KiB compressible resource and a unit resource), `S3D` and
  `S3U` (three capabilities, a duplicate third and all distinct),
  `EMPTY` (the last Present resource stored as no bytes), `GENS` and
  `ALIVE` at 60 entries (past the 32-byte entry minimum), every
  truncation of every save, and a driver that counts a short loan at the
  largest size as a mismatch, since Rust never answers "full".
- Recorded writes (`oracle/writes.rs`, `writes.py`, `writes_tests.lsrk`):
  the K-backed host records each small-section and root write whose bytes
  the store received, with puts equal to the unmodified Rust's; K redoes
  each from its inputs. Seven resources against two columns put an
  unchanged resource past the column count.
- Boundary tests (`oracle/boundaries.lsrk`) for host codes, read order,
  extra order, compaction ties, queue reuse, adopted columns, tag room,
  merge edges, run overflow, capture layout, page room, order keys,
  splice room and heap order.
- Provider-level faults (`oracle/regmut.py`, in the check): six faults in
  `format.lsrk` that change which store reads a provider makes, whether a
  root opens, or whether a short live loan is reported. These are a
  16-byte delta header accepted (`<=16` and `<17`), resource tags past 2
  accepted (`or` made `and`, the bound moved to 3, the guard removed) and
  the live-loan check removed. Each is linked into its own K-backed crate
  and changes the output of `oracle/regressions.rs` (`header_only()`,
  `resource_tags()`, `scaling()`), where unmodified K and Rust agree.

Final totals, per file in `oracle/kmutate.tsv`: 2,777 seeded, 2,663
refused (2,657 by the sweep command, 6 by `regmut.py`) and 114 accepted.
Each of the 114 is listed in `mutation-survivors.tsv` (file, line,
column, change) with the reason the changed program gives the host the
same answers. Most are guards that a later check repeats, initial values
that are overwritten before use, and ties whose results are summed. Some
rely on the host contract, for example the adapter lending at least 256
index words, or the tape coming from the expansion of the same root.
`oracle/kmutate.sh` reruns the exhaustive search.

## Rules R9 to R13

- R9: see F3. A skip that the drivers do not detect fails the check.
- R10: no serde derive, socket, file or clock call in the adapter. Rust
  keeps Store calls, buffers, the worker thread and its Mutex and Condvar,
  typed component encoders and Sim calls; each row's note says so.
- R11: `oracle/generated.rs` compares K and Rust on 1,000,000 generated
  inputs for each of `compact_save`, `assemble_autosave`,
  `AutosaveTracker::open` and `AutosaveTracker::new`, results and
  refusals and their texts, with the store read log, seeded, and prints
  the first differing case.
- R12: refusals, error texts and limits are compared. No count in
  `evidence.py` is a literal; the one asserted total, the corpus base
  count, names the bases the corpus prints.
- R13: `STALE-BASE.tsv` names no file under `game/core`, and `archives/`
  vendors no copy of `base`. The lead's join brings in older copies of
  `vendor/game/data/text.lsrk` and `digest.lsrk`; the archives K reaches
  their `gd_utf8` through the codec's capability-name reads. That is
  recorded for the lead in `NOTES.md`; this lane does not edit the lead's
  files.

## Coverage

All four source rows are `complete` at rung 3 and both test rows
`replayed` at rung 3. `autosave.rs` and `format.rs` had been lowered to
`partial/2` for the unsorted-span, generation, tally and minimum-count
findings; each is now fixed and refused as listed above. Each row names
what the host keeps.

## Compiler

The committed `evidence.json` is from the clean check on compiler update 6
(`K_PIN` 335a4d45, `laser_sha256` 3e9bb2f9...). `origin/port/exact3`, which
holds 335a4d45, is merged (merge commit after 413ccdf2). The check was then
rerun from a `git archive` of the merged HEAD under a path containing a
space. It exited 0 and wrote an `evidence.json` byte-identical to the
committed one. Lean approves 745 checks with 658 residual on both native64
and wasm32. Update 6 adds no source change this lane needs. Archives
declares no record twice and concatenates no sources to share a type, and
every source row is already `complete`, so nothing was rewritten.

The exhaustive `kmutate` sweep (`oracle/kmutate.tsv`) ran under update 5
(91ed8193). No implementation `.lsrk` file has changed since commit
25a7cf07, which predates the sweep. Update 6 keeps a sweep result for
unchanged files, so it was not repeated. Under 335a4d45 the check
measures two things again. The vectors and tests added for survivors pass
on unmodified K, and the 45 `mutate.py` faults and 6 `regmut.py` faults
are refused. The other 2,612 sweep refusals were not measured again under
this compiler.
