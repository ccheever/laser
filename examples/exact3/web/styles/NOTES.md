## For the lead

Use the existing WebLayoutDefaults rows field for the accumulated mask.
No change to the shared declarations is needed. The projection adapter
needs immutable plan rows, lowering facts and a caller-owned output span.
The group check builds against the sibling types file.

## Integration baseline

Two unmodified dimension tests compare entire publication hashes. Preserve
their golden files and compare failures on the same host before attribution.
