# Root integration study

The first 818 prefix cases compare exact bytes, status, position, error
offset, shape tag and inline declaration. They use the core manifest's
vendored Data reader and codec. Both targets verified the same join.
The replay covers scripted Drift inputs, literal acceptance values,
all Player values and a seeded Tick sample. Rust owns the test games,
generic interfaces, host Writer allocation and Reader storage.
Mutation, performance and integrated evidence are pending.

## Data, constants and adapter

Math's typed-token pass and shader_text run in Wasm at build time. Its
3,536-byte output on the Motion and Math definitions matches Rust's
constant. The private projection uses just the text half of shader_fns
because the arithmetic prelude requires GM_RIGHT_TIE for min and max.
No comparator is executed while composing shader text.

On the developer machine the nine alternating pairs in
[the samples](oracle/samples.json) gave median 5,347,875 ns K with
the Rust ABI and 2,450,792 ns Rust for 500,000 Tick round trips.
Median whole-process peak RSS was 1,671,168 bytes for both. Each child
warms up with the same workload. Both reuse a Rust writer and construct
a reader on each iteration. The K path includes two calls and an
eight-byte staging buffer. No parity claim or allocator attribution.
