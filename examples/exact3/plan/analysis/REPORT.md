# exact-plan-analysis

All 11 source files reached rung 3. They contain 3,840 lines by
`wc -l`. No source files remain at rungs 0, 1 or 2. No files are
claimed at rung 4. All tests are inline.

The full check passed on Linux x86-64 in a Git archive of 238fd2754.
All 169 files in the archived crate retained their original hashes. The merge
bringing in the Update 3 compiler left the crate unchanged. The final
receipt records compiler 2f0700f0c59dbe568fb89bcc0548a577065dcede,
rustc 1.100.1 (20ddd0171 2026-11-25) and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
macOS arm64 was unavailable for execution.

## Results

All ten suites and both library links verified with Lean and built as
native static libraries and Wasm modules. Production had 1,703 of
3,000 sites approved and 1,297 residual. The test link had
1,704 of 3,001 approved and 1,297 residual. Runtime checks
remain active. A separate production build with only the K sources and
join helper also passed with RUST_TREE unset. Both binaries matched
the archived build byte for byte. The repository gate passed, including
22 caps regressions.

All 10,502 cases passed in Pilot, optimized native, native ASan/UBSan
and Wasm. They include 10,449 answers and 53 expected panics. Both
joined Wasm links replayed the same inputs. Production always rejects
development authority. There were 28 passing Laser tests and 79
hand-seeded negative tests, each rejected by its designated assertion.

| Group | Cases | Panic cases included | Hand-seeded faults rejected |
|---|---:|---:|---:|
| page | 6,570 | 0 | 5 |
| reads | 46 | 3 | 7 |
| project | 569 | 24 | 7 |
| surface | 115 | 6 | 9 |
| check | 21 | 0 | 5 |
| values | 351 | 6 | 9 |
| scans | 74 | 12 | 9 |
| delivery | 433 | 0 | 9 |
| device | 885 | 0 | 9 |
| viewport | 1,438 | 2 | 9 |
| Production authority | — | — | 1 |

All 28 analysis and nine exact-plan-kernel-helpers tests passed unchanged
through native K. Names matched stock Cargo. The dependent wake path and
20 native boundary comparisons passed. The adapter regenerated ten answer
files and six panic files byte for byte. The two BuildAuthority methods
that are const functions in Rust call K at runtime in the adapter.

## Fault checks

The Update 2 Pilot campaign ran kmutate on all 26 top-level K files.
It rejected 840 of 858 changes with no timeouts. The 18 remaining cases
are explained individually in mutation-survivors.tsv. Two files had no
applicable seeds. Separate trap probes reached all 131 local functions.
An earlier archive check detected that a When fixture had replaced
a Match case. Both are now covered and all nine scan faults fail.
See research.md for the failure log and BLOCKERS.md for compiler friction.

## Cost and scope

Over eleven paired million-call page-background samples, median elapsed
time was 1,057,047 ns for optimized Rust and 7,061,970 ns for K (6.68×).
Both returned 500,000 true answers per sample. This scalar check allocates
no heap storage. An earlier paired process peaked at 1,536 KiB RSS.
The measurements exclude plan projection and adapter allocation.

K owns parsing, scans, comparisons, ordered collections, publication and
refusal within caller loans. Rust provides public types, codecs, backing
storage and the reference. The adapter expects valid internal plan links
and string carriers. The bounded alias walk, projected plan columns,
slice-based placeholder reader and Shape carrier remain local.
No source file is blocked. Independent review remains with the coordinator.
