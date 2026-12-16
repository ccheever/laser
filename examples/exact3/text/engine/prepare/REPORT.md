# Paragraph preparation handoff

All four assigned files remain at rung 3 for the behavior in coverage.csv.
No row was raised. The two source files are partial and both test files
are replayed. Keep shipping Rust.

| Highest rung | Source files | Test files | Physical lines |
|---|---:|---:|---:|
| 1 | 0 | 0 | 0 |
| 2 | 0 | 0 | 0 |
| 3 | 2 | 2 | 1,791 |
| 4 | 0 | 0 | 0 |

## Shared types in the running adapter

* **prepare.rs**, 906 lines, e276dc95b0. TePrepareIndex owns flow slots,
  levels, run and cluster indexes, safety rows, projected atomic items,
  compact break decisions and ordered hyphens. Its pending ticket spans
  each of the three isolated shape awaits. K computes break safety,
  the header proofs, atomic widths and the hyphen sum. The full check
  caught 38 bypasses and 38 changed answers.
* **prepared.rs**, 493 lines, 3c6d5da94b. TePrepareView owns rebased
  cell columns and levels for the hanging-space query, ordered lookup
  for multiple hyphens and the joining-run cluster search. K requests
  only the keys needed by its binary search. The full check caught
  45 bypasses and 45 changed answers.
* **scheduling_tests.rs**, 167 lines, 9d032a67b7. The tests remain
  unchanged. TePrepareSchedule now charges style admission and the
  preparation loops, retains the pending step count and resumes once.
  It selects actual full or tail pages from the captured collector
  and commits each delivery by ID and length on the next request.
  Both scheduling cases run through the adapter.
* **prepared_footprint.rs**, 225 lines, remains replayed. The original
  test still builds and measures all 271 prepared paragraphs.

## Verification

The compiler pin is 3214567e and the Exact3 pin is fa6a2bcc. Full
identifiers and recorded commands are in evidence.json and bench.json.

* The full group check matched 2,597 Rust vectors across the main,
  session, width and reader suites. All 39 tests passed in each of
  optimized native, sanitizer, Pilot and Wasm. The three native owner
  drivers additionally passed their fixed and generated checks.
  The K-only check repeated these without the Rust source tree.
* The stock and adapted Cargo runs each passed 81 engine tests with
  7 ignored and all 3 balance tests. The final adapter caught 49 of 49
  skipped entries and 49 of 49 changed returns. Its generated tests
  compared 1,048,576 inputs each for span projection, glyph updates,
  filtered break selection and hyphen lookup. All 66 special float
  cases matched by bits. Flow loans are already valid UTF-8.
* All 34 targeted faults were rejected. The unchanged samples account
  for 392 rejections in 400. The three new owner samples account for
  119 in 120 after a direct retry, for 511 in 520 overall. Nine edits
  are equivalent on valid inputs. See mutation-survivors.tsv. The
  initial link-only rejection count was discarded. The corrected
  index sample recorded 38 refusals, one equivalent guard and one
  timeout. The retry requires a working control and a linked mutant
  that traps on the missing tail. See tail-retry.json and research.md.
* Lean reported 78 approved and 13 residual checks for the portable
  group on each target. The native owner builds respectively reported
  74 and 27 for index, 55 and 15 for view, and 14 and 2 for schedule.
  These builds share inputs and their counts overlap.
* The shared inventory passed. The standard production join stopped
  on the omitted itemize file listed below. A diagnostic scratch join
  including that file built 1,615 symbols on native64 and wasm32,
  with 2,320 approved and 1,256 residual checks on each. See joined.json.
  The group Cargo runs exercise only this group's substitutions.
* The repository check passed in 42.95 seconds, including 22 caps
  tests, issue format and 2,549 references across 337 LLP documents.
  No reviewers were convened under the lane instructions.

## Timings and memory

The 21 optimized pairs compare the adapted group with shipping Rust.
The table gives median paired time ratios and 95% bootstrap intervals.

| Workload | Adapted / Rust | Interval |
|---|---:|---:|
| Prepare 271 paragraphs | 1.167 | 1.140–1.353 |
| Switch filters and read offers | 2.652 | 2.484–2.706 |
| Query breaks, joining and hyphens | 3.435 | 3.264–3.606 |

All three workloads regressed. Both retained 2,457,061 bytes on the
corpus. The separate peak probe measured 2,478,495 additional requested
bytes in Rust and 2,514,071 in the adapted build, including up to
81,664 live bytes of K arena allocations. Both retained zero additional
bytes after switching or reading. Stack, allocator overhead and the
scheduled shaper are outside these measurements. See research.md for
the integrated profiling work that remains.

## Blockers for the lead

1. The generic pinned shaper, collector, producer orchestration and
   typed payloads remain in Rust. The pending ticket needs a shared
   mapping to the real callback, saved break states, shaped results
   and final release. Public callback arguments fail with LSR0105.
2. Public Rc identity, Rust slice loans, Copy views and independent
   mutation through Rc::get_mut require a shared consumer and revision
   contract. Stored slice views fail with LSR1001. Selection also
   lacks te_settings_admit. The itemization and isolated shape entries
   are now published.
3. Layout still owns FragmentArena, its iterator and typed destructors.
   The K page owner covers requests and acknowledgements for scheduled
   preparation. A common queue interface is needed for final cleanup
   and the other producers.
4. At 5f203eeda6 the unmodified shared join reports

       ValueError: production sources missing from joined program: ['itemize/buffer.lsrk']

   Please include buffer.lsrk in itemize/native.txt. The lane left
   the other group's files unchanged. See NOTES.md under For the lead
   and BLOCKERS.md for exact handoffs and compiler reproducers.
