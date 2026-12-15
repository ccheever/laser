# Stable K services from contract-lower

Vendor [shared/occurrences.lsrk](shared/occurrences.lsrk) unchanged.
Copy it next to the consumer. Import each record and function you name.
All handles are local to the same lowering generation. The reserved
absent handle is `4294967295`. The two record layouts below are fixed.

| Record | Fields in order |
|---|---|
| `ClOccurrence` | `generation: u64`, then `node, parent, scope, ref_kind, ref_id, type_id, inference, inferred_type, previous: u32` |
| `ClInference` | `generation: u64`, `head: u32` |

The job creates `var rows: Arena[ClOccurrence]=arena_new(0)`. Keep it
private to that generation and invocation. The arena index names a
specific visit. Two visits to one syntax node may have different IDs.
The caller supplies syntax and type handles from the owning crates.
The service retains no Rust references and computes no foreign types.

| Function | Contract |
|---|---|
| `cl_occ_add(edit rows:, generation:, node:, parent:, scope:)` | Append one visit. A present parent must precede it. Returns its ID or the absent handle on stale generation, bad parent or capacity failure. |
| `cl_occ_find(rows:, generation:, scope:, id:)` | Check all three keys before using `rows.at(id)`. A miss returns the absent handle. |
| `cl_occ_resolve(edit rows:, generation:, scope:, id:, kind:, target:, type_id:)` | Install the reference kind, ID and optional type once. A duplicate or miss returns false. |
| `cl_occ_begin(generation:)` | Create the empty inference chain for an outer visit. |
| `cl_occ_infer(edit rows:, edit memo:, scope:, id:, type_id:)` | Fill an entry once. State 0 means unrecorded, 1 means recorded failure (absent type), 2 means inferred (including type ID zero). |
| `cl_occ_clear(edit rows:, edit memo:)` | Clear the chain on either outer exit. Keep resolved references. False signals a broken chain. Discard the private generation on that failure. |

Node, scope, reference kind and reference target must be present. The
arena and chain have a single writer. Pass the same memo to nested
visits. Do not retain an arena loan across a host request. The
[sibling tests](shared/occurrences_test.lsrk) show the direct imports.
