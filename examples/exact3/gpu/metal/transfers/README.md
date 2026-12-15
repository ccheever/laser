# Transfers and upload ownership

| Rust | K | Ownership |
|---|---|---|
| Transfers::reserve | gm_transfers_reserve | K sizes and aligns regions, then requests the current buffer, a particular free buffer or a new allocation. Only a successful response publishes the cursor. |
| Belt::submitted and recycle | gm_transfers_budget | K consumes borrowed credit, recomputes quota from submitted chunks and orders retention or eviction. Rust holds native chunks keyed by requested length. |
| Transfers::encode texture runs | gm_transfers_run | K computes padded pitch, run length, pixel origin and final partial block height. |

The adapter retains SDK handles and the ordered maps. The remaining
command visitor, discard set, blit operations, readbacks and snapshot
publication are in Rust. Run ./check.sh for differential evidence and
the parent check to exercise the native upload and readback tests.

Scaffolding includes 134 Rust oracle lines and 82 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
