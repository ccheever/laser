# Unit catalog

The group owns four Rust implementation paths and six test paths.
The shared Unit and platform projections come from ../types.lsrk.
The planned public interface and the evidence boundary are separate.
The group's coverage.csv tracks the implemented subset.

| Rust interface | K counterpart | Owner and publication |
|---|---|---|
| Unit, Unit::gate, Platform, Awaited | LoUnit, lo_units_gate, LoPlatform, LoAwaited | Catalog owns the option, text and label tables. Borrow a validated row for a query. |
| BudgetDistribution, Units::budget_report_for | LoBudgetDistribution, lo_units_price | Price sweep owns row depths, command membership, charges and ranked path indices through publication. |
| Units::load, load_blocking, load_measuring | lo_units_step operation 1 | Load job owns listings, input bytes, manifest graph and declarations until it publishes a catalog or unwinds. |
| Unit::price, hard_over, reads_unit_file, hourly_host | lo_units_price_value, lo_units_hard_over, lo_units_reads_file, lo_units_hourly_host | Catalog lends projections for immediate results. |
| control, file_unit, game_scope::game_path | lo_units_control, lo_units_file, lo_units_game_path | Pure path queries borrow UTF-8 bytes and return flags or a byte range. |
| blocking_policy::literal, read_only_prepare | lo_units_literal, lo_units_prepare | Policy scans the bytes and retains no storage. |
| Units::select, owner, closure | lo_units_step operation 3 | Selection owns the changed path projection and selected row IDs. The catalog retains dependency closures. |
| validate_product_resources, blocking_policy::check, game_scope::Scope | lo_units_step operation 2 | Validator owns refusal order, product cache names and platform ownership until transfer. |

Use the same environment as the parent check. The pricing workload will
compare batches of identical declared prices and observed CPU and wall
times. Record paired raw output and heap usage with a repeat of Rust as a
noise control. Keep the Rust implementation in place.

## Landed queries

The first slice implements gate, hourly platform, price selection, the
hard-over predicate, declaration filename extraction, control paths,
game paths, literal bytes and read-only preparation. The input gate
tags are absent, false, true in order. For platform, Linux is 0, macOS
is 1 and absence is 0xffffffff. Price queries assume at least one price
in a validated row. The option flag selects measured price first. A file
result is the UTF-8 length after `loop/tables/units/` before `.toml`,
or 0xffffffff for no match. The adapter borrows that range. The host
still owns discovery, TOML and JSON, command construction, dependency
selection, budget reports and failure text.

The two timing data paths reachable under loop/tables/ are local string
constants until replay publishes the common predicate. No timing data
is generated from Rust. The other timing files are outside this prefix.

## Reproduction

Run `bash check.sh` from this directory. The control layer needs Python
3.10+, the same pinned environment as the parent, Node 24, Git and
offline Cargo. Builds and temporary indexed copies stay in scratch.
Only stable Rust observations are frozen. Live replay includes the two
test-generated temporary paths whose names change each run. Each
fixture has a separate Cargo target. Read [evidence.json](evidence.json)
for the commands. Only three named Rust cases and the contract are in
the adapter claim. See [the study](research.md) for two failures of
the wider unmodified suite. Reproduce that diagnostic separately with
`bash check.sh stock`. It returns nonzero on any failed suite.

Run `bash check.sh bench` to print the paired release timings and refresh
oracle/bench.csv. The mutation comparison is `bash check.sh fault`.
For a full sweep run the following for each source in order.

```bash
kmutate "$FILE" --root . --run 'bash check.sh fault' --max 500 --jobs 2 --timeout 40
```

Scaffolding outside the K port totals 298 Rust lines of capture and
measurement, 47 adapter lines, 17 contract lines, 387 Python lines,
54 JavaScript lines and 19 Bash lines. The installer wraps private
functions in scratch only. Generated ABI declarations and unmodified
tests are excluded.
