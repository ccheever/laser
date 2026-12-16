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
