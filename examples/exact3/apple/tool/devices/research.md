# Device port observations

The first checkpoint covers interactive launch PID extraction. The
36 Rust answers include both embedded test inputs, last-colon precedence,
reverse fallback, unsigned bounds, whitespace and 16 seeded lines. K
borrows a byte window and uses base 006 for UTF-8, whitespace and decimal
parsing. It allocates one local word for conversion. No host calls.

The rule for the first timing baseline is the median wall time for
360,000 calls, with six alternating process pairs, identical ordered
input and a checked sum. See oracle/baseline.json. Rust took 14.05 ms
and K 40.12 ms. Peak process RSS was 1,982,464 and 1,998,848 bytes
respectively. The native Rust benchmark compiles the exact original
function at -O. K includes the ABI call and text validation. The
measurement includes process noise, lacks a noise control and says
nothing about an integrated simulator launch. Retain shipping Rust.

A first harvest failed with JSONDecodeError on U+0085 because Python
splitlines treated data as a line terminator. Splitting on LF keeps that
case intact. The three native arms and Node's Wasm runtime then agreed.
