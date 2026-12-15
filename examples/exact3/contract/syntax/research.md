# Contract syntax observations

[observed] The first slice runs the unit checks extracted from
`llp1223_single_lexer_brace_newlines` and 1,022 comparisons including
empty, malformed suffixes and seeded words. All passed after replacing
a variable needle to `eq_at`. Before that change all three test arms
returned false for the fixture. The emitted C used a zero-byte constant
needle. The lane blocker report contains the standalone failure. The
seeded px to zz mutation failed in all arms. Four Wasm queries matched.
Lean approved 6 of 10 sites, leaving four runtime checks. The compiler
requires `laser_` on exported Wasm symbols. The Rust oracle needs the
workspace toolchain and Cargo's actual dependency output paths.

[inferred] Keep a byte loop for nonliteral equality. No production
adoption follows from a table lookup. The baseline workload will be
full scans and tokenization of the same UTF-8 Contract source on each
side, with matching result checks, an untimed warmup, alternating
timed pairs, a repeated reference and peak live allocation measurements.

[observed] The pin's Rustdoc JSON (including private modules) identified
103 public structs, 45 public enums, 314 variants and 927 fields including
private fields of those types. K requires fieldless sum tags. Payload
records plus case tags compile together, including parser and expansion
scratch types. C rejected the Rust field name `default`, so K and C
keywords carry a trailing underscore. A test constructs an expression
payload and a token containing the corresponding occurrence. This does
not exercise parser construction or lifetime. Declaration-only rows
remain untouched for behavioral coverage.
