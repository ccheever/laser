# Missing provider checks

Run `python3 -B repro/providers.py` from this group with the lane environment.
It runs the syntax group's own join in scratch, stages the shared schema
and the available files from driver and forma_params, then verifies
five small consumers with Lean. Each imports a public name from the
provider's interface and declares a sample argument. This tests symbol
availability without guessing a future ABI. A consumer that still cannot
import its symbol should report LSR0203. See [providers.json](providers.json)
for the source inventory, pin and observed diagnostics.

| Consumer | Missing result | First affected caller |
|---|---|---|
| graph.lsrk | App, package and source roots | forma_contract.rs, owned |
| session.lsrk | Compilation of overlays against the complete app | forma_contract.rs, plan |
| params.lsrk | App parameter index, files and packages | forma_ops.rs, params |
| parse.lsrk | Contract file, attributes, components and spans or syntax error | forma_param_lines.rs, add and remove. Also forma_rows.rs, splice and style_row, and forma_history.rs, read |
| format.lsrk | Canonical Contract source or format error | forma_contract.rs, edit and state_edit |

The session group now publishes a call request for compile_path_all. The
session probe checks for the driver that must answer that request. The
lead graph and AppParams records hold references, while graph discovery
and the loaded declaration and design payloads still require providers.

The Forma design grammar and the Contract component grammar are distinct.
The vendored Forma parser supplies designs. The syntax cursor and assembly
operations do not provide the complete Contract file needed at these sites.
The compiler correctly rejects the imports. The failing files stay outside
sources.txt and the production replay.
