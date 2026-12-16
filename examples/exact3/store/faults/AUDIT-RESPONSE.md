# Response to the audits of store/faults

Round 1 (`95645d51d`) and round 2 (neon, judged `aa1a78cb3`; `AUDIT.md`).
Each finding, what changed, and the stage of `check.sh` that now holds it.
Counts are from the run recorded in `evidence.json`: one `./check.sh`, every
stage exit 0, 85 minutes, under compiler `3214567e` (the lane's pin; it
descends from update 5, `91ed8193`).

The round-2 report judged a revision that predates this crate's first
response. The coordinator asked which findings the current tree already
fixed. Each finding was checked against the tree as it is now:

| Finding | State at `aa1a78cb3` | Fixed in | Check that holds it |
|---|---|---|---|
| 5 adapter panics (masks(32+), bound > u32::MAX) | open | `527a115f7` (already fixed when the report arrived) | `oracle/limits_rust.sh`, `oracle/masks.sh`, adapter `limits.rs` |
| 6 check.sh fails without `release/deps` | open | `527a115f7` (already fixed) | the whole `check.sh` |
| 7 stale `evidence.json` | open | `527a115f7` (already fixed); rewritten by this run | `oracle/evidence.py` |
| 9 R1-1 `crash.lsrk:39`, R1-2 `paths.lsrk:92` | accepted | `527a115f7` (already fixed) | `oracle/driver.tsv`, `oracle/audit-mutations.tsv` |
| 9 NEW-3 `components.lsrk:95` | accepted | `89ab60096` | `driver_tests.lsrk` `test_sf_suffix_four_byte_scalar`; audit row |
| 9 NEW-4 `disk.lsrk:2` (SF_FULL) | accepted | `89ab60096` | `oracle/limits.lsrk`, `limits.rs` `k_file_limit_matches_rust`; audit row |
| 11 R9: Rust fallback passed the adapter suite | open | `89ab60096` (stage), run in this round | `oracle/adapter/r9.sh` |
| 12 stale vendored base 002 | open | `527a115f7` (already fixed: 006) | `../../base/refresh.py vendor/base/006`, `oracle/base_case.sh` |
| Rust compared prefixes with rows (`prefix.rs`) | not a finding; the report lists it among what Rust holds | this round | `driver_tests.lsrk` `test_sf_checkpoint`; audit rows |

## 5. masks(32+) and states with a bound over u32::MAX panicked

`sf_masks` takes the sector count as u64 and computes what release Rust
computes. The shift `1 << sectors` wraps its amount to `sectors & 31`, and
the loop runs over at most 32 sectors, which yields the same masks for
every count. `sf_snapshot` and the crash search take `bound` and `samples`
as u64; the adapter passes them unnarrowed.

The `should_panic` tests are gone. `oracle/adapter/limits.rs` holds Rust's
answers, and `oracle/limits_rust.sh` compiles the same tests against the
original crate first, so the expected values are Rust's. They cover:

- `masks(32)`, `masks(33)`, 34 to 256, and `masks(2^32+1) == masks(33)`;
- `states` with bounds u32::MAX, 2^32 and usize::MAX;
- the flipped crash;
- the 16 MiB file limit;
- malformed resolve paths and the disk edges.

In this run: 6 limit tests matched the original Rust (`limits_rust.sh`, about
82 s), and 45 mask families matched (`masks.sh`).

## 6. check.sh did not run from a clean clone

cargo 1.100.1 writes no `release/deps`. `oracle/linkargs.py` reads cargo's
`--message-format=json` output and writes the `-L` and `--extern` arguments
for the rlibs cargo reported (WORKAROUNDS R1). No script names a lane or an
absolute path. Tools and trees come from these variables:

- `LASER` and `LASER_LEAN_CHECK`;
- `RUST_TREE` (or `EXACT3_BASE`);
- `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`.

Generated K is committed. `oracle/regression.py` builds the joined K and
replays the committed vectors with no Rust tree present.

## 7. The committed evidence described another tree

`oracle/evidence.py` writes `evidence.json` in the crate directory. It
records:

- the compiler commit, and `rustc --version` and `cargo --version` as they
  ran;
- the Exact3 pin and the host;
- every stage's command, status and counts.

The committed file is the one this round's run wrote.

## 9. Path, suffix and file-size faults passed every stage

- R1-1 and R1-2: rows of `oracle/driver.tsv`, seeded into the driver test
  build. `test_sf_resolve_and_anchors` and the Rust-checked
  `k_resolve_trailing_comma_and_anchor_order` refuse them.
- NEW-3: `test_sf_suffix_four_byte_scalar` projects a four-byte scalar and
  one cut short.
- NEW-4: `oracle/limits.lsrk` writes the last byte under 16 MiB and is
  refused one byte more, as `k_file_limit_matches_rust` shows Rust does.

All four are rows of `oracle/audit-mutations.tsv`, which `oracle/mutants.py`
seeds one at a time into a copy of the K; `oracle/regression.py` must
refuse each.

### kmutate on every implementation file

`kmutate FILE.lsrk --root . --run 'python3 oracle/regression.py'` ran once
for each of the 17 implementation files. It seeds 40 faults per file, or
every fault where a file has fewer. `regression.py` replays these with no
Rust tree:

- the committed Rust disk traces (`oracle/disk.bin.gz`);
- the native cut streams (`oracle/cuts.bin.gz`, recorded from the original
  `NativeCut` by `oracle/cuts.rs`);
- the K tests and the committed vectors.

601 faults over the 17 implementation files (`types.lsrk` has none and
`utf8.lsrk` one); 155 survived the vectors of the time:

| File | Faults | Survived | Now refused (audit rows) | Same program (survivor lines) |
|---|---:|---:|---:|---:|
| components | 40 | 9 | 6 | 4 |
| crash | 40 | 6 | 5 | 2 |
| disk | 40 | 7 | 4 | 4 |
| driver | 40 | 16 | 9 | 8 |
| explorer | 40 | 8 | 11 | 1 |
| generated | 40 | 4 | 4 | 0 |
| images | 40 | 11 | 6 | 5 |
| masks | 40 | 4 | 2 | 2 |
| names | 40 | 6 | 4 | 2 |
| native | 40 | 9 | 3 | 6 |
| paths | 40 | 2 | 1 | 2 |
| snapshot | 40 | 13 | 12 | 1 |
| subject | 40 | 12 | 11 | 1 |
| traversal | 40 | 22 | 22 | 0 |
| view | 40 | 26 | 28 | 0 |

A file's rows can outnumber its survivors: a row holds each mutant of a
survivor's line that kmutate could have made (both sides of an `or`, both
constant replacements), and the rows of R1 and NEW sit beside them.

Each survivor got a vector or test, or a line in `mutation-survivors.tsv`:

- **Component and name spellings** (`components.lsrk` and `names.lsrk`).
  `oracle/cuts.rs` `spellings` records Rust's images for paths with
  trailing, doubled and `.` separators, `..` components, two-byte names
  that begin with `.`, the root, a rename onto the root, and renames of
  pending entries.
- **Native steps** (`native.lsrk` and `images.lsrk`). `more_cuts` records
  claims, reads and existence checks; a write that does not start a unit
  and one over eight sectors; a file grown by truncate over a previous
  owner's bytes; and a rename of a stable file.
- **Transports** (`snapshot.lsrk`, `generated.lsrk`, `images.lsrk`,
  `explorer.lsrk`, `masks.lsrk`). `driver_tests.lsrk` and
  `masks_tests.lsrk` refuse cut and malformed records, an unknown kind,
  ops past the u32 range less a unit, ops on a missing file and too-small
  outputs (left as they were). They accept exact-size destinations, and
  refuse a generated count above Rust's u16 and too few counters.
- **Crash::flipped** (mode 2). This mode had no vector. `test_sf_flipped`
  and the Rust-checked `k_flipped_matches_rust` cover a flipped base with
  its pending op kept, plus a missing file, an offset past the end and
  bit 8.
- **Explore steps** (`traversal.lsrk`, `view.lsrk`, `driver.lsrk`,
  `explorer.lsrk`, `subject.lsrk`). `oracle/adapter/visit.rs` logs every
  `sf_advance` call of the adapter's explore and replay runs while the
  original Rust tests check their results. `oracle/advance.bin.gz` keeps
  96 transcripts (549,036 calls) and `oracle/advance_replay.rs` replays
  them. `oracle/explore_extra.rs` adds 13 scripts whose step is invalid
  where it stands; Rust answers Input at `{index}/before`.
  `test_sf_invalid_step_and_repaired_image` pins the stop for a repaired
  image that does not reopen (Rust `explorer.rs:249`). No subject whose
  opens depend only on file contents can reach that stop: each image cut
  during repair is also an image of the refusal attempt at the same call,
  and the explorer checks that one first. `test_sf_view_matches_drive`
  compares the `sf_view` fast path with `sf_drive` on 40,000 generated
  request streams.
- **Equivalent or capacity-only lines.** These are in
  `mutation-survivors.tsv`, each with its reason. A capacity branch is
  marked "Not the same program": it fails only at the arena limit, which
  `coverage.csv` names for crash.rs.

Every fault a vector now refuses is a row of `oracle/audit-mutations.tsv`
(128 rows). Each check reruns all of them. A run of that stage before this
one accepted a row: `crash.lsrk` `if paths.at(i)==0: return 1` made
`if false`. The only NUL path in the tests ended in the NUL, so the split
left an empty history, which is refused anyway. The path `0:1\u{0}0:1`,
refused by Rust (`limits.rs`) and by K (`test_sf_resolve_malformed`), now
refuses it. Four faults whose
own line is not unique (two `generated.lsrk` `if publish:` and the
`traversal.lsrk` `level==3` branch, both ways) are `escaped` rows that
spell the following line with `\n` and `\t`.

## 11. R9: the adapter suite passed with Rust answering

`oracle/adapter/r9.sh` routes each of eight K entry points in turn to a
guard that returns the original Rust answer instead of calling K. The
entries are `sf_driver`, `sf_snapshot`, `sf_masks`, `sf_cut`,
`sf_generated`, `sf_advance`, `sf_finding` and `sf_replay`. For each, it
builds that library and runs the adapter tests of `exact-store-faults`
and `exact-store-reader`. The stage requires every route to fail; a
timeout counts as a failure.

In this run: `8 skipped K routes refused by the integrated tests`.

## 12. Stale vendored base

`vendor/base/006/text.lsrk` replaced 002. `check.sh` first runs
`../../base/refresh.py vendor/base/006`, which fails when the vendored copy
differs from the newest snapshot. `oracle/base_case.sh` compares every
exported scalar function, `base_case` included, with rustc's case mapping
over all scalars.

## Rust work in the adapter

The report lists what Rust still holds in the faults adapter. The prefix
equality it names (`p == rows` in `prefix.rs`) was a decision that
explorer.rs makes. It is now K's:

- the adapter encodes each retained prefix and the rows read;
- `sf_prefix` compares them and selects the prefix under the flush floor,
  as Rust's `rposition` and `rfind` do.

The encoding is injective, so equal bytes mean equal rows.
`test_sf_checkpoint` covers matches, a flush at the end itself, longer
and different rows, and cut encodings.

The rest stays in Rust, and none of it is a decision a row claims:

- Rust keeps the request bytes it replays;
- it holds the caller's `Subject` objects;
- it holds host refusal strings.

## What is still open

- **History memory** (`crash.rs`, partial in `coverage.csv`). K keeps the
  path of every attempted crash history, where Rust keeps one per distinct
  image, and counts histories in u32. A search of tens of millions of
  histories exhausts an arena where Rust still answers (BLOCKERS.md). No
  assigned test or generated input reaches it.
- **The repaired-image stop** (Rust `explorer.rs:249`) is held by a K test
  (`test_sf_invalid_step_and_repaired_image`), not by a Rust-recorded
  transcript. A subject whose opens depend only on file contents cannot
  reach it, for the reason given under kmutate above.
- **The Subject stays in Rust.** The caller's `Subject` objects, the
  request bytes Rust replays and host refusal strings remain in the adapter;
  none is a decision a coverage row claims.
- **One refusal is a trap.** The `generated.lsrk` row that writes `dst[p]`
  when not publishing is refused because the native K stops on a bounds
  check (`entry failed: Native(1)`), not by a compared answer.
