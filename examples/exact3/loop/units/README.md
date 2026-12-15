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
