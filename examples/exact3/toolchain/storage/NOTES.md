# Storage group

The inherited Unix overlay and vectors are the starting point. The
ownership table and workload are in README.md.

## For the lead

The join in oracle/source.py stages paths.lsrk and lease.lsrk only for
publish. Stage those same two files for isolated storage as well.
Add xtc_complete.lsrk to the allowed sibling imports and copy
shared/complete/xtc_complete.lsrk to work/xtc_complete.lsrk for storage.
Until that change the order file can include an unmodified local copy
of the complete module. No types.lsrk edits are required.
