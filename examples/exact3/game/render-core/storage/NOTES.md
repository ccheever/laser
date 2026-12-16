# Storage integration

The continuation preserves the manifest counts including the terminal
empty row per file. The lane brief measures 3,296 physical lines.
Use ./check.sh in storage for the group and the lead's check for the
combined library.

## For the lead

The new row loans use RcOrderEntry from types.lsrk and the generation
loans use RcPoseRange. The production join currently excludes
shared/contracts/instance_rows.lsrk and its game/core arena dependencies.
Please provide a joined, slice-backed comparison over two canonical
instance keys (two scope words and a borrowed byte slice each), or add
the arena providers and a persistent arena bridge to the joined ABI.
Storage uses rc_order_cmp on the actual owner bytes in the meantime.
There is no look id in the order tuple or the pose map.

The separate retained contract now runs 36 equal-sort instance pairs
through hold, drop of both originals, compare and release, with pool
usage returning to zero. See oracle/instance_keys.lsrk. The generated
arena ABI exposes C only on this pin. For the observer handoff, please
expose a live owner table resolving RcOrderEntry.owner and let the
records and spatial consumers accept a prefix of RcOrderEntry paired
with that table. The records consumer must also supply the Users loan
for held ranges. The encoder still needs a nonescaping write loan.

The lead build at 31a620780c stops in the shared loans Wasm link with
`undefined symbol: memmove`. The coverage manifest independently stops
at game/render-core/src/faults.rs (237 in values, 238 in inventory).
Invoking the production join directly with the GROUPS.tsv order builds
both targets. The storage ledger retains the inventory counts.

### Update 7 follow-up

For poses.rs, storage/catalog.lsrk stores canonical key rows by stable
id with independent byte loans and a sorted digest directory. The host
reconstructs public Owner values only at delivery. storage/held.lsrk
places imported RcPoseRange values at K-selected AVL payload indices.
The remaining borrowed records::Users values are specific to records.
Please provide an integrated Users loan and a renderer writer operation
for the closures passed by sync to Generations::write_entity_run.
The pose admission and interpolation ABI takes the target's invalid
NaN sign flag immediately before the output slice.

For order.rs, storage/publication.lsrk keeps the row counts by physical
chunk id, performs each edit and emits the changed slot bytes directly
from the K rows. The order and pose tables both store RcStorageKey.
List::bucket and Observer::touch continue to require live Rust Entry
values. Their projected suffix no longer supplies production queries or
mirror writes. Please let those consumers borrow RcOrderEntry prefixes
and resolve the corresponding key rows through a shared instance loan.

The mirror adapter consumes window.lsrk for u64 byte intervals,
including a contiguous writer that crosses a 4 GiB boundary.
The order and pose adapters use the same split transfer for long
instance keys. No change to RcMirror or RcOrderEntry is needed.
At 2eb275736a the direct production join built both targets with
2390/3196 approved sites. The parent loans link and values/faults.rs
manifest errors reproduced unchanged. The parent import check matched
base text.lsrk to snapshot 007 by content.
