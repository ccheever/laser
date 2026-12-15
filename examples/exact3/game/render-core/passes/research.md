# Depth keys and validation

A first run accepted the wrong sign at 0x80000000. The only inputs
with the minimum base lacked a matching unsigned index span.
Add the span from 0x80000000 to 0x80000004. The first post replay
also collapsed an internal encoded-only refusal and u32::MAX
during final validation. Check the internal outcome separately.
These two changes now fail independently. The grid comparison
at equality is equivalent as recorded in mutation-survivors.tsv.

## Optimized comparison

The paired.csv rows cover 262,144 key evaluations each. There are
three warmup triples and 21 measured rotating triples. Each result
includes the moving flag. The K call is 23.67% slower than the
shipping expression (paired bootstrap 95% interval 18.50 to
23.72%) and 4.21% slower than the checked, non-inlined flat Rust
slice version (2.19 to 4.35%). Each loop uses prebuilt inputs,
no heap allocation during timing, and a digest. The flat inputs
are 64 bytes per view and 24 per pair. The adapter must construct
these buffers too. The timings omit sorting and construction,
so cannot establish a whole-frame improvement. Keep Rust.

## RFC candidate for borrowed fixed arrays

Allow length proofs on fixed-array loans to carry through an
exported call without rebuilding the array or checking the length
again. Keep checked entry points for dynamic callers. Compare a
batch operation with a single pair and the inlined Rust expression,
including the cost of packing, the first moving bit and signed-zero
ties. The local-only lane leaves Astra 6.3, Fable and Neon open.
