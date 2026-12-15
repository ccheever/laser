# Roster study

Local decimal.lsrk adapts examples/decimal for the exact-num input path.
It retains 800 digits plus sticky state and lets the exponent grow beyond
the input length before clipping. That avoids allocating a shortened
string. K handles small integer output, truncation, floor and remainder
in place of exact-num and libm. The time domain bounds whole-day products.
The local UTF-8 reader duplicates the wire helper. Node supplies static
Unicode 17 data at build time, including Cased and Case_Ignorable.
K performs searches, full mappings, final sigma and output preflight.
The baseline will compare 100,000 parse_number calls per sample on four
literals, alternating order over five pairs after warmup. Compare bits and
report separate peak RSS. No performance conclusion about the full engine.

All 11 tests passed on the three arms and Wasm with 278/448 sites
approved per target, 170 residual. All 18 mutations failed. Rust matched
20,000 seeded rows, both case mappings and space checks over 1,112,064
scalars. Initial paired nanoseconds for Rust and K follow.

    73406708 54355291
    67473625 53378208
    70067542 50682334
    72070959 51858416
    72479250 47656000

Peak RSS was 2,490,368 and 2,129,920 bytes. The checksum was
13391066208533121968. K won these isolated pairs. No integrated claim.
