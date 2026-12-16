# Session inspection

The inspect group covers the eight paths in coverage.csv. This table fixes
the interface before implementation. See the ledger for implemented portions.
Names refer to functions in the joined session module. Selection here means
a CLI operation. History, active publications and transport remain with their
owners in [the session plan](../PLAN.md).

| Rust module and item | K entry or projection | Owner and lifetime |
|---|---|---|
| cli/selection Subject, address, label, selected, file | SesSubject plus a file reference | Inspection holds nonzero references within one publication, through the last read only |
| Subject::named | ses_inspect_named | Request lends the target as address and label |
| Subject::host_read, engine_read | ses_inspect_read | Inspection chooses the operation. Transport owns the client through completion |
| Subject::source, check_source, snapshot | ses_inspect_snapshot | Sources retains the immutable tree. Inspection checks the revision before release |
| describe | ses_inspect_describe | Inspection writes one description into a loan |
| ask_selection | ses_inspect_answer | Selection owns the mounted node. Inspection accepts a typed result or returns the failure |
| subject | ses_inspect_subject | Inspection resolves the target or holds the current presented identity |
| select, deselect | ses_select, ses_deselect | Inspection validates target and query. Selection publishes on acceptance |
| lookup site | ses_inspect_site | Inspection borrows the selected source or requests the published revision |
| lookup lookup, provenance | ses_lookup, ses_provenance | Inspection parses the place and chooses the carrier or development lookup |
| Inspection, place, component, chain, styles, instance | SesInspection | Inspection retains the map, exposed names and ordered projections until publication |
| inspection | ses_inspect_declaration, ses_inspect_binding | Inspection revalidates the publication and matches the declaration before projecting bindings |
| studio_cli studio | ses_inspect_studio | Inspection validates the verb, arguments, limits and refusal. Studio owns board state |
| studio_cli checkpoint | ses_inspect_checkpoint | Transport retains its checkpoint after the URL read |
| style read_trace | ses_inspect_read | Inspection chooses the trace request from the host and presented subject |
| style read | ses_style_read | Inspection holds the trace and token link text while rendering. The caller publishes only a complete answer |

All offsets and extents are u32 within the current loan. Wide IDs, revision
numbers and byte totals stay u64. Synchronous calls retain no pointers.
A refused or trapped call publishes no scratch bytes. Dropping the request
releases the subject and temporary document. A fresh inspection starts with
a fresh set of references.

Run `./check.sh` with the port environment and RUST_TREE set to the pinned
Exact3 checkout. The named benchmark for `./check.sh bench` is position
parsing on the same borrowed UTF-8 corpus. Alternate the first implementation
over paired rounds, compare every returned coordinate and filename and
record wall time and memory. This measures the parsing boundary only.
