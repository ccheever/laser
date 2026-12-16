# List, table and branch inputs

Run `./check.sh` here in the lane environment. The observer executes
the original Rust bodies one by one. It saves the source and answer
of every call before the next assertion runs. Fourteen stock tests
fail on the same names as the unmodified integration suite.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| it/ancestor_row_state.rs | 1 | 2 | 0 |
| it/branch.rs | 6 | 12 | 1 |
| it/current.rs | 5 | 6 | 4 |
| it/delete_rows.rs | 11 | 39 | 0 |
| it/first.rs | 2 | 2 | 0 |
| it/lists.rs | 18 | 124 | 3 |
| it/match_guards.rs | 9 | 212 | 0 |
| it/records.rs | 6 | 19 | 0 |
| it/reorder_binding.rs | 4 | 11 | 0 |
| it/row_lookup.rs | 7 | 33 | 0 |
| it/tables.rs | 11 | 45 | 1 |
| it/when.rs | 8 | 9 | 5 |
| Total | 88 | 514 | 14 |

K compares 77,241 raw tokens along with logical tokens, spans,
diagnostics and payloads. Of 341 plans, 42 are images before or
after bake calls. Three terminal plans use the terminal decoder.
The semantics fixtures compile as ordinary plans. The result suite
checks 505 responses and 162 warning publications.

Two tests have inputs other than source text. The scope test
records 30 operations against contract_types. The K lexical
owner stores frames shared by the three branches and resolves
shadowing, item depth and missing names. The vocabulary test
captures the original argv and stdout. The vocabulary owner's
join and comparison routines replay that invocation against
cli_vocab_run. A separate digest pins the two traces.

The observer uses the [corpus harness](../corpus_cases/README.md).
The Rust compiler, engine, formatter and runtime still supply
reference outputs. The K comparisons cover the inputs at rung 2.
