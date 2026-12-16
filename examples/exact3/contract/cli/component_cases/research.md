# Component acceptance study

## Encoded growth

The original fixture generator at 50 and 400 uses produced 4,011 and
20,811 bytes with sharing, 26,816 and 201,669 inline. K consumes the
lengths and applies the same saturating growth test, including the exact
22,400 byte boundary. The strict comparison fault lost two vectors.
The fixture authoring, lowering and encoding remain Rust work.

[Raw paired samples](oracle/baseline.txt) include one million predicates
per timed arm and one shared process RSS high-water mark. Time varied
substantially across rounds. No performance conclusion follows. K needs
no allocation for this predicate. The FFI status check is timed.
