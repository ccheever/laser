# Forma edit audit and integration results

All ten assigned files remain partial. The five sources have direct
Rust comparisons at rung 2. The five integration files remain at
rung 0. The isolated trace observed K in 81 of 82 cases. The lowerer
budget test calls a library entry outside the CLI binary.

The new planner and parameter checks reject all three answer-changing
review mutations. The wire replay also rejects the extra missing-file
step produced by removing the early exit. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
lists each case, its provenance and the remaining limits.

The group now imports the CLI lowerer's style expansion, single-site
admission, resolver and fold-source operations. The adapter transports
large path tables with bounded byte comparisons. K also determines
whether the decoded package name is a string. Rust retains the source
walk, JSON decoding, application loading, evaluation and compilation.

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

* The initial whole run passed 414 group cases. After new
  mutation tests, the standalone replay passed 435 group and 64 design
  cases in optimized native, sanitized native, Pilot and Wasm in Node.
  Eight additional CLI lowerer tests passed the three native checks.
  Lean approved 2,405 of 3,887 group sites and 673 of 1,435 design
  sites. All residual guards are enabled.
* Stock and linked assigned runs passed 82 tests each. Nine boundary
  tests passed. Capture recorded 340 calls and 64 distinct operation packets.
* The line, operation, wire and design sweeps each compared a million
  inputs. The operation parser accepted 319,498 and refused 680,502.
  The design sweep accepted 266,246 and refused 733,754. It checked
  11,694 edits and 11,694 reversions. Two additional million-case
  sweeps compared add and remove against pinned Rust bodies with
  supplied declaration spans. They accepted 501,937 and 522,608 cases.
* Both adapters matched all 78 stock answers. Skipping and replacing
  each of the 49 group and 53 combined bindings changed an answer or
  failed the probe.
* The sweep tested 40 seed-6 mutations on each of 25 production files.
  981 were refused and 19 were equivalent. No timeout or unexplained
  survivor remains. The separate directed check caught 31 of 31 faults.
* Nine alternating pairs of 80,000 literal conversions had median times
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

The assigned tests exercised 21 of 53 combined bindings. Graph,
retention and app each ran in 78 cases, with 76 cases reaching all
three. The write-budget case calls the lowerer directly and recorded
no K call. Separate probes exercised all 53 bindings, including the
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
34,306,944, 35,361,219 and 35,230,094 against a ceiling of
33,762,858. The group used 3.1% more instructions than stock.
See evidence.json and oracle/trace.json for failed targets, stack
overflows, assertion excerpts and the exact comparisons.

## Check status

The package and dependent comparison and the separate Forma runs
reproduced all stock test names and statuses, including failures.
The default check reports exit 2 for this result. The original
mutation sample identified 68 surviving changes and one timeout.
The follow-up uses the exact changed tests and a bounded last-line
probe before the diff loop. A separate one-byte arena checks the
line admission failure. The complete ledger and the two special
replay commands are in oracle/.

Two npm runs timed out at 60 seconds during reference validation.
The four commands passed separately and the final `npm run check`
passed in 33.89 seconds. Seven budget categories and 22 cap tests
passed. Issue format passed. Reference validation
checked 337 LLP documents and 2,475 references in 74,432 files, with
zero errors or unchecked references.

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
