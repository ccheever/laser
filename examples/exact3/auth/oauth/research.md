# OAuth port study

## Identity

The first slice compares 35 Rust answers including the test collision pair,
UTF-8, NUL, empty strings, SHA padding transitions and lengths crossing a byte.
Two private tests cover malformed UTF-8 and short output. A mutation removing
the length prefixes fails all 35 oracle checks. Lean leaves runtime checks
(see evidence.json). The framing loop streams into 64-byte blocks with u64
positions and no heap or pre-concatenation. Base 005 supplies SHA compression,
hex and UTF-8 unchanged. The borrowed array follows the explicit write and
publication convention in LLP 0037. No change to the compiler is proposed.
