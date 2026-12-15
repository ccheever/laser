# Scene audit response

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
The vendored base files match snapshot 006. [Evidence](evidence.json)
records stock and adapter results separately, including the original
registration test and each injected early return.
