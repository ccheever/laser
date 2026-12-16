# Response to the tree audits

Three audits judged this group. The lane root's
[AUDIT.md](../../../../../../AUDIT.md) now holds the third (opus, at
`549c1a09`, VERIFIED WITH GAPS), answered first below. The sections from
F1 on answer the two before it: an earlier AUDIT.md (opus, at
`513a16a27`) and AUDIT-2.md (neon, at `f871cbfb9`), which both returned
REFUTED on the same two wrong results. Each section lists the finding,
what changed, and the check that now covers it. Counts are from the run
recorded in [evidence.json](evidence.json) unless marked otherwise.

## Third audit: AUDIT.md at `549c1a09` (VERIFIED WITH GAPS)

The lane root's AUDIT.md now holds this audit (opus, on compiler
335a4d45). It found no wrong result, two gaps (G1, G2), one observation
(O1) and three accepted mutants of its own (b3, b5, b6). Everything below
was rerun on compiler `3214567e` (COMPILER.md update 7).

### G1. The replay could not see presence bits that K's World discards

**Change.**
- **A presence shadow in the trace replay** (`oracle/trace.lsrk`). After
  each applied edit, the replay repeats the adapter's `splice`
  (`adapter/links.rs`): the six `gc_tree_patch` calls and a
  `gc_tree_links` write each, reading and keeping the presence mask
  beside the five handles. After every edit of the two Rust-recorded
  traces, the shadow must equal K's World row for row, handles and
  presence. `gc_read_parent` must also report presence exactly when a
  parent is there.
- **A K-level vector for each audit mutant** (`oracle/branches.lsrk`):
  - b5, `test_gc_tree_attach_prev`: an attach under a parent with a
    last child returns that child as the new prev with its presence bit.
    A forged all-ones last is present too, and with no last the prev is
    absent.
  - b6, `test_gc_tree_root_forged_previous`: a present previous whose
    bits are all ones is pushed and remembered, with one memo row and one
    charge. An absent previous is not.
  - b3, `test_gc_tree_next_absent_back`: a present front equal to the
    bits of an absent back advances to the given next, as
    `Children::next` compares `Some(front)` with `self.back`. Integrated,
    the two programs agree (the audit's reading), because a forged front
    has no row. The kernel's contract differs, and this vector holds it.
- **The check now repeats the three edits** (`run.py`, `audit_b3`,
  `audit_b5`, `audit_b6`) in its mutant run. Each must fail its test.

**Covering check.** With the audit's exact edits applied to a copy of
the tree, the replay fails:
- b5 fails `test_gc_tree_attach_prev` and both Rust-recorded traces
  (`test_gc_tree_edits_0` and `_1`, through the shadow);
- b6 fails `test_gc_tree_root_forged_previous`;
- b3 fails `test_gc_tree_next_absent_back`.

The unchanged tree passes. The mutant stage of the check refuses all
three.

### G2. The pin comparison was skipped when the pin file was absent

**Change.** `run.py` reads the hash from `laser --version` and requires
it to equal `K_PIN`. It must also equal `LASER_PIN` and
`$KPORT/compiler-pin` wherever those exist. No source is optional for
the binary and `K_PIN`. The comparison runs at the start and again at
the end, so a pin that moves during the run fails it. The receipt lists
the sources it compared (`compiler_sources`).

**Covering check.** With `K_PIN` set to forty zeros, `pins()` raises.
The committed receipt lists all four sources.

### O1. The epoch slot was chosen in the adapter

**Change.** K now makes both choices:
- **Reads.** `gc_read_epoch_slot(alive, index, len)` says whether a live
  entity's slot lies inside the table. The adapter lends that slot or
  nothing, and `gc_read_pose_epoch` reads it.
- **Writes.** `gc_tree_epoch_slot(index, len)` returns the length the
  table must reach (`index+1` when the index is past the end, as
  `Epochs::set` resizes). The adapter resizes and lends the slot to
  `gc_tree_epoch`.

The `api.rs` row and the README say this. Both entries have bypass
witnesses (`breaks::a_teleport_breaks`).

**Covering check.** `test_gc_tree_pending` and `test_gc_tree_epoch_inside`
cover live, dead, past-the-end and `u32::MAX` reads, and growth versus
keeping the length on writes. The trace replay reads every entity's
epoch through the slot. Rung 3, the probe and R9 pass over the new
entries.

### Update 7 (`laser test` reports)

Every `laser test` call in the check (`replay.py`, `run.py`, `mutate.py`)
now reads the JSON report (`--json`, version 2). It requires:
- one entry, the file asked for, `complete`;
- every test `passed` or `failed`, never `not_run` or `invalidated`;
- the failures consistent with the counts;
- exit status 0 and `ok` for a replay, or exactly the seeded mutants
  failing for the mutant file.

Each call names one file, and each file has tests. Native runs get an
hour (`--native-timeout-ms 3600000`). `TREE_NATIVE_TIMEOUT_MS` lowers
that to show that a hanging mutant is refused once its entry is
`invalidated`.

### Merge fallout

- The World group's `dense/ordinary.lsrk` now borrows the shared look
  buffer. Tree's joins add `shared/look_buffer.lsrk` through the core
  `oracle/shared.py` projection, as the world group joins it.
- The published `game/math/shaders/definitions.lsrk` replaced `or` with
  the eager `|` on two lines. The vendored copy is refreshed byte for
  byte, and the run.py assertion that caught it still holds.

### hier.rs: K writes the Links bytes (R10, partial row)

`Links::encode` now calls `gc_tree_encode`. That function writes the
five `Option<Entity>` fields as the derive does: a bool byte, then the
index and the generation, little endian. Presence comes from the mask,
so a forged all-ones handle is written as present.

The derive moved to a private mirror, `LinksWire`, with the same name
and fields. `Links` delegates decode, skip, shape and about to it, so
those still run in Rust (the Cursor plan of the shared data crate). The
row stays partial and names that remainder.

**Covering check.**
- The recorder derives the same mirror on stock Rust and records the
  bytes of every distinct row of the 74 forged scenes: 75 rows (`e`
  lines). K must write the same bytes and nothing past them.
- Every save in Rung 3 and the probe now goes through K.
- The bypass witness is `history::a_save_keeps`.

### Mutation sweep on 3214567e

`oracle/faults.sh` (kmutate, 30 faults per file) swept the K files this
round edited. Each mutated copy ran `python3 oracle/replay.py`. The raw
rows are [oracle/sample5.tsv](oracle/sample5.tsv) (seed 1) and
[oracle/sample6.tsv](oracle/sample6.tsv) (seed 2).

| File | Seed | Seeded | Refused | Timed out | Accepted | Now refused | Same program |
|---|---:|---:|---:|---:|---:|---:|---:|
| api.lsrk | 1 | 30 | 26 | 1 | 3 | 3 | 0 |
| api.lsrk | 2 | 30 | 27 | 0 | 3 | 2 | 1 |
| roots.lsrk | 1 | 30 | 29 | 0 | 1 | 0 | 1 |
| hier.lsrk, mid-layout | 1 | 30 | 25 | 0 | 5 | 5 | 0 |
| hier.lsrk, final | 1 | 30 | 30 | 0 | 0 | 0 | 0 |
| Total | | 150 | 137 | 1 | 12 | 10 | 2 |

- **The faults now refused**, each rebuilt at its exact offset by
  `oracle/exact.py` and run against the replay:
  - `test_gc_tree_link_fields` refuses both line-215 faults.
  - `test_gc_tree_forge_moves` refuses line 232.
  - `test_gc_tree_api_edges` refuses keep-world code 8 and the `or` of
    the two length checks.
  - `test_gc_tree_hier_edges` refuses four:
    - the walk's depth guard;
    - fault bit 20 (`PoseOutlivesTransform`);
    - `done>=2`, both faults.
  - `test_gc_tree_epoch_inside` refuses the epoch slot that grew
    unconditionally. My own slot test had used index 2 of 3, where
    `index+1` equals the length.
- **The timed-out fault** is `field==0 or field==5` → `field!=0 or ...`.
  It sends a sibling edit down the attach branch, and the replay spins.
  With `TREE_NATIVE_TIMEOUT_MS=120000`, all 249 tests of that run were
  `invalidated`, and the report check refused it. The direct
  `test_gc_tree_link_fields` would fail it too, but the hang stops the
  file first.
- **Same program** (`mutation-survivors.tsv`):
  - `roots.lsrk:91` `reverse_equal`: only the payloads of equal keys
    change order, and `gc_tree_sorted` keeps the keys alone.
  - `api.lsrk:186` `i<3` → `i<=3`: with `i==3` the block matches none of
    its cases and falls through.
- **Two hier.lsrk sweeps.** The first ran while `gc_tree_encode` and
  `gc_tree_epoch_slot` sat in the middle of hier.lsrk. They moved the
  sampled line 262, whose text occurs twice, so `mutate.py` could not
  place it. I moved both functions to the end of the file, which
  restores every earlier line number, and swept again on the committed
  layout. Both sweeps' rows are kept. The mid-layout survivors are
  placed by their unique text.

Other K files changed neither text nor existing vectors. Their earlier
results stand, because this round only added vectors and tests, and
that can refuse more faults but never accept one. The check repeats all
88 accepted faults of the five samples that are not the same program,
next to its own 78 targeted edits (166 in all, the audit's b3, b5 and b6
among them). Each must fail a named test.

## F1 (both audits). Wrong `HierWork.checked` under `CollectedByQuery`

**Cause.** Rust collects `store.query::<&Links>().iter()` into a `Vec`.
That iterator has no `size_hint`, so `Vec::from_iter` allocates four
slots for the first row and doubles whenever it is full; the check
charges `rows.capacity() + rows.len()`. K modelled the capacity as `n`,
plus `4-n` only below four, so every non-power-of-two `n >= 5` was
short (n=5: 80 against 83; n=500: 8495 against 8507).

**Change.** `validate.lsrk` charges `pages + n + gc_tree_collected_capacity(n)`;
the new function returns 0 for no rows and otherwise the smaller of
4·2^k that holds `n`.

**Checks.**
- Rung 2, Rust-recorded: `k` vectors give the capacity std gives a
  `Vec<(Entity, [Option<Entity>; 5])>` collected from an iterator with
  no size hint, for 0..70 and each side of 128, 256, 512, 1024 and 4097
  (84 sizes, one test). `q` vectors give Rust's checked charge for a
  root with n-1 children under `CollectedByQuery` and under a plain load
  (14 sizes from 2 to 33). `gc_tree_fan` replays the same rows through
  `gc_tree_check` in both modes and requires the same difference. With
  the old formula restored these fail at n = 5, 6, 7, 9, 15, 17, 31
  and 33 (8 of the 14), and pass at powers of two, as the audit table
  predicts.
- Rung 3: the probe loads a save of 0..40, 63..65, 127..129, 255..257,
  500, 1000 and 1025 rows under `CollectedByQuery`, `ReachedByIndex` and
  plain, and four sizes behind 1, 3 and 5,000 dead entities (more than
  one page). Stock Rust and Rust over K print the same 171 lines.
- The audit's mutation `n<4` to `n<3` no longer has a line to apply to.
  The sweep below seeded two faults in the new capacity function
  (`n==0` to `n!=0`, and the doubling loop's condition to `false`), and the
  replay refused both.

## F2 (both audits). A forged all-ones handle read as `None`

**Cause.** The adapter packed `Option<Entity>` into one u64 with
`u64::MAX` for `None`, and K compared with that sentinel. A forged
`Entity { index: u32::MAX, generation: u32::MAX }` has the same bits.
The load path already kept a separate dead mask, but the live reads
(`parent`, both ends of `children`, `descendants`) did not. The probe
I wrote for this round showed the defect was wider than the three
reads. With an all-ones handle in a row, `set_parent(t, None)` was a
silent no-op (K saw "unchanged parent") where Rust detached, splices
skipped patches that Rust applied (and panicked on, writing to the dead
handle), the tick's root walk stopped early, and `despawn` could unwrap
the sentinel.

**Change.** Absence is no longer encoded in a handle anywhere on the ABI.
`GcChildren`, `GcTreeYield`, `GcTreeVisit`, `GcTreePatch`, `GcTreeLinks`
and `GcTreeHandle` carry a `some` mask, and `gc_world_set_parent`,
`gc_tree_patch`, `gc_tree_links`, `gc_world_children`, `gc_tree_next`,
`gc_tree_next_back`, `gc_world_descendants`, `gc_world_parent` and
`gc_tree_root` take one. `gc_tree_report` and `gc_tree_chain` take the
presence they decide on as a `bool`. The detach patch (field 0) clears
the sibling triple. The attach patch (new field 5) sets parent and
prev and keeps next, as Rust's `attach` does, so a forged `next` on a
root survives an attach. `despawn` unpacks each handle of its order
instead of unwrapping the sentinel. K's own World specialization
(`world.lsrk`, `batch.lsrk`) stores live handles alone, and only there
is presence derived from the sentinel. The adapter's `bits`/`entity`
pair is now `bits`/`some`/`opt`, so K, not the conversion, decides presence.

The same probe exposed a limit that Rust does not have (R12). Breaking a
subtree that reaches a forged descendant of index u32::MAX makes Rust
grow `Epochs::at` to 2^32 entries. The adapter lent the whole vector to
`gc_tree_epoch`, and a u32 slice cannot hold that, so the call panicked
where Rust answered. `gc_tree_epoch` now writes the one slot the owner
lends (`&mut at[i..i+1]`). `gc_read_pose_epoch` reads the slot or an
empty window. `gc_tree_start_over` returns a decision (`clear`, `serial`)
that the owner applies as `Vec::clear`. This also removes the O(high
water) zeroing both audits noted.

**Checks.**
- Rung 2, Rust-recorded (`oracle/forged.rs` → `oracle/forged.lsrk`): 74
  scenes with a forged row on a root, a middle child or a lone entity
  (all 32 field masks for the all-ones handle on the first two, and
  low-index `Entity(0, u32::MAX)` rows). Each vector holds Rust's
  `parent`, two five-step cursor patterns (all `next`, and alternating
  from `next_back`) and up to 12 `descendants` for each of the five
  entities, each with its presence. `gc_tree_replay_forged` drives the K
  functions over the same rows. With the old sentinel semantics restored
  in `gc_tree_next` and `gc_world_parent`, 62 of the 74 fail.
- Rung 3: 1,106 forged-row cases (op 0..13: reads, `pose_now`, a step
  with its poses, work and changed subtrees, save and load, every
  `set_parent` and `set_parent_keep_world` direction, both despawns, and
  `set_parent` to and from the forged handle). Each case also prints the
  reads of all five entities and a following step. Stock Rust and Rust
  over K print identical bytes. 173 lines record a panic on both sides
  (Rust writes to the dead forged entity), and the probe compares those
  as results. 140 cases are left out on both sides: those where stock Rust
  itself allocates 16 GiB (operations 4, 5, 8 and 9 when the forged
  handle is a first child of index u32::MAX). The probe stops if either
  program passes 4 GiB resident.
- The existing cursor vectors (261 on Wasm, `test_gc_tree_cursors`) now
  also check the presence bits K returns.

## F3 (earlier AUDIT.md). The F1 mutation was accepted by the whole check

Answered by F1's vectors: the q vectors refuse any change to the charge
line at rung 2, and the probe refuses it at rung 3. The `kmutate` sweep
below covers the rest of each file.

## F3 (AUDIT-2.md). `check.sh` failed on Python 3.9

`oracle/generate.py` used `zip(..., strict=True)`. It now asserts the
length and zips plainly. No other 3.10 construct is in the oracle.
`check.sh` exports `CARGO_PROFILE_RELEASE_LTO=false` for the Mac
thin-LTO linking failure in WORKAROUNDS R2. I have no Mac to run it on.

## F4 (both audits). Stale `evidence.json`

The committed receipt is regenerated after merging `origin/port/exact3`.
The round was asked to rerun on `91ed8193`. During the round the pin
moved to `335a4d45` (COMPILER.md update 6), whose notes ask for a rerun
under it, so the receipt and every count here are from `335a4d45`. A
complete run on `91ed8193` passed every step: 155/155 replay tests,
the Rust suites and 109 seeded edits refused. Its last assertion then
failed because the pin file changed mid-run. That log is not
committed evidence. `run.py` now also requires the
receipt's compiler to equal `LASER_PIN` when that is set, not only when
`$KPORT/compiler-pin` exists.

## Smaller points

- **Rust still owns a derive (coordinator, R10).** `Links` keeps
  `#[derive(Data)]`, which encodes the relation rows into saves and
  hashes, decodes them in the store's column load, and describes their
  shape. K decodes the same bytes only to validate a load. I have
  lowered `hier.rs` to `partial` and named this remainder in its row.
  Since the third round K writes the bytes (`gc_tree_encode`, above),
  and the row names what remains.
- **Relation runs whose end overflows u32** (both audits, not findings).
  Rust built with `-O` wraps `s..s+l` to an empty range, a debug build
  panics, and K refuses `Invalid "a relation run"`. A load cannot reach
  `relation` with such a run: the store refuses it first
  (`store/src/page.rs:536`, `start.checked_add(rows)`), as the doc
  comment of `relation` says. I left this unchanged.
- **`gc_tree_reset` and `gc_tree_resume` bypasses** return constant zero
  records, so a skipped call is detected only by its missing call
  marker. That is unchanged.
- **Vendored base (R13).** Tree vendors no file of
  `examples/exact3/base/`, and `$KPORT/STALE-BASE.tsv` lists none for
  this directory. `run.py` now asserts both, and that the vendored
  `game/math` files equal the published ones byte for byte.
- **kmutate from any checkout.** `oracle/replay.py` joins the K and
  replays the committed vectors with no Rust tree. `oracle/faults.sh`
  runs kmutate with it on each file. It replaces `fault.py`, which
  needed a check's work directory.

## Mutation sweep (kmutate, second round, on 335a4d45)

`oracle/faults.sh` ran kmutate (seed 1, 30 faults per file, on 335a4d45)
on each implementation file. Each mutated copy was checked with
`python3 oracle/replay.py`, the K replay of the committed Rust vectors
with no Rust tree. A fault that the replay accepted needed a vector or
test that refuses it, or a line saying why the program is the same. The
raw results are [oracle/sample4.tsv](oracle/sample4.tsv).

| File | Seeded | Refused | Timed out | Accepted | Now refused | Same program |
|---|---:|---:|---:|---:|---:|---:|
| validate.lsrk | 30 | 27 | 0 | 3 | 3 | 0 |
| api.lsrk | 30 | 28 | 1 | 1 | 1 | 0 |
| hier.lsrk | 30 | 20 | 0 | 10 | 10 | 0 |
| roots.lsrk | 30 | 25 | 0 | 5 | 4 | 1 |
| copy.lsrk | 30 | 27 | 0 | 3 | 3 | 0 |
| frames.lsrk | 30 | 25 | 0 | 5 | 3 | 2 |
| world.lsrk | 30 | 23 | 0 | 7 | 3 | 4 |
| batch.lsrk | 30 | 19 | 0 | 11 | 9 | 2 |
| error.lsrk | 30 | 29 | 0 | 1 | 0 | 1 |
| index_types.lsrk | 0 | 0 | 0 | 0 | 0 | 0 |
| vendor/game/data/index.lsrk | 30 | 8 | 0 | 22 | 8 | 14 |
| Total | 300 | 231 | 1 | 68 | 44 | 24 |

`index_types.lsrk` holds only declarations, so kmutate found nothing to
seed in it.

The 44 refusals come from what this round added:
- **Rust-recorded load vectors** (`oracle/validation.rs`, two `v` lines):
  - a first child whose row names another parent (Rust: entity 1,
    `NotInItsParentsList`);
  - a sibling list that stops before its declared last child (Rust:
    entity 0, `NotAnEnd`).
- **Relation boundaries** (`private.lsrk`): Rust's `Reader::count`
  refuses only a count above the bytes left. Four bytes of zero
  runs is an empty relation, and one run counted in one byte stops at
  the first short read.
- **Presence in `forge_links`** (`branches.lsrk`): Rust's `update`
  compares `Links` with presence, so a forged all-ones parent over `None`
  is a write even though its bits equal the absent word.
- **The step drivers run end to end** (`stream.lsrk`):
  - restore for each sink with and without the seeded root frame;
  - changed-subtrees feeds;
  - `tick` after the seeded exit;
  - `despawn` of a dead entity;
  - fault bits above 35.
- **The sparse ancestor memo** (`stream.lsrk`): its exact charge for
  two walks (`gd_lookup` and `gd_insert` each cost the nodes visited
  plus one), its seeded variants and a short state block. It also
  checks the AVL shape the charge depends on: seven ascending and
  seven descending keys balance under 4 for 17 comparisons.
- **The World specialization** (`stream.lsrk`):
  - loans too short for reduce, membership and breaks;
  - an unparented row losing a stored pose and matrix;
  - placement with nothing to do;
  - a break whose only root is gone;
  - keep-world under ancestors with no Transform;
  - a posed grandchild under two bare ancestors.

Each of these was shown to refuse its fault. kmutate records a line, not
a column, so `oracle/exact.py` reran kmutate's own selection with the
sweep's seed and rebuilt each accepted fault at its exact offset. The replay passed unchanged (168/168), and
each rebuilt fault failed at least one test. The 24 lines that are the
same program are in [mutation-survivors.tsv](mutation-survivors.tsv),
each with its reason:
- 14 in the vendored data index: 12 in functions the tree never
  reaches, one in a lookup mode it never uses, and one in a free list
  it never fills;
- five whose return value or count no caller reads;
- three identical replacements;
- the order of equal sort keys, which never reaches the keys returned;
- an index bound that the liveness check repeats.

The ordinary check now repeats every accepted fault of the three samples
that is not listed as the same program. `oracle/mutate.py` used to apply
a sample row at its first textual match, so `or` could hit `world`. It
now matches word operators whole and gives the k-th row of a line its
k-th occurrence.

## The check

`RUST_TREE=<rust> ./check.sh` ran from this checkout on compiler
`3214567e` with rustc 1.100.1 on Linux x86-64, in about 15 minutes. It
passed, and [evidence.json](evidence.json) is its receipt. The receipt
names all four compiler sources it compared. I had no macOS arm64
machine to run it on.

- **Rung 1.** `laser verify --lean` and release builds passed for native64
  and wasm32, each with 2,031 approved and 1,585 residual sites. On
  335a4d45 the count was 1,958 approved. It rose with the compiler and
  the shared K, and no count fell.
- **Rung 2.**
  - The replay passed 252/252 tests in all three arms (Native -O3,
    ASan/UBSan, Pilot), read from the JSON report.
  - The replay covers:
    - 261 cursor steps (also on Wasm through Node);
    - 19 saved-load refusals;
    - 10 messages and 31 interpolations;
    - 2 registrations and 3 source checks;
    - 60 edit transitions from two traces, with the presence shadow;
    - 74 forged scenes and 75 Links encodings;
    - 14 query-collected load charges and 84 Vec capacities;
    - the private probe and driver tests.
  - The generated decoder comparisons agreed on 1,000,000 inputs each:
    - rows: 590,363 accepted and 409,637 refused;
    - relations: 413,166 accepted and 586,834 refused.
  - Mutants: 166 seeded edits were refused, each by a named test. That
    covers 88 accepted kmutate faults and 78 targeted edits.
- **Rung 3.** The unmodified Rust tests ran over K, and all passed:
  - 88 hierarchy suite cases with ignored ones included;
  - 887 core tests, with 19 ignored;
  - 147 camera tests.

  The 90 hierarchy case names match the reference. The probe printed
  the same 1,322 lines from stock Rust and from Rust over K, with the same
  hash as on 335a4d45:
  - 45 lines of public reads and loads;
  - 171 of query-collected charges;
  - 1,106 forged-row cases.
- **R9.** Each of the 50 K entries was skipped in turn, and the check
  failed every time. 48 skips changed a result. `gc_tree_reset` and
  `gc_tree_resume` were caught by their missing call markers.

The checks also run from any checkout:
- `check.sh` and the scripts it calls name no lane path.
- The vendored math files equal the published ones.
- `STALE-BASE.tsv` has no row for this directory.
- With no Rust tree, `python3 oracle/replay.py` replays the committed
  vectors.
