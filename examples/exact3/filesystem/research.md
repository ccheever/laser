# Filesystem experiment

[observed] The first slice checked the ASCII put guard on the 12
case variants, the permitted blob path and 99 additional inputs. The
112 decisions matched the pinned executable. The K test passed all
three arms and Lean approved 7 of 11 sites, leaving 4 checked. Rust
still owned actual writes in this comparison. See oracle/slice.sh.

[inferred] Match end-to-end CLI reads with both binaries on Linux.
Time paired warm resident get batches including transport, alternate
order and compare every response. Report median ratio, range, an
identical-binary noise control and peak process RSS. Keep startup and
transport visible. No adoption claim on this baseline.

[observed] The local codec uses the SHA round constants from Laser
std/sha256.lsr. Base64, SHA compression, padding, UTF-8, unsigned
conversion and the JSON parser are K. A contiguous byte loan with
length-prefixed spans permits embedded zero bytes. JSON retains linked
sorted object slots and replaces duplicate keys. An Arena[u8] probe
failed with "[LSR0107] unknown Arena method `as_slice`". The node
arena needs no byte view. Three tests passed. First verification said
"Lean cutpoint check failed. Function not proved." for fs_decode,
fs_sha and the codec test. Binding division and cast results before
the loops cleared all three (253/478 sites approved). These checks
do not establish codec correctness. The CLI comparison will cover
larger buffers.

[observed] Directory traversal and enumeration passed five tests
including bounded selection and filtering. Lean approved 346/660
sites. Linux directory records are parsed in K. The host still needs
to supply descriptor effects. Replay keeps prior read bytes in a
monotone byte loan. Shortening a reservation after a short read is
safe only for its unused suffix.

[observed] After merging the revised lane rules the scratch overlay
includes the original tests.rs verbatim in a test module that records
operate and read_request calls around the unmodified stock functions.
The Rust library and main.rs are unchanged during harvest. The first
harvest passed 1 library and 18 binary tests including seeded cases.
The racing test records calls without snapshots because a pathname
snapshot cannot track a held descriptor through atomic exchanges.
Direct library-only cases also require live adapter tests.

[observed] 121 pre-retention responses and resulting disk images matched.
The first vector test failed "FAIL test_fs_vector_0: pilot=Ok(0)
arm1=`test_fs_vector_0 0 0` arm2=`test_fs_vector_0 0 0`". A diagnostic
returned 100001 (grow request). Reserving the actual completed read
length and sizing the harness for the largest body gave 126/126 across
the three arms. The harness stores OS-provided byte ranges and completion
rows, never the derived K workspace. Rust produces the expected replies.

[observed] All 158 captured stock images and replies including
retention matched natively. The replay suite passed 163/163 across
all three arms, with 749/1153 sites certified in the joined library.
Cache totals reuse only the immediately prior valid 68-byte completion.
Payload creation occurs after admission and prior to the envelope.
Failed writes can leave linked payloads. Captured snapshots check these
partial effects and the live lock record.

[observed] The first integration run failed at the bounded test's root
open with "Os { code: 9, kind: Uncategorized, message: \"Bad file
descriptor\" }". Assigning the return slot on suspension overwrote
the pending call's fd. Publish fd and offsets only on ordinary success.
All 18 live filesystem tests and all 110 contract library tests then
passed. Rust owns the API conversion (including the lifetime of Files
returned to clients), syscall and callback execution. The caller lends
the session and buffer to K. Replaying a callback consumes its receipt,
so a FnOnce runs exactly once.
