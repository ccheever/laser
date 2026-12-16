# Forma edit shared records

**No rows were promoted.** The four affected sources now use the lead’s
AtRow, ParamLine, Read and StateEdit records. All remain partial at
rung 2. The trace recorded K calls in 81 of 82 assigned cases.
The complete transaction still depends on Rust.

| Source | Shared behavior now executed in K | Remaining dependency |
|---|---|---|
| forma_contract.rs | Validate and freeze selected rows and parameter lines, resolve the selected position and pass the original operation ID | A transaction-wide store and compiler callback, package discovery and formatting |
| forma_history.rs | Read literal and spread membership, compare rest and edit IDs, resolve current rows and common-border order | Parsed style and literal projections, grouped unsets and JSON serialization |
| forma_rows.rs | Check file digest, reject duplicate coordinates and apply the shared permutation | Attribute and expression spans, paint classification and lowered style IDs |
| forma_param_lines.rs | Validate words, order eight syntax attributes, append lines and find removals | A source parser returning component and parameter spans or the original error |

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

* The standalone replay passed 401 group cases and 64 design cases
  in optimized native, sanitized native, Pilot and Wasm in Node.
  Lean approved 1,655 of 2,603 group sites and 673 of 1,435 design
  sites. All residual guards are enabled.
* Stock and linked assigned runs passed 82 tests each. The nine Rust
  boundary probes passed. Capture recorded 339 calls and 64 distinct
  operation packets.
* The line, operation, wire and design sweeps each compared one million
  inputs. The operation parser accepted 319,498 and refused
  680,502. The design sweep accepted 266,246 and refused
  733,754. It checked 11,694 edits and 11,694 reversions.
* Both adapters matched the same 68 stock answers. Every one of
  47 group and 51 combined skipped calls changed an answer or failed a
  test. Both runs detected all 26 post-call replacements.
* The changed-file sweep sampled twelve mutations per edited file
  across 6 files. The ledger retains results for the unchanged
  files with their original compiler pins. Across the ledger,
  296 of 300 mutations were refused and 4 were equivalent.
  See mutation-survivors.tsv. All 6 directed changes were refused.
* The prior paired baseline for 80,000 literal conversions had medians
  of 10.661 ms in Rust and 6.185 ms in K. Peak backing was 32 and 80
  bytes respectively. Paired RSS was 2,457,600 bytes. These figures
  predate the shared-record integration.

## Runtime coverage

| Assigned tests | Passed | Called K | Called a shared adapter |
|---|---:|---:|---:|
| forma_rows_bound | 19/19 | 19 | 19 |
| forma_rows_check | 39/39 | 38 | 38 |
| forma_rows_shorthand | 5/5 | 5 | 5 |
| forma_rows_style | 7/7 | 7 | 7 |
| forma_set_param | 12/12 | 12 | 12 |

Of the 82 assigned cases, 78 reached the graph, retention and app
bindings. The write-budget case goes directly to the lowerer and did
not reach a K binding. The assigned cases did not call cli_fe_freeze,
cli_history_compare, cli_splice or cli_line_of. The separate linked
probes exercised those bindings, checked their answers against Rust
and detected both skipped calls and post-call replacements.

| Suite | Passed | Failed | Ignored | Dependent passes included | Cargo exit |
|---|---:|---:|---:|---:|---:|
| Stock package and dependent | 1,813 | 82 | 1 | 19 | 101 |
| Linked group | 1,813 | 82 | 1 | 19 | 101 |
| Group and design provider | 1,813 | 82 | 1 | 19 | 101 |
| Stock Forma | 409 | 2 | 0 | 0 | 101 |
| Linked Forma | 409 | 2 | 0 | 0 | 101 |
| Forma with design provider | 409 | 2 | 0 | 0 | 101 |

The stock, group and combined notes app instruction counts were
34,301,479, 35,438,706 and 35,165,555 against a ceiling of
33,762,858. See evidence.json and oracle/trace.json for failed targets,
stack overflows, assertion excerpts and the exact comparisons.

## Check status

The full check exited 1 on the initial mutation findings. The
package and dependent suites matched the stock named results and failed targets. The linked group
used 3.3% more instructions than stock for the notes app.

Of the 72 mutations on the six changed K files, seven exposed test
gaps. The eighth surviving change
was redundant for the single-row lookup. The retry on the three
affected files caught all seven. The final sample detected 71 of 72
changes. See evidence.json under mutation_followup.
The standalone check was repeated with the added cases. It passed
on all four targets. The one-byte arena experiment is separate from
the ordinary replay and runs in the history mutation harness.

The repository command npm run check exceeded its 60-second limit
during the cap tests. Running all four constituent commands separately
succeeded. Budgets passed in seven categories, 22 of 22 cap tests
passed and issue format passed. Reference validation checked 337 LLP
documents and 2,305 references in 60,867 files with zero errors or
unchecked references. A final npm run check passed in 36.10 seconds.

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
  for the five unresolved producer symbols.
* The dependent links the library. It cannot establish execution of
  the private binary modules. The separate per-test trace is therefore
  needed to identify the specific operations each case exercised.
