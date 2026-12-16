# Forma edit audit and integration results

All ten assigned files remain partial. The five sources have direct
Rust comparisons at rung 2. The five integration files remain at
rung 0. The isolated trace observed K in 81 of 82 cases. The lowerer
budget test calls a library entry outside the CLI binary.

The planner and parameter checks reject all three answer-changing
review mutations. The wire replay also rejects the extra missing-file
step produced by removing the early exit. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
lists each case, its provenance and the remaining limits.

The new K key table replaces Rust maps used to identify session paths,
graph strings, snapshot files and token spellings. K also resolves
library membership, history versions, duplicate style names and
style declarations. All 81 cases that reached K used the new table.
No row moved up a rung. The loader still needs a borrowed map of
selected overlay values. Rust also owns Contract parsing, formatting,
checked compilation, evaluation and the final write transaction.

| Highest rung | Files | Original Rust lines |
|---|---:|---:|
| 0, integration tests | 5 | 2,658 |
| 1 | 0 | 0 |
| 2, sources | 5 | 2,419 |
| 3 or 4 | 0 | 0 |
| Total | 10 | 5,077 |

Compiler 3214567e49, rustc 1.100.1 (20ddd0171 2026-11-25) and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. Only the scratch tree receives the ABI dependency
and the comparison adapter. The pinned Rust checkout, unmodified Rust tests,
compiler and shared record definitions stayed unchanged.

## Results

* All 438 group and 64 design cases passed in optimized native,
  sanitized native, Pilot and Wasm in Node. The linked harness
  repeated the group replay with the same count.
  Eight additional CLI lowerer tests passed the three native checks.
  Lean approved 2,425 of 3,919 group sites and 673 of 1,435 design
  sites. All residual guards are enabled.
* Stock and linked assigned runs passed 82 tests each. Nine boundary
  tests passed. Capture recorded 340 calls and 64 distinct operation packets.
* The line, operation, wire and design sweeps each compared a million
  inputs. The operation parser accepted 319,498 and refused 680,502.
  The design sweep accepted 266,246 and refused 733,754. It checked
  11,694 edits and 11,694 reversions. Two additional million-case
  sweeps compared add and remove against pinned Rust bodies with
  supplied declaration spans. They accepted 501,937 and 522,608 cases.
* Two further million-case comparisons used Rust BTreeMap and the K
  key table. Raw queries returned 480,110 hits and Unix path queries
  returned 871,648. All selected IDs and missing keys agreed.
* Both adapters matched 88 stock answers. Both skipping and replacing
  each of 50 group and 54 combined bindings changed an answer or
  failed the probe.
* The 25 unchanged K files retained their verified ledgers with 981
  refusals and 19 explained equivalences. The 40 new faults in
  lookup.lsrk yielded 39 refusals and one redundant precondition.
  Across all 1,040 faults there were 1,020 refusals, 20 documented
  equivalences and no unexplained survivors. The directed check
  reran and caught all 31 faults.
* The preceding literal-only baseline on this compiler used nine
  alternating pairs of 80,000 conversions and recorded median times
  of 10.835 ms in Rust and 6.555 ms in K. Peak result backing was 32
  and 80 bytes respectively. Paired process RSS was 2,473,984 bytes.

## Runtime coverage

| Assigned tests | Passed | Called K | Called a shared adapter |
|---|---:|---:|---:|
| forma_rows_bound | 19/19 | 19 | 19 |
| forma_rows_check | 39/39 | 38 | 38 |
| forma_rows_shorthand | 5/5 | 5 | 5 |
| forma_rows_style | 7/7 | 7 | 7 |
| forma_set_param | 12/12 | 12 | 12 |

The assigned tests exercised 22 of 54 combined bindings. Graph,
retention and app each ran in 78 cases, with 76 cases reaching all
three. The write-budget case calls the lowerer directly and recorded
no K call. Separate probes exercised all 54 bindings, including the
32 absent from the assigned trace, such as cli_fe_styles, cli_fe_freeze,
cli_history_compare and cli_splice. They compared the answers with
Rust and detected both skipped calls and post-call replacements.

| Suite | Passed | Failed | Ignored | Dependent passes included | Cargo exit |
|---|---:|---:|---:|---:|---:|
| Stock package and dependent | 1,813 | 82 | 1 | 19 | 101 |
| Linked group | 1,813 | 82 | 1 | 19 | 101 |
| Group and design provider | 1,813 | 82 | 1 | 19 | 101 |
| Stock Forma | 409 | 2 | 0 | 0 | 101 |
| Linked Forma | 409 | 2 | 0 | 0 | 101 |
| Forma with design provider | 409 | 2 | 0 | 0 | 101 |

The stock, group and combined notes app instruction counts were
33,831,576, 35,035,236 and 35,193,098 against a ceiling of
33,762,858. The group used 3.6% more instructions than stock.
See evidence.json and oracle/trace.json for failed targets, stack
overflows, assertion excerpts and the exact comparisons.

## Check status

The package and dependent comparison and the separate Forma runs
reproduced all stock test names and statuses, including failures.
The initial unchanged run exited 2 under the earlier classifier.
The first run after the migration stopped its group phase with
`error[E0433]: cannot find FeKeys in fe_packet` during Rust capture.
The shared comment projection now keeps its Rust lookup in that
phase. Only the linked installer substitutes K. The subsequent full
`./check.sh` exited 0. Its comparison requires the same named
statuses, Cargo exits and failed targets. Reproduced failures still
prevent rung 3.

`npm run check` passed in 19.84 seconds, including 22 cap tests, issue
format and 2,475 references in 337 LLP documents across 74,440 files.
Reference validation reported zero errors and zero unchecked references.

## What still waits

* The stock package fails on six targets, including a stack overflow,
  compile cost and page plan failures. The Forma tests fail for a
  grouped SVG-only icon and the missing-token diagnostic. Thresholds
  and test inputs were left in place.
* Contract parsing and formatting still provide component and attribute
  spans, expression tags, literals and canonical text for edits and
  history. The indexed editor cannot replace that grammar or lowering.
* The compiler still owns the loaded file, checked types, expanded tree,
  lowered rows, cache buffers and approval of session overlays. The
  published records store handles. They do not run those passes.
* Rust reads directories and manifests, supplies loaded parameter
  declarations, evaluates folded values, joins package icons and
  relocates diagnostics. It also handles JSON decoding, number display,
  final output and atomic publication of multi-file writes.
* The generated ABI carries slices and scalar IDs. Rust pins field
  projections and typed backing between calls. A transaction-wide K
  store lending the same arenas through validation and refusal remains
  open. See NOTES.md for the request by row and repro/providers.json
  for the observed request signatures and missing producer results.
* The dependent links the library. It cannot establish execution of
  the private binary modules. The separate per-test trace is therefore
  needed to identify the specific operations each case exercised.
