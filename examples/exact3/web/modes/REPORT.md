# Static web modes lane

The two assigned source files are complete at rung 2. This covers
750 lines of production Rust. K now owns finite pin traversal, style
request order and diagnostic formatting in addition to window admission,
scripts, ink propagation and CSS decisions. The compatibility adapter
passes typed facts and applies K decisions through sibling APIs.

| Rung | Files | Rust lines |
|---|---:|---:|
| 0 | 5 test files | 3,184 |
| 1 | 0 | 0 |
| 2 | 2 source files | 750 |
| 3 | 0 | 0 |
| Total | 7 | 3,934 |

Each assigned path has one row across the port. All seven Rust files in
the scratch build match the pin byte for byte.

## Checks on 9d7587d8

- Native and wasm32 Lean release builds each approved 1,230 sites and
  retained 773 runtime checks. All 766 cases passed on optimized native,
  ASan/UBSan and Pilot. Node checked 1,246 wasm calls. A separate build
  with RUST_TREE unset repeated these checks with the final ink test.
- Ten seeded native comparisons each ran a million inputs. See
  research.md for the distinction between extracted Rust functions and
  focused reference models. Both stock probes passed and the capture
  files matched the committed vectors.
- All 34 adapter entry results matched Rust. The runtime guard refused
  34 bypasses, including a correct cached answer at each entry.
- The final mutation sample rejected 437 of 450 faults across 13 files.
  mutation-survivors.tsv explains the 13 equivalent changes. Two more
  literal script substitutions failed on the expected byte comparison.
- baseline.json records nine alternating pairs of 200,000 attribute
  writes. Median times were 26.82 ms for Rust and 12.12 ms for K.
  Median peak RSS was 2,310,144 and 2,293,760 bytes respectively.

The repository check passed, including 22 regression tests and
1,893 reference checks across 39,718 files with zero errors.

## Integration and blockers

The original and linked pin matrices each passed 10 and failed the
same 31 tests with ignored cases included. Of 231 publication files,
230 were byte-identical. Only a temporary directory name differed in
hover-true/provenance.json. Earlier intermittent failures at box-shadow
and fragment ink fixtures did not recur. Both census runs passed 2/2.

Only 18 of 41 pin tests reached observed entries. Retired syntax and
incompatible publication expectations remain in the original tests.
One census case exercises the bridge and style printer directly.
These gaps prevent marking any of the five test files replayed.

The dependent exact-web-routes-check passed 83, failed 8 and ignored 21.
Across 88 targets exact-static-web passed 1,034, failed 50 and ignored
250. The full ./check.sh exited 1. The broad suites include missing
files, asset records, source limits, JS and offline server failures.
Only the mode matrix and census have a paired stock run. Attribution
of all broad failures remains open. See oracle/failures and evidence.json.

The lead assembly of embed, facts and modes passes laser check. The
all-group join stops at a missing CtUrlRefusal in sanitize. Omitting
sanitize reaches mixed indentation at WebEditsShift. See NOTES.md.
No shared or compiler sources were edited. Further integration needs
the sibling join fixes and passing package and dependent suites.
