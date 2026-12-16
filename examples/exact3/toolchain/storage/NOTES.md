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

The frozen parent audit allows exactly 33 storage bindings. New lease,
path and marker binding calls run inside the existing K entries. No
additional Rust entry is needed for the Unix adapter.

The isolated storage check runs shared/places/check.sh --mutate to
execute the complete probe without writing shared files. Before the
parent audit runs on a different host or compiler, rerun
shared/places/check.sh there. The parent verifier checks its host
and pins in addition to source digests. The group is forbidden to
rewrite that report.

The new shared/parent and shared/index modules also need sibling
staging and approval in oracle/source.py for a direct import. The
storage graph already retains the full device, inode and both
nanosecond pairs, and uses an ordered K index with last-key-wins
semantics for stamps. Its zero-based indices refer to ten-word rows.
The shared index expects one-based IDs and contiguous key ends.
Keep the layouts distinct until the archive decoder can lend rows.

For local.rs the importer needs shared/parent/xtc_parent.lsrk alongside
lease.lsrk and paths.lsrk in the storage branch of oracle/source.py.
Please stage the modules named by storage/imports.lsrk and include its
import lines once before the group bodies. Until the parent supports
these imports, run python3 storage/oracle/graph.py WORK from toolchain
to assemble the full graph with the same order. Parent slot zero is
CWD, slot one borrows the root, and two separate OS cells carry the
open leases. The shared path row supplies Unix path bytes only. The
native NT prefix, absolute and no-follow APIs are still missing.
