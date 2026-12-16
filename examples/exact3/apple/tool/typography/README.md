# Apple tool typography fixtures

This group owns seven test modules under `apple/tool/tests/typography`.
They expose no library API. The two visible helpers below are local to
the Rust integration test. Rust keeps the original assertions.

| Rust item or private test family | K interface | Ownership |
| --- | --- | --- |
| `line_height::geometry` (parent visibility) | `at_typography_geometry` | K checks the six finite pairs and two exact values. Error bits follow the Rust field order. The caller lends one row. |
| `support::presented` (public in a private module) | `at_typography_presented` | K orders schemes, sizes, seeds, stages and observations. The device owner retains the lease and PID. The host supplies completions and readbacks. |
| Line, paragraph, ink and spacing fixtures | `at_selection_typography`, `at_typography_reference` | Selection borrows plan tables. K derives the staged reference values. Contract owns frontend compilation. |
| Paragraph, spacing and ink readbacks | `at_typography_paragraph`, `at_typography_spacing`, `at_typography_ink` | K compares the projected fields. The job keeps the readback and ordered failures. |
| Multiline, selection rectangles and recycled labels | `at_typography_probe` | K checks seed changes and process outcomes. Swift owns UILabel, measurement, pixels and selection. |
| Device product and simulator | products and devices, including `at_simulator_tree` | Build owns the product. The fixture borrows it until teardown. Device and filesystem operations require the host. |

Run `./check.sh` in the sourced environment with `RUST_TREE` pointing
at the pinned Exact3 tree. Use `./check.sh bench` for paired samples.
The named workload is geometry over identical projected readbacks.
Measure elapsed nanoseconds for a full batch, alternate arm order after
warmup, compare all outputs and report process peak memory. No speed
claim follows from these samples.
