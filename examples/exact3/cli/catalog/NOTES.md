# Catalog

The lead's existing implementation is the starting point. Use this
group's coverage.csv for the seven assigned paths. The parent ledger
still includes the lead's earlier results.

## For the lead

No shared type changes requested. Keep the existing join order.

At integration 9103dc16d5, SEAMS.tsv publishes both catalog rows.
EXPORTS.md specifies XcliParseFailure in shared/cli_transfers.lsrk.
There are no functions there and no catalog adoption section in
LEAD-NOTES.md. Please document that catalog owns the constructor and
renderer, or supply a helper accepting the v1 byte loan, subject and
message offsets and half-open span. The local xcli_catalog_seal
imports the record directly and requires no new fields.
