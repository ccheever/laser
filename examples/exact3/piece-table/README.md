# Source ceilings in Laser K

Experimental port of exact-piece-table at fa6a2bcc. The shipping crate remains the oracle.
The table defines the intended interface. See coverage.csv for implementation status.

| Rust item | K counterpart | Ownership and result |
|---|---|---|
| is_counted | pt_counted | Borrows a UTF-8 file name and returns its classification |
| source_lines | pt_lines | Owns the lexical state for the call and returns a u64 count |
| ceiling(Table) | pt_ceiling | Parses one table and returns an optional total or an error |
| validate, ceilings | pt_validate, pt_ceilings | Parse and validate all rows, publish sorted limits only on success |
| transition | pt_transition | Reads new then old tables and returns the first error |
| revision_transition, revision_transition_retiring | pt_revision, pt_retiring | Read old then new, own row storage and ordered checks, take a message and optional retired set |
| Revision, checked_ceilings, failures, source_owner | PtRevision, checked rows, failure stream, pt_owner | K owns the new index, longest prefix lookup and ordered failures through the query batch |

K allocates, charges and drops scratch at call scope. The caller supplies immutable input and bounded result space and discards unpublished bytes on failure. A short buffer can be retried. All names use pt or Pt except the required test_ prefix. See LLP 0041#parallel-handoff.
