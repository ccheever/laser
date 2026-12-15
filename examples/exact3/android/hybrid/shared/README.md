# Shared Android storage

See [the public API](../EXPORTS.md) for layouts and ownership.
The node store and its ABI use 107 K lines. The independent index
oracle compares one million seeded transitions with BTreeSet in 80
Rust lines. Its coverage includes high keys, duplicate streams,
binary search, resets, growth, simultaneous upserts and removals,
short outputs and retries. The adapter lends a contiguous word
array in 34 Rust lines. K alone edits the retained set.

The harness adds 149 K test lines, 38 JavaScript lines, 99 Python
lines and 15 shell lines. These are scaffolding. Run ./check.sh
here for the native and WebAssembly comparisons. The report is
under CARGO_TARGET_DIR/android_hybrid/shared/check. Run ./check.sh
audit to regenerate the recorded mechanical samples.
