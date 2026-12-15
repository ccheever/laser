# Session API

Interface plan for the pinned Rust crate. Coverage records delivered behavior.
The sa_ prefix identifies this crate. Wire records are schema-indexed views into
borrowed UTF-8. The caller owns a complete frame until all views expire.
K checks the frame and publishes a length only on success. A stream owns
unconsumed bytes. A formatter caller owns the destination and discards a
failed prefix. No mutable state is shared between connections.

| Rust public item (including all variants) | K interface | Owner |
|---|---|---|
| Request, Op, Until, Reply, DeliveryReport, Answer | sa_wire request and reply schemas | K owns wire fields, tags and option policy |
| LONGEST_WAIT_MS | SA_LONGEST_WAIT_MS | K constant |
| Ended, Called, EditRefused, EditedStyle, EditPlace | sa_wire nested schemas | K |
| Refused, Code, Refused::new | sa_refused, sa_wire | K checks code and message |
| checkpoint, parse_checkpoint | sa_checkpoint, sa_parse | K formats and validates both numbers |
| send, receive | sa_send, sa_receive, sa_chunk | K frames, host executes stream calls |
| Published, Unrouted, selection, Mount | borrowed foreign payloads | engine and host API |
| OpenVerdict, WorkHandle | sa_wire handle schemas | K, opaque findings belong to host |
| Range, Recorded, Input, Handler, Written, Issued, Commit, Revisions | sa_wire, sa_display | K formats turns and selects omissions |
| Cited, Cited::of | sa_cite, sa_display | K selects fields, caller retains copy |
| Settled, How, Requested, Stated, Noded, Absent, Excluded, ProvenanceExpired, Why | sa_wire, sa_display | K selects explanation and line order |

Run ./check.sh with RUST_TREE pointing at the pin and the compiler and cache
environment set. ./check.sh bench compares checkpoint formatting on the same
deterministic u64 pairs, including allocation of each returned string.
