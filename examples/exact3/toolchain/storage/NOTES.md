# Storage group

The inherited Unix overlay and vectors are the starting point. The
ownership table and workload are in README.md.

## For the lead

The supplemental fixture in oracle/settle.rs reaches cache::without_archive
through the original lib.rs settle on eight inputs. Keep this separate
from the stock Cargo inventory. Only the supplemental overlay must call
xtc_admit_step. The unmodified Unix suites still reach 35 of 36 entries.

On integration revision 31a620780c, the parent join rejects the transport
imports xtc_download.lsrk and xtc_transfer.lsrk. Please allow and stage
them from shared/download and shared/transfer for transport. With those
two files staged from shared in a scratch copy the combined graph checks
3,792 of 5,516 sites on 3214567e. The storage check runs independently.

The join in oracle/source.py stages paths.lsrk and lease.lsrk only for
publish. Stage those same two files for isolated storage as well.
Add xtc_complete.lsrk to the allowed sibling imports and copy
shared/complete/xtc_complete.lsrk to work/xtc_complete.lsrk for storage.
Use the direct imports in storage/imports.lsrk. No types.lsrk edits
are required.

Add xtc_place_chain, xtc_cache_pack and xtc_cache_payload to CONTRACT
in oracle/adapter/audit.py. These three scalar and slice calls bring
the Unix storage list from 33 to 36. The storage audit checks every
one and requires all except xtc_admit_step in the stock corpus.

For admission please publish XtcManifest from types.lsrk with count,
version, component and target IDs and the commit span. The decoder
needs to return validated file rows with UTF-8 key ends, SHA-256 pins,
u64 sizes and executable bits. The lifetime must cover the last
xtc_admit_step request. Keep the existing shared owner for XtcFile.
The current xtc_archive_manifest takes already decoded arrays.
Transport should accept the selected file span for a release read.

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

For cache.rs the previous vendored Complete workaround is gone.
The three new siblings are shared/parent/xtc_parent.lsrk,
shared/index/xtc_index.lsrk and shared/complete/xtc_complete.lsrk.
The stamp index operates on compact key bytes with exclusive ends.
For maps above 32 entries the existing K heapsort avoids quadratic
insertion. The shared XtcStamp has no device and inode fields. The
comparison assigns equal pairs one slot and distinct pairs two slots,
and retains the raw identity with the serialized row. Operation 4 of
xtc_admit_step still needs a decoder returning validated Manifest loans
and the release reader needs to accept the selected spans.

For local_windows.rs the shared parent represents WorkingDirectory
as (0, 0). The K job rejects a zero held slot and a different parent
on resume. XtcFileLease also covers the ancestor handles. Still needed
from exact-filesystem are Directory root/child, metadata and identity
operations on NT handles. The working-root prefix boundary and absolute
spelling need native Windows observations.

For cache_windows.rs K now accepts the bytes of the completed marker
read, uses the same Complete and index as Unix, and retains the lock
and private file leases until close or transfer. The missing interface
is still native NT read_bounded, private_child/private_file, lock_stream
and enumeration with identity and timestamps. The slash-separated
test names cannot validate Windows ACLs or reparse behavior.
