# exact-text lead

The first group is implemented and integrated. Shipping Rust remains.
PLAN.md and all 78 public records were frozen in c1cabae9. Commit
65336acd maps the public surface. The local integration branch was
merged through a4758abd. No other engine group was present at that
revision. No file from another group's assignment was taken over.

## Scope

| Highest rung | Source files | Source lines | Test files | Test lines |
|---|---:|---:|---:|---:|
| 0 | 21 | 12028 | 12 | 4050 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 1 | 230 |
| 3 | 3 | 659 | 0 | 0 |
| 4 | 0 | 0 | 0 | 0 |
| Total | 24 | 12687 | 13 | 4280 |

The lines are the original files' sizes. Only grapheme and linebreak
are complete (457 lines). Work is partial. K owns the charge logic,
page arithmetic, table operations, an ID-list owner and the decision
to release a list inline or queue it. Rust still holds arbitrary typed
payloads, iterators, futures and the live queue for Rust destructors.
The Unicode test file has partial differential coverage. Its bidi
inputs need the bidi group and the four full-data tests need the
external pinned Unicode 18 files. The host shaper fixture has no
independent tests. lib.rs remains the Rust module root until the
other groups join.

## Verification

The check recorded 1,918 inputs. All ten vector digests matched the
clean run. All 45 tests passed in each of native O3, native ASan/UBSan
and Pilot. All 64 seeded mutations were refused. Node ran 15 Wasm
tests. The native harness checked 120 list traces and ten cancellations
plus 1,602 scan recordings and eight cancellations. These recordings
are already included in the 1,918. The unmodified Rust suites passed
on both sides by name and status, with 81 default engine, three
additional release, three balance and twelve typeset cases. Four
full-data Unicode tests remain unavailable.

Lean approved 249 sites with 171 residual in the main unit and 43 with
19 residual in retirement on both targets. Native scan, paged work and
sibling units approved 299, 41 and 2 with 180, 27 and 2 residual.
The repository check passed 22 budget tests and checked issue format
and LLP references. All 32 K vendor files matched the integration tree.

## Findings and limits

The tiny arena probe failed on both native arms. Pilot refused the fifth
u32 in 16 bytes. Native code accepted it. Explicit capacity checks and
a separate 1,024-byte spill test cover the production paths. The paged
backend rejected a ROM slice call, so the Unicode session uses an
ordinary native arena. Imports of record-valued functions require
joining sources. The broader layout build reported four counterexamples
with or without the engine. The required FIFO functions verified without
counterexamples. See [blockers and reproductions](BLOCKERS.md).

[Benchmarks](bench.json) cover 16 workloads with 21 pairs each.
The final 271-paragraph run produced the same 2,194 lines, with
median paired time 19.92 percent higher and peak live requested heap
317,644 bytes against Rust's 292,348. The 5th and 17th ordered changes
were +4.64 and +39.63 percent. The earlier run had +28.40 percent at
the median. There is no adoption recommendation. See [research](research.md)
for host costs, all earlier evidence and the limitations of timing on
this shared machine. The brief left Astra 6.3, Fable and Neon unavailable.

The remaining join depends on the flow, bidi, CSS, itemization, shaping,
preparation, pieces, paint, selection, walk and edit writers. Keep
the per-file coverage in [coverage.csv](coverage.csv) and integrate
in the order in [PLAN.md](PLAN.md). No stand-in dependencies remain.
