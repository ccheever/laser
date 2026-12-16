# Launch readings and device ratchets

The table defines the interface for the measure group. See coverage.csv
for the implemented subset. Use the frozen sibling types from PLAN.md.
One job retains its input text and owns all output windows until acceptance.
Only completed prefixes are published. Discard private buffers on a trap.

| Rust item | K interface | Owner |
|---|---|---|
| launch::ROUNDS, BOUNDARY, PHONE, REFUSED | at_measure_rounds, at_measure_text | Static values and immutable bytes |
| Arm, Arm::name, Arm::product | AtArm, at_measure_text | Reading holds Core 0 or Current 1 |
| Mark {product, launch, process_start, present_target, ms}, Mark::read | AtMark, at_measure_mark | Reading keeps validated string handles and raw f64 bits |
| Launch {round, arm, asked, mark} | AtLaunch | One reading owns the ordered rows and borrowed names |
| schedule | at_schedule | K maps a launch index to a round and arm |
| read | at_measure_read | Reading owns nonce, progress, calls and admission, host supplies randomness and executes requested operations |
| statistics, distribution, not_slower | at_statistics, at_measure_distribution, at_not_slower | K holds paired samples and private sorting scratch, caller takes the completed report |
| Command, Command::of, verb, template, run | AtLaunchCommand, at_measure_command, at_measure_text, at_measure_template, at_measure_run | Command job owns validation, fixed redacted words, staging and phone child lifetimes |
| ratchets::EXECUTABLE_PAGE, BUNDLE_PAGE | at_measure_page | K constants selected by field |
| ratchets::check_product | at_ratchets_check_product | Job borrows product and ordered symbol totals, owns advice and failures |
| ratchets::check | at_ratchets_check | Qualification owns debt, line counts, findings and evidence |
| recording::record_device_product (crate only) | at_measure_record_device_product | Recording owns candidate ledger bytes until validation and optional write |

The host retains OS files, child and pipe handles, clocks and environment.
The symbols group supplies component attribution. Products supplies the observed
pair. Simulator fixtures belong to devices. No live hardware is required
for the recorded console. The Rust fixture programs under tests/ratchet_inputs
exercise other crates and symbol probes independently of the measurement API.

Run `./check.sh` in the sourced lane environment. Supply RUST_TREE for
an external checkout. Use `./check.sh replay` for K alone and `./check.sh bench`
for the paired schedule baseline. The initial Rust harness is 10 lines.
