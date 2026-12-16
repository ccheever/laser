# Forma design views

This is the forma_view group of [the CLI plan](../PLAN.md). The table
defines the interface before implementation. See [coverage](coverage.csv)
for what is actually callable. The four Rust modules are private to the
binary. No exported library item is added to Contract.

| Rust module | Rust item | K entry | Owner |
|---|---|---|---|
| forma_answers | temp_name | cli_fv_temp_name | Stateless byte predicate |
| | no_token | cli_fv_no_token | View checks folded icon names and writes the refusal |
| | diagnostic | cli_fv_diagnostic | View writes one diagnostic |
| | located | cli_fv_located | Param index supplies relocation, view selects file and publishes |
| | refused | cli_fv_refused | View preserves diagnostic order |
| | modes_of | cli_fv_modes_of | View decodes a mixed-radix tuple and publishes axis values |
| forma_base | Server::describe | cli_describe | View owns metadata, pairs, base rows, targets and warning projection |
| | Server::resolve | cli_fv_resolve | View owns admission, ordered answers and byte credit |
| | Server::explain | cli_explain | View owns branch selection and transitive base discovery |
| forma_explain | draws | cli_fv_draws | Lowerer delivers target choices, view owns map |
| | icon | cli_fv_icon | View selects declared, written and folded sources |
| | param | cli_fv_param | View selects source span, component and setting |
| | icon_uses | cli_fv_icon_uses | View owns alias closure and site requests |
| forma_packages | listed | cli_fv_listed | View hashes design bytes and lists packages |
| | packaged | cli_fv_packaged | View selects optional paths |
| | assets | cli_fv_assets | View orders asset reads and hashes |
| | watched | cli_fv_watched | View selects, sorts and deduplicates watched paths |
| | read_only | cli_fv_read_only | View chooses traversal and first refusal |
| | about | cli_fv_about | View selects first owner and defining file |
| | fields | cli_fv_fields | View projects owner, identity and optional shadowed value |
| | mark | cli_fv_mark | View labels matching token and icon rows |
| | package_value | cli_package_value | View projects the shadowed declaration and its conditions |
| | ops | cli_fv_ops | View tracks ownership across the edit sequence |

The server retains the snapshot, graph, app parameters and fold. All
views borrow these synchronously. Each writer owns its cursor and
scratch through return. The caller lends initialized storage and
publishes only the returned prefix. A negative length discards the
attempt under the shared writer convention. The caller releases all
loans, including on failure. A trap discards the entire attempt.
The session owns OS handles and executes requested reads.

## Evidence plan

Run `./check.sh` with the port environment and RUST_TREE set to the
pinned checkout. Run `./check.sh bench` for the temporary filename
workload. Compare equal batches in alternating order using monotonic
elapsed times and peak resident memory per process. Retain all samples.
The oracle and adapter are scaffolding. Neither counts towards K coverage.
The initial harness comprises 48 Rust and 106 Python lines. No adapter yet.
