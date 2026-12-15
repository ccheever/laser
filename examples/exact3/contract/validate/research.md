The injected store regression supplies the two mismatch rows. K selects the relevant issues for each report query. AST and VM work remains.

K now owns the AST and VM traversals, graph interning, joins, diagnostics
and report. The byte reader and Debug character escaping use the plan and
syntax snapshots. The local Format 7 roster supplies missing Opcode and
Stdlib lookups. The syntax snapshot uses an older base_digits signature,
so it travels with its own unchanged number helper. A generated join
normalizes indentation. Direct indexed range ends failed the Lean cutpoint
check. Immutable local bounds worked.

The only dependent fails six tests on stock Rust. Compare the adapter and
stock logs before attributing changes. The primary baseline is 10,000
validations of the unmodified injected-store fixture, checking the entire
report per call. Seven alternating pairs include Rust representation costs
and K adapter loans. Process peak RSS includes loading and setup.
