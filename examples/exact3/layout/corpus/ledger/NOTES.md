## For the lead

In oracle/check.py, add the same canonical shared/*.lsrk inputs used by
aggregate.py to integrated_code after the group manifests, with the same
content deduplication and private visibility for shared functions. Otherwise
joining an unmodified shared module via a group vendor path makes an arena
parameter a Wasm export. The group cannot name ../shared in join.txt under
aggregate.py's path check. The ledger standalone build can use the canonical
module directly. While waiting, the portable build uses scalar and borrowed
tape operations for the affected calls.

In shared/captures.lsrk change the mode 1 count check from 64 to 32.
captures.rs uses the first 16 SHA-256 bytes as lowercase hex. The K
producer lc_captures_is_digest also requires 32 bytes.

The ledger manifest now depends directly on the canonical sources, without
private copies. Please add shared/{files,digests,readings,captures,summaries,
nodes,visitors,clusters,witnesses,session,declarations,html}.lsrk to SOURCES
beside shared/keys.lsrk, or collect those paths from the import graph.
The group check supplies those paths and aggregate.py already collects them.
The shared capture tests also need their 63 and 64 byte boundaries changed
to 31 and 32. The development side can use lc_capture_put today.

For browser sessions the public Browser::start_for combines spawn and
ready, capture_candidates combines write and read, and Drop closes then
waits without reporting wait errors. The shared session cannot discover
which half of such an operation failed. Expose separate completion
statuses from the capture transport for operations 0 through 4, including
wait. The reduction caller can then preserve the failing phase and
stop advancing the combined operations on their first failure.
