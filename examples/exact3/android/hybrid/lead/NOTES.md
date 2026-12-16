## For the lead

The two GROUPS.tsv paths for lead are still listed in the parent
coverage.csv. Please retire those two rows and select lead/coverage.csv
in oracle/check.py and lead/check.sh in oracle/combined.py when merging.
The group writer cannot change the parent ledger or runner. Keep the
parent joined check as a separate test of the other groups.

No shared type change is needed. The standalone release includes the
existing delta/rgba.lsrk and the join removes the duplicate when delta
lands. The new storage/windows.lsrk exports additional calls for a
Rust string split across multiple loans. The existing five exports
and their portable refusal semantics remain unchanged. The parent
field adapter can adopt oracle/adapter/fields.rs here by passing
AH_OVERFLOW_CHECKS at compile time in step with Cargo overflow-checks.


[NEEDS.md](NEEDS.md) lists the remaining integration requests and
the command that reproduces the missing dependent. [HANDOFF.md](HANDOFF.md)
locates the parent changes for the crate lead to review. This branch
keeps only the fields group changes against the integration branch.
