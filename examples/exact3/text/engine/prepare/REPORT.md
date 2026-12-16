# Paragraph preparation lane

All four assigned files reached rung 3 for the behavior in coverage.csv.
Two source files are partial and two test files are replayed. No source
file is complete. The four files span 1,791 physical lines. The lead's
inventory counts four additional terminal empty entries.

| Highest rung | Source files | Test files |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 2 | 2 |
| 4 | 0 | 0 |

## What moved into K

The baseline check on 3214567e before editing matched the previous
1,895 vectors and 31 cases per build. No coverage status or rung changed.

* In prepare.rs, K now owns the batched prefix and edge sums, both
  trim recurrences, identity elision, plain text flag and pending
  BreakSpaces range. The full check at 70001a3451 passed 1,923 vectors
  and 34 cases per build. Lean approved 72 sites with 11 residual per
  target in the main library. All 24 bypasses and 24 changed returns
  were detected. The scan sweep rejected 38/40 changes.
* In prepared.rs, K now drives lower and upper bounds over run and
  hyphen keys, decides discretionary eligibility and searches filtered
  breaks in borrowed TeBreakPoint batches. Rust supplies typed keys,
  flags and the final reference. The shared discretionary arena is a
  separate replay comparison. Cargo continues to use Rust storage for
  the published tables, shaper, core identity and borrowed views.

## Final checks

* `./check.sh` matched 2,597 Rust vectors. The main module contributed
  1,839, the session 56, the batch scan 28 and the reader 674.
  All 39 tests passed in each of optimized native, sanitizer, Pilot and
  Wasm. `./check.sh k` repeated the runs without the Rust checkout.
* Lean reported zero counterexamples on native64 and wasm32. On each
  target the main library had 78 approved and 13 residual checks. The
  overlapping session module had 41 approved and 5 residual checks.
* The stock and adapted Cargo runs each passed 81 engine tests with
  7 ignored and all 3 balance tests. Seeded comparisons covered
  1,048,576 inputs apiece for span projection, glyph updates, filtered
  breaks and spaced hyphens. All 66 special floating cases matched by
  bits. Projection inputs are valid Flow loans.
* The audit detected all 27 Rust bypasses and all 27 changed K results.
  The generated numeric probe also called te_measure_cell directly.
  That additional witness is outside the 27 runtime adapter entries.
* All 34 targeted faults and 392 of 400 sampled mutations were rejected.
  Original samples accounted for 275/280 and 40/40. The new samples
  accounted for 38/40 and 39/40, with zero timeouts. The eight survivors
  preserve results on valid inputs. See mutation-survivors.tsv.
  The prior samples and their compiler pin remain recorded.
* Using GROUPS.tsv order, the joined 1,525-symbol engine built for
  both targets with 1,776 approved, 1,082 residual and zero
  counterexamples on each. The four base files matched the latest
  snapshot, 007. See joined.json. The joined test checked compilation
  and linkage. Only the prepare substitutions ran in Cargo.
* `npm run check` passed in 53.51 seconds, including seven budget
  categories, 22 caps tests, issue format and 2,475 references across
  337 LLP documents. No review panel ran under this lane's restrictions.

## Adoption

Keep shipping Rust. The final 21 optimized pairs gave the following
adapted K/Rust median time ratios with 95% bootstrap intervals.

| Workload | Ratio | Interval |
|---|---:|---:|
| Prepare 271 paragraphs | 1.004 | 0.979–1.086 |
| Switch filters and read offers | 2.694 | 2.593–2.745 |
| Query breaks, joining and hyphens | 3.496 | 3.386–3.584 |

The corpus result is inconclusive. Both other workloads regressed.
All trials retained 2,457,061 Rust heap bytes after building the corpus
and zero extra bytes after switching and reading. These measurements
exclude transient arena costs, stack use and scheduled shaper latency.
See bench.json, width-bench.json and research.md.

## Blockers and handoff

1. A stateful generic shaper and its collector must survive suspension
   and be returned or dropped exactly once. Public callback arguments
   are rejected with LSR0105. The directly affected prepare.rs ranges
   span 262 lines. See repro/shaper.lsrk.
2. Typed PreparedRef loans and externally observed Rc identity require
   a common owner across consumers. Stored slice views are rejected
   with LSR1001. The affected prepared.rs ranges span 180 lines.
   See repro/view.lsrk. Both counts are dependency footprints.
   BLOCKERS.md lists the exact ranges and diagnostics.
3. The joined producer interfaces still lack te_settings_admit,
   te_itemize_steps and te_isolated_steps. The lead needs a shared
   typed payload mapping and release adapter for all holders.
4. The separate shared inventory check failed before compilation.
   Its output was

       File "examples/exact3/text/engine/oracle/groups.py", line 40, in inventory
           assert len(path.read_text().split("\n"))==int(row["rust_lines"]), path
       AssertionError: /Users/ccheever/k-port/lanes/text-engine-g-prepare/rust/text/engine/src/bidi.rs

   The bidi rows report 1014, 171 and 697. The lead's newline-split
   totals are 1015, 172 and 698. The four prepare rows match. See
   NOTES.md for the affected paths. The bidi files are outside this lane.

## Earlier repository timeout

The first `npm run check` passed all seven budget categories, 22 of 22
caps tests and issue format. It then reported the following failure.

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.01s.

Standalone `python3 ref-check` passed with 337 LLP documents, 2,475
references in 74,445 files, zero errors and zero unchecked.
The unchanged `npm run check` passed on retry in 37.83 seconds.
