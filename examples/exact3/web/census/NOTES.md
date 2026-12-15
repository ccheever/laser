# Integration notes

Use the source order in `order`. The private join calls web_records_path
from records/names.lsrk. Common dependencies are the lead's WebSpan and
the base snapshot's text and number modules. The group does not redefine
shared records.

## For the lead

Projection clears Census.document_handlers directly. Activation cache
copies and extends document and publication maps. Region transactions
also extend the latter. To remove the Rust mirrors, supply a common class
row at those call sites and make the cache return deltas. Proposed addition
to types.lsrk for projection, transaction and publication follows.

```
pub record WebCensusEmission:
	key: u32
	class_name: u32
	document: u32
	destinations: u8
```

Use byte-store span handles for key and class_name. Bit 0 of destinations
marks publication, bit 1 marks the document. Only the census owner commits
rows. Its current standalone input uses inline bytes and one call per
document. Borrow the current published document ID for cache replay.

The plan's baked_site and active dependency queries and the publication
prepare_checked entry still need K providers. Keep the Rust adapter
confined to the oracle until those owners land.
