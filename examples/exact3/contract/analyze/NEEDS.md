# Contract analysis dependencies

These are the producer operations needed by the three remaining partial
rows. Line counts follow the assigned inventory, including the final
empty segment. Dependencies overlap.

| Type | Owner | K operation needed | Rows waiting | Lines |
| --- | --- | --- | --- | ---: |
| `Scope` and `Checked` | contract-types | Resolve handler arguments and computed receivers in lexical scope, preserve declaration types and provide inferred type displays for advice. | `contract/analyze/src/lib.rs` (721) | 721 |
| `Expanded` and scoped expressions | contract-syntax | Expand retained calls and supply the corresponding file, scoped operands, pattern bindings and ordered owner rows through the same syntax handles. | `contract/analyze/src/rereads.rs` (668), `contract/analyze/src/suggestions.rs` (232) | 900 |
| `Module` | contract-syntax | Provide module kind and handler on the expanded checked file. | `contract/analyze/src/suggestions.rs` (232) | 232 |
