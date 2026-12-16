# Scene audit response

## Independent audit at aa4e82d684

The new [stock comparison](oracle/controls.py) runs every original test
in scene and scene-text against both trees. It checks the test inventory,
names of failures and the Bun diagnostic. A nonzero Cargo result is
accepted only for the reproduced registration failure. A change to the
failed name, inventory or message must fail even at identical totals.
A failed build cannot qualify. The evidence retains both Cargo exit
codes and the comparison. The original suites now run to completion.

The data provider's codec, types and index were copied unchanged from
the merged tree. All three base files match snapshot 007. The review's
`s_short` edit is equivalent. After the eight-byte header even the
empty case requires three more four-byte counts, so a 19-byte input
fails at the last count. See [survivors](mutation-survivors.tsv).
The table-index mutation already fails the bundle replay. No scene file
claims complete or integrated status.

## F4 / P3 / M16 and the first review's finding 3

The Rust content limit includes 268,435,456 bytes. The K replay tests
the adjacent lengths, the exact limit and a length of 2^32 before
narrowing. The integrated Scenes reader asks K to admit the full
remaining byte count. Rust still decodes the fields of the supplied
resource and reports the original public error.

The [native comparison](oracle/generated.rs) constructs actual bundles at
all three adjacent lengths and compares Rust Scenes admission with the
K reader and every published offset. The [Wasm probe](oracle/ceiling.mjs)
checks the exported slice reader directly. It repeats on an independently
built copy with the guard removed from gs_bundle. The check requires a
failure on the over-limit bundle. The ordinary replay also rejects a
strict ceiling and an unconditional admission in the shared predicate.

The check reuses the original constructor in tests/content_ceiling.rs
for the largest legal one-table bundle. Native and Wasm K locate the row
bytes in the borrowed input without allocating a typed cell for every
byte. Rust checks that the omitted tail of the Wasm fixture is all zero.
The world-start test remains unclaimed in the [ledger](coverage.csv).
The actual Sim, registration and world startup are still Rust work.

## Other checks and ownership

The seeded comparison exercises one million inputs each for bundle
decoding, key-text admission and path syntax. It checks rejection,
canonical re-encoding, row lengths, UTF-8 label spans, digest mismatch
and repeated installation. K now supplies the decoded label spans to
the adapter. Rust owns the strings, OnceLock, bundle hash and sidecar
writer. The adapter no longer uses a Rust KeyTexts derive to decode
those labels.

Additional replay cases cover the payload-free hole, unknown source
tags, empty vectors, invalid offsets and the lexical tie at edit
distance two. See the [sampled survivors](mutation-survivors.tsv).
The vendored base files match snapshot 007. [Evidence](evidence.json)
records stock and adapter results separately, including the original
registration test and each injected early return.
