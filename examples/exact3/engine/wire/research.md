# Wire port study

At the first checkpoint 10,000 allocation decisions matched Rust, including
saturating multiplication. Lean approved 5/5 sites on both targets. Changing
the ratio to 63 failed the prefix test. The cap is computed without allocation.
The baseline will compare five alternating pairs of repeated budget operations
on identical seeded input with checksums and separate peak process RSS.
This measures the callable boundary, excluding file I/O and compilation.

The workspace command failed with "can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)".
The reduced workspace keeps the six packages unchanged. Offline resolution
initially lacked serde_json 1.0.157. One Cargo fetch supplied the missing
registry entries. The first native test failed with "ld64.lld: error: could
not load TAPI file" and "unknown architecture" for arm64e.x1-macos.
Selecting the system linker works. Static archive generation reported
"ar: illegal option -- D". Compile emitted C directly with contraction off.

The tracker matched 30,000 post-call snapshots. The Rust public counters
were read directly. Bytes and depth were reconstructed from accepted calls.
Two initial mutations survived (the multiplication guard and item clamp).
A 127-byte cap with two bytes left and two items with one byte left isolate
them. One million default check_alloc calls per arm gave the following
Rust/K nanosecond pairs with 694111 acceptances each.

    840000 1337417
    840542 1351208
    821166 1295667
    832208 1358042
    835125 1323667

Peak RSS was 2064384 bytes for both processes. K was slower in all pairs,
with an external ABI call versus inline Rust. Neither path allocates per check.

The K table reader targets the bare keys, single-digit ids, quoted arrays
and ASCII of the pinned table. K generates field layouts in place of Rust
struct source. The ES reader template preserves the literal from build.rs.
A byte comparison covers the whole generated ES module. A loop over span
fields failed with "generator.function 4 failed Lean cutpoint check".
Binding both endpoints locally restored certification. Generator Lean
approved 189/218 on both targets, leaving 29 runtime checks each.
