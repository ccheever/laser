# Control inputs

Run `./check.sh` here in the lane environment. The observer executes
each original test body in its own process with the pinned Rust
libraries. It records calls before the original assertions can stop
the process. The [corpus observer](../corpus_cases/README.md) provides
the token, diagnostic and plan comparators.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| control_names.rs | 3 | 50 | 0 |
| it/alert_parts.rs | 6 | 14 | 2 |
| it/anatomy.rs | 14 | 36 | 0 |
| it/anatomy_slot.rs | 19 | 131 | 0 |
| it/aria.rs | 16 | 191 | 0 |
| it/at.rs | 3 | 5 | 0 |
| it/document.rs | 8 | 26 | 4 |
| it/headings.rs | 5 | 8 | 1 |
| it/menu_rows.rs | 2 | 2 | 0 |
| it/names.rs | 4 | 156 | 0 |
| it/three_forms.rs | 4 | 24 | 0 |
| it/trim.rs | 2 | 2 | 0 |
| Total | 86 | 645 | 7 |

The seven failures also occur in the unmodified integration suite.
Five independent probes submit 35 further inputs from those bodies.
They cover 11 dialog configurations, five head cases, four scroll
cases, 13 routes and two inheritance cases. The observation table
keeps their calls and digests separate from the stock runs.

The native and wasm drivers compare 31,172 raw tokens plus logical
tokens, spans, errors and payloads across the 680 calls. K reads and
writes 320 plans including inputs and outputs of bake operations.
The result tests cover publication, diagnostics, library JSON and
warnings. Separate comparisons exercise 29 slot permissions against
the lowerer's denial rules. The Forma parser processes all 27 design
inputs. The harness stages the parser produced by the Forma owner's
vendor script with the same shared types as the CLI.

K owns those comparisons and the operations under test. Compiler
passes, rendering and runtime behavior still come from Rust. This
group records replay of the test inputs through rung 2.
