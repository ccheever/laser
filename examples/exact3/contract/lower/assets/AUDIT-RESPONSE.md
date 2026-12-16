# Contract lowering assets audit response

## Round 3, finding 1 — directory order

The reviewer changed `continue` to `break` after a non-`fvar` record
in `font_axes.lsrk`. The old generator always put `fvar` first. I added
four Rust observations to [the harvest](oracle/axes.rs) and retained
every earlier observation. The same table now occurs first, after
`head` at offset 44, and after three other records including uppercase
`FVAR`. All three yield weight 100–900 and width 50–150. A readable
empty first `fvar` masks the valid one, while the earlier broken-offset
fixture still permits a later table.

The exact B3 edit failed `test_cl_assets_axes_24` in all three arms.
It is now a mandatory edit in [faults.py](oracle/faults.py). The new
independent [directory stream](oracle/generated.rs) varies prefix and
suffix records, invalid and empty entries, table and axis fields,
truncation and insertions. Its first case also failed against a separately
compiled B3 release library. The clean library passed one million new
cases alongside the original million-axis stream. The unmodified reader
already returned the Rust answer. Its coverage is back at rung 3.

### Other round 3 observations

* The reviewer could not link the native suite with their SDK. All
  three native arms ran here on the pinned compiler. The Wasm check
  ran separately. Neither result substitutes for the other.
* The two lagging SVG sources, `xml.lsrk` and `natural.lsrk`, and six
  provider bridge files now match the host provider. All eleven shared
  base inputs match snapshot 007. There was no private stale base entry.
* A wrapper can return success while its caller ignores the data.
  [The integration probe](oracle/integrate.py) now also removes a
  returned axis mask, clears a completed read length, suppresses a bad
  image value and clears a profile source. The first three must fail
  their observing tests. For the profile, the public driver must change
  its output even after removing the injection marker.
* The eight updated local files account for 48 seed-2 trials on
  `3214567e`. The other seven retain 42 trials from `91ed8193`.
  [Each trial](oracle/kmutate.tsv) names its compiler. New checks cover
  family delimiters, exact output sizes, decreasing and excessive ends,
  malformed UTF-8 in duplicate names and blank SVG path data.
* The [wide native probe](oracle/wide.py) compared twelve real slices
  crossing 4 GiB. The standalone group passes its checks. A separate
  parent assembly attempt stopped at the controls color copy mismatch
  recorded in [the lead notes](NOTES.md).

## Earlier rounds

The first two reports refer to the same prior implementation. The first three
findings overlap. The earlier report also numbers the memory and shared
source findings 4 and 5. The sections below cover both. [Coverage](coverage.csv)
records the integrated evidence separately from the remaining limitations.

## 1. Admitted manifests

I added `test_cl_assets_admitted_depth` before changing the reader.
The original join failed that test on all three arms, with 250 of 251
passing. An already constructed value can contain arrays deeper than
serde would admit from a file. Serializing and reparsing it discarded
both the web target and crate-directory targets on a depth error.

The adapter now lends the keys and tags of the three relevant object
levels. K quotes keys, selects targets and constructs origin masks. It
does not serialize or descend into arbitrary values of a target. The
direct admitted-byte entry skips irrelevant containers without recursion.
The disk path still checks its complete input. The K test distinguishes
depths 126 and 127 on disk and keeps the admitted target through 1,000
levels. The [private comparison](oracle/private.rs) constructs actual
serde values at eight depths with and without a Linux crate, then checks
disk and admitted results on the stock and staged crates. It also covers
escaped and empty keys, null and a non-object.

## 2. Adapter bypasses

[The manifest](oracle/required.json) freezes required calls by source and
by observing suite. The check first rejects removed adapter calls. I
replaced `parse` in a scratch sound adapter and `check_tag` and
`check_value` in a scratch image adapter with their original Rust bodies.
The guard rejected `cl_sounds_parse` and both missing `cl_images_*` calls.
At run time each wrapper records its observing executable only after the
K call returns successfully. An early return which leaves the original
call in dead code would therefore also lose the observation.

[Integration](oracle/integrate.py) runs unchanged lowering and dependent
tests first, then compares the public driver and a separate crate-private
probe with stock Rust. The latter exercises declaration, alias and
refusal state, a missing source, a duplicate form, target descriptions,
role lookup and a literal family template. The negative gate reruns an
observing executable per direct call with that wrapper returning an error
before invoking K. It requires a failing exit and the named bypass marker.
This tests the boundary. K-to-K calls are exercised by the vector suite
and are excluded from direct-call totals.

## 3. Surviving edits and generated inputs

All five earlier audit survivors are now compulsory faults in [faults.py](oracle/faults.py).
Each needs a failing named replay in a separately renamed call graph.

| Edit | Distinguishing check |
|---|---|
| A4, remove the Match arm | Both choices of each image hint, valid and invalid values on each side, and an exact lazy/eager Match |
| A10, allow the final odd chunk to advance past EOF | The 23-byte RIFF/LIST case ending in `abc` and eight adjacent declared/available size pairs |
| M2, refuse ten seconds | 79,999, 80,000 and 80,001 frames at 8 kHz in K. The public driver compares complete encoded plans or diagnostics for 10 s, one frame over and 11 s |
| M8, ignore `unset` | Plain and mixed-case clears, whitespace, `inherit` and a similar non-clear name |
| M10, drop `title` | Rust-harvested home title with a path, plus description and metadata siblings |

The first repairs retained 1,076 previous observations and added 35.
The separate [mutation sample](oracle/kmutate.tsv) covers 15 production
files with six seed-2 trials apiece. Of the 90 trials, 88 were refused.
The two equivalent edits are the six-byte directory and the exact rounding
limit in [mutation-survivors.tsv](mutation-survivors.tsv). The other
entries there document earlier trials. No timeout or unexplained edit
counts as a pass. This is a sample, not exhaustive mutation coverage.

New checks include malformed projected indices, invisible and inactive
faces, a 65-byte role spelling, output sizes, the watch-only diagnostic,
invalid origin tags, truncated expressions, invalid UTF-8 and the two
halves of the WebP signature. A mutant that ignored a sticky JSON error
initially looped. The parser now stops polling failed state. The same
edit is refused by both the regular and sampled gates.

The release differential uses [seeded grammars](oracle/generated.rs).
It compares successes and refusals in seventeen categories, one million
iterations each, and checks whitespace and alphanumeric classification
on all Unicode scalars. Counts share inputs across related operations.
This comparison does not run millions of generated cases in Pilot or
Wasm. The committed corpus and focused tests run on those backends.

## 4. Cost and width

The four reported batch scans now use open addressing in K. The sound
and form indexes preserve the first occurrence. Visits include kind,
source and span. Publication indexes resolved names once. The caller
retains zeroed slots for one traversal and reuses the sound output buffer.
Tests exercise collisions, wraparound, full and malformed slots.
[Measurements](oracle/index_bench.tsv) cover up to 65,536 declarations.

Repeated queries of shared mutable stores still re-pack names. Stock
Rust also scans icon vectors and case-insensitive family keys. The exact
stack cache uses a tree in Rust and a packed search here. Retaining these
indexes safely across unrelated writes needs the owner changes described
in [NOTES.md](NOTES.md). These are partial rows.

A separate table loan handles an sfnt range crossing 4 GiB. A synthetic
directory checks both the exact end and one byte short. The read protocol
for confinement uses u64 progress. The remaining single-loan projections
cannot carry arbitrary 64-bit lengths. K rejects a u64 slice index with
LSR0105, and checked adapter conversions or allocations can still fail
for huge inputs. The wide probe uses a sparse mapping and touches only header pages. These
limitations are open. The ledger identifies the affected projections.

## 5. Shared code and ledgers

The lead removed the duplicate parent claims and deduplicated resolved
paths. The earlier assembly reached 282 inputs before the controls change. The check counts
each assigned path across the lowering ledgers and compares physical
newline counts with the Rust checkout. No asset path appears twice.
The three identical local copies of Plan sources, style words and UTF-8
are gone. The SVG production files match the upstream K provider, including
its text-run helper and shared Unicode lookup. The check compares each of
the eleven base files against the newest published snapshot and the
committed digests. A staged lower tree without the snapshot uses the same
digests. The K-only build needs no Rust checkout.

## Verification record

The Rust-free release library and the archived check use compiler
`3214567e` and base snapshot 007. The stock tree is `fa6a2bcc` with
Rust 1.100.1. The latest K suite passed 276 tests on native release,
ASan/UBSan, Pilot and Node Wasm. Lean certified 3,059 sites and retained
1,706 runtime checks. All 25 mandatory faults produced failing replays.

| Staged caller | Result | Distinct direct successes |
|---|---|---:|
| Original lowering tests | 205 passed, 3 ignored by default | 31 |
| Original exact-core-eval tests | 25 passed | 9 |
| Public driver | 27 stock and adapted observations matched | 46 |
| Private probe | 35 stock and adapted observations matched | 32 |

The union contains 69 direct adapter calls. All 69 injected early returns
failed their observing executables. The three ignored operand-limit
tests [passed separately](oracle/operand_limits.txt). See the
[run record](evidence.json) for commands, identities, hashes and counts.
These measurements are from macOS arm64. Linux was not exercised in
this lane.

Four rows are complete at rung 3, covering 490 lines. The image and
profile rows now use bounded pages and carry wide progress in K.
Five rows covering 2,395 lines remain partial at rung 3. The bundled
projection, sound source table and SVG document still need wider
provider interfaces. Font and icon lookups also need generation-wide
ownership of the shared stores. [Coverage](coverage.csv) names each
remaining boundary.
