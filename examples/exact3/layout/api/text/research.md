# Layout text study

The first slice takes the six lines passed to the encoding closure in
line_records.rs and twelve seeded rectangles. Bounds uses raw coordinates
and allocates no heap. Replacing used width with height fails all three
arms. This establishes no claim about line encoding or interned storage.
The oracle needs rustc from the Rust checkout and every rlib directory
reported by Cargo because the two checkouts select different compilers.

## Shaping

K owns the paragraph allocation directory, slot reuse and byte storage within
a loan, construction, validation, size tags, scalar hashes, request comparison,
deterministic shaping and fallback. Snapshot 002 text.lsrk is unchanged.
The session provides memory. A full or fragmented loan can refuse and the
caller can grow it before retry. Provider dispatch uses explicit actions.
Debug formatting delegates str quoting to the sink. User-defined shapers are
external. Native-only record imports cannot carry the nested shared records
or satisfy the standalone Wasm build, so both targets use the lead join.

[Raw pairs](oracle/bench.txt) show construction and destruction of a 352-byte
paragraph 10,000 times including backing allocation, after one warm-up pair.
Rust from &str reserves 352 bytes plus Rc and String metadata. K receives
352 zeroed bytes and uses three u32 directory words plus local temporaries.
Both paths check the same accumulated hash. The Rust control repeats the
Rust side after each pair. The median was 9.21 ms Rust and 14.21 ms K.
K pays for UTF-8 validation, zero fill and the binding. No attribution
or adoption claim follows from seven pairs on a shared machine.
