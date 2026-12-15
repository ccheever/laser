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

## Build and evidence

Use the compiler and Lean checker from LASER and LASER_LEAN_CHECK. Set
CARGO_TARGET_DIR and LASER_CACHE_DIR to private scratch paths. KPORT supplies
compiler-pin, or set LASER_PIN. The runner joins the files in order, builds
the release library without reading the Rust tree, then copies the reference
workspace into the target directory. Its two Cargo installations use the
same test files. The dependent is exact-session-host-engine, which imports
the API through the exact-session re-export. This directly exercises
framing, checkpoint traffic and the nested request and reply schemas.
After both suites the runner links the oracle to the adapter and compares
all 161 answers again. The handle cases cross send and receive. The text
comparisons call Display and Cited::of on the installed implementation.

For a record kind, sa_wire consumes one JSON value and emits fields in
declaration order. The numeric row IDs and optional markers are documented
in schema.lsrk. The stack is bounded to 128 frames. A negative length
signals insufficient capacity (-1) or malformed input (-2). The caller
must discard the destination on failure. sa_display expects the serialized
form of a typed value, with kinds 0 to 6 for Input, Handler, Written,
Commit, Recorded, Cited and Why. It has the same unpublished-buffer rule.
sa_chunk checks the incremental read budget and sa_next finds the first LF.

Rust still constructs and visits the foreign typed values using serde and
serde_json, including the public derives. Its writer supplies the serialized
representation to K. Its reader converts the K result to T. K is authoritative
for local schema traversal, field order, option omission, UTF-8, numeric
bounds, framing and display. Foreign JSON subtrees retain their supplied
representation. This is a partial port. See research.md for gaps.

Scaffolding outside the port includes 414 Rust oracle lines, 35 benchmark
lines, 153 Python runner lines, 11 Wasm driver lines and 209 adapter lines
including the installer. The 21 private K test lines are separate.
