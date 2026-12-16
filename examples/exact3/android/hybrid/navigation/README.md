# Navigation entries

The lead owns this group. The public mappings are in the parent README.
All K names below have the prefix `ah_entries_delta_`. Snapshot owners
lend rows and column rectangles for the duration of a call. K alone
decides about presentation, selection, visibility and incoming rows.
The encoder owns the temporary frame and commits the returned prefix.

| Rust | K | Storage |
|---|---|---|
| ENTRIES_TAIL_MAGIC | AH_ENTRIES_TAIL_MAGIC | Immutable |
| EntryDeltaRow | AhEntryDeltaRow | One local record per unpacked row |
| EntryDeltaRow::is_placeholder | is_placeholder | Visit bit from route |
| extract_entries_with | extract_entries_with | Settled scene rows, columns, selected orders and captured top into an output loan |
| mark_back_incoming | mark_back_incoming | Mutable rows, stack scratch, covered roots before and after the pop |
| encode_entries_tail | encode_entries_tail | Row loan into a byte loan |
| decode_entries_tail | decode_entries_tail | Bytes into an unpublished row loan |
| predictive_back_enabled | predictive_back_enabled | Read-only row loan |
| columns_disjoint_for_occlusion | columns_disjoint_for_occlusion | Two optional rows |

The ABI uses five u64 words per row. These carry visit, node/outlet,
raw x/width bits, order/group, and column/presentation/flags. In each
pair the first item is the low half. The final word stores low bytes
in wire order. The placeholder bit is derived from the visit whenever
needed and is absent from stored flags. There is no retained slice.

## Back visits in the joined package

The group manifest includes the [shared visit operations](../shared/visits_api.lsrk).
Flight's own adapter publishes the engine's ordered
visits to the session's bank or clears it with an empty publication.
The joined adapter reads the K prefix once for delta's call to
`mark_back_incoming`. The bridge
only supplies capacity and passes the returned slice between calls.
The engine continues to choose which visits Back will remove.

The parent check runs a supplemental session test against Rust and
the adapted package. It pushes a detail route and compares the
incoming visit in the encoded frame with the visit actually revealed
by Back. Omitting either publication or the read must fail that
comparison. The check restores the original predictive Back test
file before each unmodified suite.

## Reproduction and limits

Run `./check.sh` here to harvest, replay, build both targets, execute
wasm32, compare generated inputs with Rust and seed K mutations.
Use `./check.sh mutant` to replay the same fixed answers on Wasm
alone. The default check verifies two archived samples of 64 edits.
When K or vectors change, `./check.sh audit` limits new samples to
40 edits per file with two jobs. It tries the Wasm replay first. Run
`../check.sh` for the integrated Rust suite, adapter bypass trials and
second Back-to-first-tab configuration. The pinned Rust entry bodies
supply all expected results. The recorder forwards test imports in a
scratch copy. The integrated run restores the unmodified tests.

The decoder returns -2 for malformed or incomplete frames. The other failure
result, -1, requests more storage. A failed operation leaves its
destination unpublished. A caller lends one five-word scene scratch
row, two order slots, a partition and an effect per visit. K orders
entries by stack order and visit. It resolves the eligible outgoing
top before computing the two coverage sets and overwriting incoming
flags. Temporary storage can be reused after each call.

The Rust adapter serializes the whole scene side table, lends the
scratch buffers and converts output rows. The Rust snapshot, host and
session remain external. is_placeholder is a runtime call in this
adapter. Its Rust const context is unavailable over the generated ABI.
A Kotlin graph build and a live device are outside hostless replay.

The two K implementations total 232 lines. The test harness has 434
Rust lines for capture, conversion and boundary inputs, 252 for stress
and timing, 109 for the adapter, 137 K replay lines, 226 Python lines,
65 JavaScript lines and seven shell lines. Vendor sources and generated
bindings receive no credit. For the timing baseline `./check.sh bench`
alternates nine pairs of 100,000 four-row decodes after one warm-up,
checking the last visit checksum each time. The columns after the round
number give four timings in ns, followed by four allocator byte counts
in the same order and the checksum. The order is Rust, K through the
adapter, K directly on reusable output storage and the Rust control.
Both Rust paths and the adapter return an owned vector.
