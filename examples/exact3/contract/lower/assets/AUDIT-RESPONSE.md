# Response to both independent audits

The two reports refer to the same prior implementation. The first three
findings overlap. The earlier report also numbers the memory and shared
source findings 4 and 5. This response covers both. [Coverage](coverage.csv)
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

All five audit survivors are now compulsory faults in [faults.py](oracle/faults.py).
Each needs a failing named replay in a separately renamed call graph.

| Edit | Distinguishing check |
|---|---|
| A4, remove the Match arm | Both choices of each image hint, valid and invalid values on each side, and an exact lazy/eager Match |
| A10, allow the final odd chunk to advance past EOF | The 23-byte RIFF/LIST case ending in `abc` and eight adjacent declared/available size pairs |
| M2, refuse ten seconds | 79,999, 80,000 and 80,001 frames at 8 kHz in K. The public driver compares complete encoded plans or diagnostics for 10 s, one frame over and 11 s |
| M8, ignore `unset` | Plain and mixed-case clears, whitespace, `inherit` and a similar non-clear name |
| M10, drop `title` | Rust-harvested home title with a path, plus description and metadata siblings |

The fixed corpus retained all 1,076 previous observations and added 35.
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
It compares successes and refusals in sixteen categories, one million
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
for huge inputs. A multi-gigabyte allocation was not tested. These
limitations are open. The ledger identifies the affected projections.

## 5. Shared code and ledgers

The lead removed the duplicate parent claims and deduplicated resolved
paths. The unmodified assembler now joins 282 inputs. The check counts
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
`91ed8193` and base snapshot 006. The stock tree is `fa6a2bcc` with
Rust 1.100.1. The latest K suite passed 268 tests on native release,
ASan/UBSan, Pilot and Node Wasm. Lean certified 2,978 sites and retained
1,655 runtime checks. All 24 mandatory faults produced failing replays.

| Staged caller | Result | Distinct direct successes |
|---|---|---:|
| Original lowering tests | 205 passed, 3 ignored by default | 29 |
| Original exact-core-eval tests | 25 passed | 8 |
| Public driver | 27 stock and adapted observations matched | 44 |
| Private probe | 32 stock and adapted observations matched | 28 |

The union contains 68 direct adapter calls. All 68 injected early returns
failed their observing executables. The three ignored operand-limit
tests [passed separately](oracle/operand_limits.txt). See the
[run record](evidence.json) for commands, identities, hashes and counts.
These measurements are from macOS arm64. Linux was not exercised in
this lane.

Two rows are complete at rung 3. Seven are partial at rung 3 because
the runtime comparisons do not resolve the size and ownership gaps.
This includes the previously confirmed color-profile row. Its decisions
are in K, but a single packed profile still has the slice limit.
