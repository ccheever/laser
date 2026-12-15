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
