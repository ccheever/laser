# Response to the game/asset audit

The reference is the unmodified Exact3 checkout identified by
[evidence.json](evidence.json). The [coverage inventory](coverage.csv)
lists the supported runtime paths and the constant-evaluation exceptions.
The reader fuzzing and the 510-line probe in the independent report were
the reviewer's runs. The results below come from the lane's own checks.

## Wrong results

Commit `1bebfb851` recorded the inputs and stock answers before the K
fixes. I ran each of the six examples separately against the previous
implementation. F1, F2, F3, F5 and F6 returned false and F4 failed with
`entry failed: Native(2)`. All six then returned true. The same Rust
generator in `oracle/adapter/cases/regressions.rs` now runs in the stock
packet generator and in both native client builds. The portable replay
is in `oracle/replay_audit.lsrk`.

| Finding | Change | Check |
|---|---|---|
| F1 | The non-palette writer computes the first slice and the number of complete following rows before sizing and copying. It ignores an incomplete trailing row. | `unpacked` checks all 1,056 output bytes for 257 colours and one extra byte. It also covers no tail, tails of 3, 4 and 1,027 bytes, and differences at the first byte of a second row. |
| F2 | `ga_rect` dispatches on cells supplied by the caller. A sound row with actual sound cells still has no rectangles. | `manual` compares all rectangle words for a caller-built Sound entry with a grid, a rectangle table, an ordinal frame, a named frame and a name lookup. |
| F3 | The unchecked decoded-size path checks the rectangle form and the rows word before multiplying the pixel count by four. | `faultpic` expects Field for the two maximum dimensions with one rectangle and rows set to one. Clearing rows exposes Overflow. |
| F4 | `ga_picture` now shares the saturating frame calculation with the public getter. | `faultpic` opens the wrapping-size grid with sides and cell counts of 2³¹ and expects 4,294,967,295 frames. A second grid has a representable count. |
| F5 | The packed PCM loop computes a separate count for each channel. It visits a final sample even when the other channel has no matching sample. | `faultsound` checks the decoded word −4 for the single packed sample and checks a three-sample stereo case. |
| F6 | Raw and packed PCM compare complete sample counts, and the raw copy stops at the last complete word. | `faultsound` expects 7 from bytes 07 00 09 under LengthUnchecked. It also checks packed data, a short final frame and an odd byte with no whole sample. |

## F7. Faults accepted by the earlier check

`oracle/mutate.py` now applies each of the seven changes. Every case
must produce a normal false result in optimized native code, the
sanitizer build and Pilot. The code under test runs without mutations
in the wasm replay as well. I also replayed a scratch copy with all
seven edits together. Seven of the 164 groups failed in each native
mode. They were wire 160, manual 0, faultsound 2, variants 16, model
384 and motion 23 and 25. The two catalogue row checks share a page.

| Mutation | Input on each side of the guard |
|---|---|
| M02 | Catalogue sizes include 16,384², the adjacent heights and a one-pixel-wide entry exactly at and one pixel beyond the ceiling. |
| M06 | Own-texture rows have 0, 1, 7, 8, 9 and 255 keepers. |
| M08 | A public grid entry has two rows of height two. The second row starts at the maximum u32 coordinate or one beyond it. Omitting the vertical check changes the second answer. |
| M09 | A skinned triangle carries three weights records. One vertex varies below, within and above the allowed sum, including f32 inputs on both sides of the tolerance. |
| M11 | The valid multi-encoding catalogue is compared with a copy whose second variant repeats its first. The duplicate returns Order. |
| M12 | The same triangle material uses wrap words 0, 1, 2, 3, 4, 7, 10, 11 and 12. The reference rejects 3 even though it is below 10. |
| M13 | LengthUnchecked still rejects a declared stereo count of one with Samples. ChannelsUnchecked accepts the same count. |

## F8. Reproducible fault results

`check.sh` starts `oracle/campaign.sh` and waits for it before publishing
evidence. It runs kmutate on every top-level K file, including the two
files with no eligible edits. The unchanged copy must pass. Each
mutated copy joins its own sources and runs the selected committed
packets. This tool counts a failing command as a refusal, which can
include a trap. Its sample is distinct from the 51 three-arm checks.

`oracle/results.py` writes `mutation-results.tsv` in the fresh output
directory from the raw per-file logs and TSVs. It rejects timeouts,
missing results and any difference between actual and documented
survivors, comparing the file, line and original and replacement text.
The evidence records totals and a digest of that regenerated table.
An intermediate run reported an additional live change at catalogue
line 202. The test buffer had enough space for an unwanted empty
trailer. The replay now checks a sentinel after the returned length
and re-encodes all 624 bytes of a catalogue with eleven variants.
Changing the trailer condition now fails `fault_variants_0`.
The [committed snapshot](oracle/mutation-results.tsv) and the
[reasons](mutation-survivors.tsv) cover the same sample. Across 15
files the final run rejected 514 of 520 edits, matched the six survivors
to their explanations and recorded no timeouts. Changing a source file
can change the sample even with the same seed.

## Other observations

- **G1**. The five constant function definitions in lib.rs and the
  eleven in model_picture.rs retain Rust constant evaluation. One of
  the five expands for Picture, Sound and Model. The two Refused text
  methods in record.rs also retain Rust constant bodies. Constant hashes
  use Rust's fnv1a. Runtime paths call K. The probe covers both uses.
- **N1**. K signals the zero-width chunk error separately from a failed
  picture read-back. The adapter restores the corresponding panic text.
  K reports which operation overflows in a level or chain calculation.
  The adapter observes the compiler's overflow setting. Contrary to the
  audit's release inference, the pinned workspace sets
  `overflow-checks = true` in its release profile. The optimized
  `./check.sh bench` probe matched 37 values, eight multiplication
  panics and three addition panics. The raw wrapping arithmetic is used
  for profiles that disable overflow checking.
- **N2**. A contiguous K loan or encoded bundle must fit in a u32 byte
  length. The adapter and K reject larger requests. This remains a limit
  compared with Rust on a 64-bit host. The capacity tests use counts and
  strides without allocating a 4 GiB buffer. No claim covers such loans.
- **N3**. The insertion sorts and pairwise or repeated scans can take
  quadratic time. No large-bundle performance claim is made. For a
  nonempty record table the initial `ga_bundle` call with zero descriptor
  capacity returns 838 before the digest loop. The retry with storage
  hashes the records once. Catalogue validation can run repeatedly.

# Rounds 2 and 3

Round 2 is `AUDIT-2.md` (RF1, RF2, G2, G3). Round 3 is `AUDIT.md` (A1 to
A5, with RF1, G2 and G3 carried over). The checks named below are stages of
the unedited `check.sh`. The last section gives the run that judges them.

## A1 / RF1. K trapped where Rust refuses a wrapping row

`ga_pixels` (`record.lsrk`) now computes the row pitch in u64, checks the
row range before multiplying, and compares the destination length in u64
before it narrows anything to the slice ABI. A pitch past u32 is refused
with 827 (Length), as Rust does. `ga_pixel_overflow` reports a
`width*height*4` that overflows usize. The adapter turns that into Rust's
multiply-overflow panic when overflow checks are on, and Length when they
are off.

Check: group `wide` (10 packets from `cases/regressions.rs`, replayed by
`ga_replay_wide`). It covers a 2^31 x 2^31 seeded picture and widths around
2^30 and 2^31 for both `row_into` and `pixels_into`. The old K trapped on
`wide_0`. The new K passes on native (three arms) and on wasm.

## A2. Evidence did not describe the tree

`check.sh` now passes unedited from a clean clone (run below), and
`evidence.json` is copied from that run. `oracle/evidence.py` also records:
- the tree (commit, file count, sha256 over every tracked crate file, and
  whether any was uncommitted);
- the vendor comparison;
- the dispatch and skip results;
- the fuzz totals.
`evidence.py` fails if any skip fault is accepted or if the fuzz log has
no totals.

## A3 / RF2. Guards with no portable witness

Each of the eight mutations the reviewer found accepted is now in
`oracle/mutate.py`. That means it is refused in optimized native code, under
the sanitizers and in the Pilot, by a vector Rust generated:

| Mutation | Vector (Rust-generated) |
|---|---|
| R01 | `bundles` mode 1: a family list naming one encoding twice; Rust refuses with Order. |
| R03 | `bundles` mode 1: a model-picture record whose keepers differs from its family's encoding; Rust refuses with Field. |
| R04 | `models`: every material slot 0 to 4 with sRGB and linear pictures; slot 3 must be sRGB. |
| R05 | `models`: a Bc7 picture where the row names Astc4x4 (equal chain lengths, so only the encoding differs); Rust refuses with Unlike. |
| R06 | `models`: two-picture models whose dependencies are enrolled out of row order; the take order is compared. |
| R07 | `probe`: field masks 0 to 255 with held bits; Rust refuses asked > 7. |
| R13 | `owner`: a section pair with start > end (827) and an empty pair (0), checked at the K export. Through the Rust API this guard cannot be reached. |
| R15 | `bundles` mode 0: a bundle whose record section is one empty record, plus one with 11 trailing bytes. |

RF2's N03, N04, N05, N07 and N09 were already refused in round 3, and they
stay in `mutate.py`.

## A4. Vendor README

The vendored `game/data` and `core/schema` copies are refreshed from the
tree. `vendor/base/006/number.lsrk` is added because the refreshed `text.lsrk`
calls `base_digits`. `oracle/base.py` prints `equals` or `differs` for every
vendored file against its tree source, and it fails if a published `base`
copy differs. The README sentence now says what is copied and how it is
compared.

## A5. Public width and height ignored

`PictureRecord::fields()` copies the public `width`, `height`, `sampling`
and `border` into the words that `ga_picture_rect` and `ga_pixels` read.
While covering this, the probe found three more ways Rust's
`pixels_into` differs from a row loop. `ga_pixels` now has a whole-picture
mode (prior 2) that follows Rust:
- a palette picture zero pixels wide panics (`chunk size must be non-zero`);
- a zero-height picture succeeds;
- a picture without a palette copies the body only when it is exactly the
  destination's length, and otherwise panics with `copy_from_slice`'s
  message;
- a row read past the body is a bounds panic.

Check:
- `probe.rs public_fields()` runs four codings (flat, coded and palette
  pictures, plus a 17x16 picture past 256 colours) under eight (w,h)
  settings each, through `row_into` and `pixels_into` with five lengths.
  The stock and overlay logs must be equal.
- `row` vectors now include a picture without a palette.
- `replay_more`'s record edge covers the 842 path.

## G2. A shared symbol could fall back to Rust

`oracle/adapter/dispatch.rs` calls each of the 161 public methods and
requires the per-symbol hit counter (`ga_hits_for`) of its own K export to
rise. `oracle/skip_check.py` then plants seven skips in the overlay source,
each answering in Rust instead of calling K:
- S1: catalogue read;
- S2: `is_empty`;
- S3: `Texture::named`;
- S4: `row_into`;
- S5: `frame`;
- S6: sound frames;
- S7: facts size.
For each skip it rebuilds the overlay and requires the dispatch check to
fail. It then restores the source, rebuilds, and requires the clean log
again.

A hit counter cannot catch an entry that enters K and then answers from
Rust. The per-entry check for that is described under Round 4 (R9 per
entry).

## G3. No generated-input differential stage

`oracle/fuzz.rs` links the stock crates and the overlay crates into one
process. `check.sh` runs it with 1,000,000 cases (`FUZZ_CASES`, seed 1)
over 13 entries:
- picture, sound and catalogue readers, each with any of 25 read seeds;
- variants, mips, model, animated model and owned model;
- bundle (including fresh bundles with true digests);
- facts (each query run in isolation);
- all writers;
- the name hashes;
- whole arrivals (one case in ten).
Inputs come from the committed vectors through 12 mutation operators. NaN
is compared by class, and bounds panics compare as one class. The run
stops at the first difference and prints the input. `evidence.json` records
the per-entry totals and outcome classes.

The fuzzer and the probe diff found five differences between K and Rust.
Each is fixed, and each fix has a check:

1. **Facts probe order.** `ga_fact` used a textbook binary search. Rust's
   `binary_search_by` probes in a different order, so on unsorted decoded
   tables it returned a different row. `ga_fact` and the stepwise
   `ga_probe` now follow Rust's halving. The `probe` group compares
   unsorted tables, and P01 and P02 in `mutate.py` bind both comparisons.
2. **Staging after a bound.** `Arrival::seed(WrittenWhole)` and then
   `bound()` left K's staging whole. Rust sizes it to the bound again and
   then panics in the next step. `ga_bound` now takes the staging rule as
   an argument. Check: `probe.rs staging_after_bound()`.
3. **Whole-picture slicing.** See A5: `ga_pixels` prior 2 follows Rust's
   `pixels_into`. Checks: `probe.rs public_fields()` and the `resized`
   group.
4. **FrameUnchecked through the shelf.** In Rust only a shelf's `find`
   honours the seeded `FrameUnchecked`. K applied it to every seeded
   catalogue lookup. Under the seed, `Shelf::find` takes a grid frame past
   the last row, and Rust's arithmetic can then panic on multiply or add
   overflow. `ga_find` now passes the catalogue seed 0, and `ga_rect` has a
   mode (3), used only by the shelf, that computes that frame. It returns 3 or 4 where Rust's
   multiply or add would overflow, and the adapter raises the same panic.
   Checks: the `shelfframe` group, and `probe.rs frame_unchecked()` and
   `frame_unchecked_grid()`.
5. **RectsUnchecked panic text.** A lookup past a picture's rectangles
   panics in Rust with the slice's range message. The adapter now raises
   that message with the same numbers. Check: the `rectpast` group.

Two of the fuzzer's own artifacts needed care:
- Rust code that the stock crate inlines into the fuzzer, such as
  `pixel_bytes`, takes the fuzzer's overflow setting. `run.sh` therefore
  builds the fuzzer with `-C overflow-checks=on`, as both crates are built.
- The stock `named` scans every frame of a caller-built grid, so the fuzzer
  asks it only on entries with at most 2^16 frames.

Two entries remain weak, and `evidence.json` shows both. Of a million
generated Facts cases, 638,573 panic as "not declared", 361,424 are
decode errors, and 3 succeed. Of 100,000 generated arrivals, 86,061 end
in the keepers panic and 1,151 succeed. Both entries are compared, but
they exercise little beyond the first check.

## Every implementation file under kmutate

`check.sh` runs the sampled campaign (`oracle/campaign.sh`: kmutate seed 1,
40 faults a file, all 15 files). `oracle/results.py` requires every survivor
to have one line in `mutation-survivors.tsv`.

Beyond that sample, I ran kmutate exhaustively on `record.lsrk` (every
possible fault) against the committed vectors. The first full run
(899 faults, before this round's vectors) left 119 survivors. Their main
cause was that the wire replay never compared a read record's public
fields with Rust's. New groups:
- `fields`: the six public values of every accepted picture and sound;
- `soundwrite`: what each sound writer writes, or that it panics;
- header-length, grid-border, area, palette-length, rectangle-edge and
  sound-header cases in `wire`;
- rows of a picture without a palette.
The results of the full rerun are in the next section.

# Round 4

## R9 per entry

WORKAROUNDS (17:20) asks for R9 controls generated from the adapter's own
entry list, one per entry. A hit counter is not enough: an entry can enter
K and then return the Rust answer.

- `oracle/hits.py` wraps every exported K function in the instrumented
  library. While `ga_poison_set` names a function, its wrapper changes all
  that function answers: it XORs each word of every slice the function may
  write (or negates and offsets each float) and changes the return value.
  Calls run normally otherwise.
- `oracle/adapter/dispatch.rs` gives each of its 161 calls an index. With
  `GA_TRACE` it prints the hash of each call's result. With
  `GA_POISON=n` it runs call n with that call's own K symbol poisoned,
  prints the hash of the result (or "panic"), and exits.
- `oracle/poison.py` runs one poisoned dispatch per call, 161 in all. Each
  result must differ from the unchanged run's.

Entries that returned unit, or reduced their result to `is_ok()`, now
return the state they change: `Shelf::seed`, `Arrival::seed`,
`Arrival::bound` and `animation_write::write`.

Result: 160 of 161 entries change. The remaining one,
`OwnedAnimatedModel::drop`, is recorded with its reason: its K answer
decides only whether `drop()` frees the bytes itself or leaves them to drop
glue a moment later, and no caller can see the difference.
`evidence.py` requires every unchanged entry to have a reason.

Controls: `skip_check.py` now also plants two bypasses that enter K and
then answer from Rust:
- P1: `SoundRecord::is_empty` calls `ga_sound_empty`, then returns
  `len == 16`;
- P2: `SoundRecord::frames` calls `ga_samples`, then divides the length
  itself.

The dispatch check accepts both, because each enters its symbol.
`poison.py` refuses both. With S1 to S7, 9 of 9 seeded faults are refused.

## Exhaustive record.lsrk survivors

Rerunning the 84 survivors of the full record.lsrk sweep against the
round-3 vectors left 51. This round adds vectors for the reachable ones:
- `inside`: catalogue rectangles in a placed entry whose origin is not
  zero (line 20; `ga_inside` is shared with the catalogue reader);
- `visits`: the data visits an arrival counts for pictures with and
  without a palette (line 56);
- `emptysound`: sounds shorter than their header, read normally and under
  LengthUnchecked (line 325);
- `seededwire`: palette headers that end at their count word, unseeded and
  under eight seeds (line 46);
- `resized`: a width whose row is past u32 with zero rows (line 111), and a
  palette larger than the picture's area (line 118);
- `writerects`: seven and nine rectangles (line 280).

41 faults survive. `oracle/exhaustive-survivors.tsv` records each, with
the compiler pin and the file hash it was computed on:
- 21 equivalent (no input distinguishes them);
- 13 at the adapter boundary (the adapter never passes the distinguishing
  value);
- 7 untested.

Of the untested seven, six need an input of 4 GiB or more. One needs a
picture read under IndexUnchecked, then given width 0, then
`pixels_into`.

## Results of the final run

The unedited `check.sh` ran from a clean clone of commit `6afb75df56` on
2026-12-15 and passed in 143 minutes. Its `evidence.json` is committed
with this file. Later commits change only this file, `research.md` and
`evidence.json`. Pins: compiler 3214567e, Exact3 fa6a2bcc, rustc 1.100.1,
Linux x86-64.

- Lean: `laser verify --lean` passes for native64 and wasm32. Each has
  276 functions, 1,270 approved sites and 1,595 residual.
- Vectors: 3,973 Rust-generated vectors, equal to `oracle/vectors.gz`.
- Parity: 203/203 under `laser test` (Native -O3 == ASan/UBSan ==
  Pilot), and 203 passed on wasm32. The three wasm example values match
  Rust.
- Hand faults: 68 of 68 refused (`oracle/mutate.py`).
- Sampled kmutate: 15 files, 520 faults, 515 refused, 5 survived, 0 timed
  out. The table is identical to the committed
  `oracle/mutation-results.tsv`. Each survivor has its line in
  `mutation-survivors.tsv`.
- Stock Cargo suites in the K overlay: exact-game-asset 60 passed (2
  ignored), exact-game-clips 99 passed (4 ignored).
- Probe: 431 lines, equal between stock and overlay.
- Native clients entered 181 K functions.
- R9: dispatch checked 161 methods, and 9 of 9 seeded skips and bypasses
  were refused. Under poison, 160 of 161 entries changed, and the one
  that did not has its recorded reason.
- R11 fuzzer: 12,100,000 cases (a million for each of 12 entries and
  100,000 arrivals), seed 1, 0 differences.

