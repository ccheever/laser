# Store operation K exports

Vendor [shared/operation.lsrk](shared/operation.lsrk) as one file.
[shared/runtime.sh](shared/runtime.sh) regenerates it from the committed
K sources. The module needs
no Rust tree, test harness or generated bindings.

```bash
cp shared/operation.lsrk "$CARGO_TARGET_DIR/operation.lsrk"
```

The default output is the module built by [join.sh](join.sh) for the
Rust adapter. Build it separately from other modules. Its base helpers
are private. Link one copy of the operation implementation per program.
[shared/abi.txt](shared/abi.txt) fixes the 16 public signatures. The
[buffer layouts and statuses](README.md#ownership-and-abi) are part of
the interface. An incompatible change needs a new name.

| Use | Public K entry points in operation.lsrk | Implementation |
| --- | --- | --- |
| Begin and append a packet | `op_begin`, `op_append` | [wire](wire.lsrk), [bridge](bridge.lsrk) |
| Validate, copy or rebuild a form | `op_finish`, `op_checked`, `op_rebuild` | [form](form.lsrk) |
| Inspect checked instructions and field numbers | `op_describe`, `op_word` | [bridge](bridge.lsrk) |
| Compute the footprint, evaluate a packed snapshot or probe a catalog | `op_footprint`, `op_execute`, `op_probe` | [agent](agent.lsrk) |
| Request individual key and field reads | `op_call` | [bridge](bridge.lsrk), [evaluator](evaluate.lsrk) |
| Traverse published changes | `op_diff` | [snapshot](snapshot.lsrk) |
| Encode and decode a 32-byte receipt | `op_to_hex`, `op_from_hex` | [receipt](receipt.lsrk) |
| Hash a byte slice or feed a stream | `op_sha`, `op_sha_feed` | [SHA-256](sha256.lsrk), [bridge](bridge.lsrk) |

## Snapshot callbacks

Use `op_execute` to validate a packet and packed snapshot. For a live
reader, keep the checked form and its cache together. Give `op_call`
the completed prefix of two-word replies in request order. On status
22, read the slot from evaluation word 16. Reply with presence and an
opaque handle. On status 23, read the slot and field from words 16 and
17. Reply with a value tag and payload, or two zeros for an absent
field. Resume with the extended prefix. The host services each request
once and keeps all borrowed text live through completion. Status 20
rejects malformed replies. See [the callback test](oracle/requests.lsrk).

## Consumers

[Agent MCP](../../agent/mcp/oracle/run.py) already vendors the operation
sources. Its source join is an alternative to copying the assembled file.
The [Metal request table](../../gpu/metal/NEEDS.md) assigns all seven
requests to `exact-gpu-device` and `exact-gpu-manifest`. “Owner and types”
and “Waiting rows” are column headings. No Metal row depends on this
crate and no GPU type is defined here.
