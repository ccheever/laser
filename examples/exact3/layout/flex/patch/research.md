# Incremental patch transactions

**Type** Research
**Status** Experimental
**Date** 2026-12-15

## Semantics and ownership

[observed] A simple column reuses its previous placement if the
dirty set is small enough. An edited wrapped row can need up to
31 sibling measurements and another pass to stretch them. K keeps
the edited child and a bounded array of sibling loans. Replacing
a child retains it in the new list before the temporary hold drops.
A refusal releases the unconsumed holds. The caller discards the
list and K requests observation rollback. An observation trace
includes the releases on failures as well as the final geometry on
success. [Interface and group check](README.md)

[observed] A percentage flex basis needs a distinct presence bit
in the style view. Five end-to-end comparisons detected its omission.
Minimum width also distinguishes padding from a child margin. For
padding, Calc with no offer uses zero as its basis. For a margin
with a percentage term, resolve_lengths leaves it unresolved. The
minimum probe now uses the length resolver directly on each side.
The directed fixtures cover the same expression in both places.

## Timing and memory

[observed] The two patch drivers run eight cases 512 times each.
The column mix includes both ends, adjacent changes and a clean
middle. The row mix includes natural measurement, reuse and
stretch. The integrated share_edges example exercises a whole
layout workload. Its call mix does not guarantee a patch hit.
Each patch driver compares its checksum and another checksum
over 1,760 single-attempt fixtures in all arms. The shipping arm
keeps the pinned Rust bodies. The matched arm uses K core and
support with Rust patch. The linked arm adds K patch. All include
the actual adapters and the same pinned release build settings.

[observed] Four warmups precede [20 rotating pairs](oracle/patch-drivers.csv).
A repeated shipping run estimates process noise. Each measurement
includes startup and wait4 peak RSS. Columns with three values give
shipping, matched and linked medians. Brackets report the sixth and
fifteenth ordered ratios, a 95.9% interval for the median under
independent pairs. The shared host may correlate pairs.

| Driver | Median ms | Linked / shipping | Linked / matched | Control / shipping | Peak KiB |
| --- | --- | --- | --- | --- | --- |
| column_patch | 5.502 6.499 13.606 | 2.587 [2.323, 2.840] | 2.114 [2.011, 2.220] | 0.918 [0.856, 1.112] | 3952.0 4032.0 4424.0 |
| row_patch | 7.667 13.32 20.763 | 2.885 [2.468, 3.001] | 1.549 [1.455, 1.699] | 1.017 [0.825, 1.156] | 4664.0 5592.0 6264.0 |
| share_edges | 18.48 19.9 19.959 | 1.078 [0.966, 1.208] | 1.007 [0.876, 1.039] | 1.043 [0.846, 1.097] | 4008.0 4056.0 4064.0 |

[observed] For the two drivers, the images were 528,448, 578,768
and 578,848 bytes. The integrated images were 948,368, 999,424
and 1,016,064 bytes. The patch state occupies 2,304 bytes. The
line input alone adds 128 + 560n bytes before Calc rows and
vector spare capacity. A cache request borrows another 64 bytes
for its reply. Both patch workloads regress against both baselines.
The integrated ratios remain unresolved. Keep Rust in production.

## Follow-up experiment

[proposed] Profile the joined path. Measure the cost of collecting
all 140 words per child and moving the view over the ABI. Keep the
K header scan and then project only requested children, reusing
already materialized style and space views across probes. Compare
that change on short lines, the longest admissible line and a long
column with one edit. Include refusal-heavy inputs. Keep the release
order and the checksums as acceptance criteria. The present paired
data do not isolate the cost of any particular conversion.

[observed] Named records make scalar results easy to check. The
transaction still uses explicit slice offsets across the ABI. The
[local array trial](../record-arrays.rfc.md) could simplify the 33
views inside a call. It still leaves packing costs between calls.
No new language change is required to express these decisions.
Astra 6.3, Fable and Neon remain unfilled because this lane excludes
reviewers and remote commands.

## Verification

[observed] The 9d7587d8 native and Wasm group builds each discharged
2,160 of 3,661 sites. The remaining 1,501 keep runtime checks. The
ABI checks include the exact state and reply capacities, one word
short on each loan and an invalid gap that must decline before reading
a child. The native test decoder used 137 blocks at default fuel. Its
Wasm counterpart read full, uncompressed records. The [published
input](oracle/patch.xz) includes 2,540 attempted trees before
deduplication and rejection in the header.

[observed] A deliberately changed cache hit initially survived as
previous reuse. The same id now comes through both paths with distinct
flags. Other additions exercise a zero-height result, a second dirty
child failing after the first replacement, an invalid cached stretch
after measuring the line, equal adjacent x positions and an untouched
last baseline of zero. All nine original column and row survivors
failed in a direct repeat.

[observed] A further minimum-width mutation counted all four margins
in the horizontal contribution. A child with four nonzero margins
now distinguishes it. The [staged audit](oracle/kmutate.tsv) sampled
40 changes per source on its positive checkpoints. Of 280, 279 were
rejected. The [remaining change](mutation-survivors.tsv) alters
the presence bit of an error result that every caller discards.
The 37 explicit faults are rebuilt against the full fixture by the
group check. Both the mutation replay and the linked suite retain
the original expected results.
