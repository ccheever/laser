# Source ceilings in Laser K

Experimental port of exact-piece-table at fa6a2bcc. The shipping crate remains the oracle.
The table maps public items to their implementation. See coverage.csv for implementation status.

| Rust item | K counterpart | Ownership and result |
|---|---|---|
| is_counted | pt_counted | Borrows a UTF-8 file name and returns its classification |
| source_lines | pt_lines | Owns the lexical state for the call and returns a u64 count |
| ceiling(Table) | pt_ceiling | Parses one table and returns an optional total or an error |
| validate, ceilings | pt_validate, pt_ceilings | Parse and validate all rows, publish sorted limits only on success |
| transition | pt_transition | Reads new then old tables and returns the first error |
| revision_transition, revision_transition_retiring | pt_revision, pt_retiring | Read old then new, own row storage and ordered checks, take a message and optional retired set |
| Revision, checked_ceilings, failures, source_owner | PtRevision, checked rows, failure stream, pt_owner | K owns the new index, longest prefix lookup and ordered failures through the query batch |

## Boundary

The public calls are `pt_counted`, `pt_lines` and `pt_run`. The last takes
one operation (0 ceiling, 1 validate, 2 ceilings, 3 transition, 4 revision),
borrowed byte strings and three exclusive slices for nodes, pooled text and
output. K checks UTF-8, suballocates the first two slices and owns their cursors
for the call. It uses 16 u64 words per node and u32 byte offsets. The host
owns backing storage, chooses capacities, discards scratch after the call and
publishes only the returned prefix. All ones requests a retry with more space.
Otherwise the low 32 bits give the length and bit 32 marks a diagnostic.
A trap discards unpublished work with unknown charge. See LLP 0041.

Limits are sorted NUL-terminated path and decimal pairs. Operation 4 accepts
NUL-separated retired paths and queries, and emits failures, checked limits
and owner answers separated by byte 1. Byte 1 means no owner in the final
section. Inside a path, bytes 0, 1 and 2 become byte 2 followed by the corresponding
ASCII digit. The Rust adapter keeps the original request for later owner queries and reruns the K
batch. It marshals an existing toml::Table to text for the single-row call.
K parses text itself. See research.md for remaining TOML differences.

## Reproduction

Run in this directory on the lane Mac. The scripts put generated vectors,
joined K, compiler bindings and disposable Rust workspaces in scratch.

```bash
source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
bash check.sh
bash check.sh bench
```

The default command writes evidence.json and returns the integration exit
code. The stock and adapted exact-governs repository checks both have three
failures at this pin. `bash check.sh loop` reruns the additional exact-loop
experiment after a normal build. It is a separate, long-running investigation.
The bench command prints one paired source-count workload.

The 809 lines in check.sh and oracle's top-level files and the 154 lines
in oracle/adapter are scaffolding. None count toward coverage. The original
six Rust tests also have K versions from before the replay rule changed.
