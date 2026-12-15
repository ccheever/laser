# Readback, picking and geometry

## Results

The 105 vectors passed optimized native, forced sanitizer, Pilot and freestanding Wasm. Fifteen mutations failed. Lean approved 178 of 362 sites per target, leaving 184 runtime checks. The reference and overlay passed eight cases each. All eight test threads entered K, including the readback round trip. Playtest passed 19 tests with three observed K callers. A GPU test may return early without a device, so the trace alone cannot certify a physical device run.

## Boundaries

K controls codec validation, range refusal precedence, next IDs, ordered owner keys, translucent traversal, size and format checks, scan bounds, tie ordering and viewport rounding. Ranges are five u32 words each. Each owner row has four words and indexes discriminant, big-endian scope or entity words and instance bytes. This local flat index substitutes for KeyMap. Linear search costs more for large tables. A scalar base sort cannot express the variable-length multi-field comparison. The host grows the loans and retains typed records, validated Rust str producer names, Rc keys, IdError payloads, predicates and LookReport traversal. ABI lengths restrict individual loans to u32. Arbitrary external record arrays are outside the checked Rust boundary.

The rasterizer performs perspective-correct alpha lookup and reversed-depth tests with inclusive ties. K plans the operation sequence, allocates handle indices and writes shader and buffer data. Rust retains the concrete GPU command constructors and resource descriptors, the scene list and vertex marshaling. The unmodified core, data, render-core and device K sources were copied through integration revision 4c2a6677. They lack a compatible complete Frame and LookReport interface. The build uses local row, mesh, mask and command representations. The integer import facility cannot pass record results or the float projection record between modules.

The Wasm linker rejected a checked u64 product with undefined symbol __multi3. A division guard could be optimized into that same product. idp_size uses two 32-bit limbs and checks the high word before combining. Raw f32 arithmetic uses typed locals where a constant could promote the native expression to double.

## Limits of the samples

The harness harvests each original geometry setup and compares whole-image rolling ID digests. The large tiny-w fixture checks a zero digest and that no triangle reaches the small replay scratch. The frame vectors compare command counts, byte lengths and header digests for baked and source shader paths, plus readback tags. The tests cover typed validation and reports through the mixed ABI. Full device commands, every error payload and all report inputs have yet to be compared on all three arms.

Eleven pairs in oracle/bench.txt cover 100,000 ID encodes each. The Rust median was 55,041 ns and the K median was 84,167 ns including the ABI. The shared process reached 1,949,696 bytes maximum resident size. This does not measure raster throughput or independent heap use.
