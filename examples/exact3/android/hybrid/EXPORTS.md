# Stable Android hybrid K interfaces

Copy the named siblings unchanged and import each type from its
defining file. Keep the existing root types.lsrk layouts. A later
layout will get a new name. No interface retains a borrowed pointer.

## Ordered node membership

The module [shared/nodes.lsrk](shared/nodes.lsrk) defines
`AhNodeSet(count: u32)`. Retain one word bank per set, with room for
the count followed by that many strictly increasing IDs. All u32
keys are valid. K owns the header, order, indexing and membership.
Grow a loan by preserving its words. Only the returned prefix of
a draft is readable. Never lend the same bytes as input and output.

| Function | Contract |
|---|---|
| `ah_nodes_create` | Lend at least one writable word. Clear the set and return the new header. |
| `ah_nodes_find` | Pass the returned header and bank. A hit returns its one-based slot. Zero means absent. |
| `ah_nodes_merge` | Supply the permutation from base_sort32 over event keys. Merge live and event IDs into a new sorted unique draft followed by the old IDs. Returns the union length or u32::MAX. Reserve keys.len + 2 × count words. |
| `ah_nodes_commit` | Edit the header and bank together. Pass strictly increasing IDs and one flag per ID. Bit zero keeps a member. A false result leaves the previous set unchanged. |

[shared/nodes_api.lsrk](shared/nodes_api.lsrk) imports this module
and the unchanged [order.lsrk](vendor/base/order.lsrk) from base 006.
The ABI exposes `ah_live_reset`, `ah_live_has`, `ah_live_index` and
`ah_live_publish`. The index takes a permutation loan of keys.len
words and packs union count above old count in a u64. All ones
indicates rejection. Initialize the bank before first use. Discard
scratch on refusal and retry with larger loans. Release the bank
with its session.

Run `./shared/check.sh` to check the sibling calls in optimized,
sanitized and Pilot execution and on wasm32, compare native results
with Rust and review the recorded mutations. The combined check
embeds the report in evidence.json under combined.seams.
