# Packer audit response

## F2. Provider ownership

The previous exporter collapsed equal provider records and stored marker ranks and row permutations. The audit correctly identified that work outside K. The new directory retains duplicate records in provider order, with no precomputed output ranks or permutations.

At runtime K filters the directory, hashes each selected typed record and compares all bytes on a hash hit. It assigns an ID on the first selected occurrence. K emits marker hashes in byte order and heap-sorts selected rows by locale and attribute IDs from the lexicographic string pools. It encodes the fields, lengths, checksums and catalogue framing. The test directory includes distinct equal records. The collision test forces a probe to wrap from the last slot to the first.

The row remains **partial**. The offline Rust exporter still traverses baked ICU types using a custom serde serializer. Python lays out the immutable provider records, string pools and fallback lookup view. `./check.sh` now repeats that export under the build directory and requires byte equality with both committed K files. `./check.sh build` uses only the committed files. No provider iteration or serde implementation runs in the adapter.

## F6. Storage

The production adapter queries `jp_workspace` for locale count, record count and an output bound for each catalogue. A directory row has enough space at twice its width for the two bounded pool strings and a varint ID. Twice the bank width covers typed fields, including integers that expand to ten bytes, and payload lengths. The bound also includes the outer header. Marker counts are accumulated one marker at a time. There is no 96-marker table, 10,000-record cap or 2 MiB output refusal. The full Wasm fixture obtains its workspace sizes from K. Initially its shared maximum allocation hid six altered size reports. It now checks all six answers against the pinned directory sizes before allocation. The independent small-directory test in oracle/workspace.lsrk and the original full assets together rejected all 33 entry mutations. Private K cases cover exact and short buffers, short hash and ordering storage, and an empty write at the end of a buffer.

## F7. Missed mutations

The postcard fixtures now reach payload sizes 127, 128 and 129 (jp2). A singleton marker with a checksum tests the flag byte beside a different byte (jp4) and omission of the checksum for zero rows (jp8). The marker 44 filter exemption moved into the primary K replay (jp7). The four edits are in `oracle/mutations.tsv`. The old manual change from `ids[slot]==0` to `ids[slot]!=1` became equivalent with content interning. It looks up already assigned IDs other than 1 again, always finding the same representative. The automatic unconditional lookup has the same explanation in mutation-survivors.tsv. The revised manual change to `ids[slot]==1` skips the first insertion. Six full Wasm catalogues and the native and generated Rust comparisons check complete output bytes.

## F0 and F4. Integration and dependencies

The shared integration runner changes the first byte returned by K independently for each pack function while retaining the real call. It also checks both early returns. The runner compares all vendored base files with snapshot 006, including the refreshed codec, number and radix modules.

Run `./check.sh build` without RUST_TREE, then `./check.sh` and `./check.sh bench` with the pinned tree. The README lists the per-file mutation commands.
