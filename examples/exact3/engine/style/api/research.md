# Style facts

The original crate has no tests. A Rust collector records each public root,
all origins, selections and default owners, unknown fields, malformed JSON,
duplicates and seeded coordinate extremes. The K token tape uses offsets
because lexical slices cannot live in records. The explicit continuation
stack follows the JSON depth limit. The local JSON reader, writer and
schema walk fill a gap in the merged base snapshot. UTF-8 and scalar
encoding use the vendored base text file unchanged. Benchmark 2,000
round trips of the omitted-origin value with a selection, comparing the
total length after full byte comparisons. Include buffer materialization.
