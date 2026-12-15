# Image port study

GIF borrows input synchronously and returns a packed optional pair.
The first replay takes the original private decoder and its fixture
constructors straight from img_dims.rs. It checks GIF prefixes and
rejects the one-byte offset mutation. The other formats and policy
remain Rust at this checkpoint. The benchmark will cover the full decoder.

## Full headers

The 1,082 headers cover all original decoder examples, byte truncations,
all marker values and SVG whitespace, quoting, tolerance and the 8 KiB
boundary. All matched on native, forced checks, Pilot and Wasm. In a
million native comparisons Rust panicked 23 times at non-character
slice boundaries. K reserves u64::MAX for this distinct outcome.
The generated comparison checks that sentinel via catch_unwind.
Validated prefixes, Unicode spaces, base-10 parsing and decimal printing
come unchanged from base 006. Byte scanning uses offsets over one loan.

Five alternating pairs in baseline.json measured 2,164,000 calls each.
Median Rust 51.8 ms, K 273.4 ms including its ABI. Peak child RSS was
10,752 KiB on both sides and includes harness startup. This is noisy
process memory, with no isolated stack or allocation measurement. K is
slower on every pair. No production replacement or parity claim.
