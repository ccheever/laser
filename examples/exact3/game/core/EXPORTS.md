# Stable K interfaces for consumers

Copy the named implementation files unchanged as siblings of the K
entry. Import each record and function from its defining file. The
production manifest is [shared/join](shared/join). Files ending in
`_test.lsrk` are independent consumers. Changes to a published field
layout require a new record name.

## Immutable look values

[shared/look_buffer.lsrk](shared/look_buffer.lsrk) holds lossless one-word
look values for closed games. The look ID distinguishes concrete types.
Equality within a type must be bit equality. Use a different provider for
custom comparison, destruction, deadlines, pointers or captured code.
A token names one slot of one pool. Never exchange it across pools.

| Name | Contract |
|---|---|
| `GcLookBuffer` | `look, value, claims: u64`, then `generation, next: u32`. Read only when claims are positive. |
| `GcLookPool` | `free, limit: u32`. Keep this header with one initially empty `Arena[GcLookBuffer]`. |
| `gc_buffer_new(limit)` | Set the maximum physical slots. The arena also has its own byte budget. |
| `gc_buffer_put(edit pool, edit rows, look, value)` | Acquire a new row with one claim. Zero indicates refusal. |
| `gc_buffer_find(edit rows, token)` | Return a copy. Invalid and stale tokens return zero claims. |
| `gc_buffer_retain(edit rows, token)` | Add one claim unless stale or saturated. |
| `gc_buffer_release(edit pool, edit rows, token)` | Drop one claim. Retire a slot after its final generation. A stale release returns false. |
| `gc_buffer_stage(edit pool, edit rows, current, look, value)` | Zero current means an insertion. An equal value borrows the current claim. A new token transfers one candidate claim. Stale and wrong-type hints return zero. |

Keep `rows.len <= pool.limit`. Tokens pack a nonzero generation in the
upper 32 bits and the physical slot below it. Different allocations can
hold equal values. Compare a replacement against its own current token.
Before publication release only fresh candidates on abort. After commit
release the old tokens once no reader can observe them. Keep one claim
for each retained previous value. See [the import tests](shared/look_test.lsrk)
and [World's Shown producer](world/dense/ordinary.lsrk).
