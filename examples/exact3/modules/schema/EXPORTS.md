# ModuleSchema for contract/cli

Vendor [shared/module_schema.lsrk](shared/module_schema.lsrk) unchanged. Its
v1 names and layout are fixed. It has no imports. When building the complete
schema library, use the files in [oracle/order](oracle/order) once each.
A separate K consumer can import the lease operations directly.

```k
from "module_schema.lsrk" import MsSchemaLease, schema_lease, schema_lease_field, schema_lease_replace
```

## Storage and lifetime

Keep exactly the first n bytes returned by a successful ms_materialize call.
Its input is one shape byte followed by the producer's compact JSON bytes.
Pass the unmodified result and that same shape to schema_lease. The caller
owns the buffer and must keep it unchanged for the life of the lease. Offsets
are relative to this exact slice and include the four-byte little-endian row
length, which counts the tag byte and payload. End offsets are exclusive.

MsSchemaLease contains seven u32 fields in order
`shape, end, schema, schema_end, uses, origins, defaults`. An invalid lease
has end zero. Missing offsets and failed field lookups return 4294967295.
The opening check covers framing and top-level field tags. Only use typed
rows from the producer. Nested payloads are trusted, and the two tuple
shapes have the same outer tag, so the caller must retain the shape.

| Shape | Producer | Row contents |
| --- | --- | --- |
| 27 | ms_module_schema_from_toml | ModuleSchema, tag 27 |
| 41 | ms_parse_read | tag 7 tuple of schema, uses, defaults |
| 42 | ms_interface | tag 7 tuple of schema, origins, defaults |

`schema_lease_field(s, lease, index)` finds a schema field. Indices 0 through
14 select package_id, kind, version, doc, allowed_profiles, coordinators,
shapes, enums, slices, providers, operations, published_values, streams,
views and activation_roots, respectively. `schema_lease_replace(s, lease,
replacement, edit dst)` writes a new loan into disjoint storage from a shape
27 replacement and preserves any side payloads byte for byte. Reopen the
returned n bytes with the original shape. A short destination returns -1
and bad framing or offsets return -2. Neither failure writes a partial loan.

## Declaration calls

* For a pinned module, pass the entire shape 27 result directly to
  ms_export_declaration_json.
* For local modules, append each entire shape 41 row as one element of
  the node list in the ms_interface input (app, id, raw manifest, nodes).
  Fulfill read requests and retry. Materialize its success with shape 42.
* Give ms_add_sources (workspace, targets, scans), fulfilling scan requests
  as needed. Its workspace success is already a binary shape 42 loan. Pass
  that directly to ms_module_schema_validate. Wrap it in a one-element
  tag 7 tuple for ms_declaration. This distinguishes K's JSON literal
  defaults from the older typed three-field input. Copy each row verbatim,
  without any string or byte-array wrapper.

[The resolver adapter](oracle/adapter/workspace.rs) demonstrates the local
flow. [The overlay](oracle/adapter/overlay.py) includes the pinned call.
The host still supplies file contents and directory observations.
