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

[observed] Raw and logical benchmarks use apps/forma-starter/app.contract.
Time 2,000 calls including allocation and release, in alternating order
after a warm batch. Check row counts and expose produced storage to
black_box. Repeat Rust after every pair as a noise control. Report
microseconds per batch, median paired ratio and range. A separate
trace build counts requested heap bytes at peak and allocation calls
with allocate-copy-free growth. This excludes stack, alignment waste,
runtime pages and compiler memory. K gets new conservative backing loans
per call. This is a boundary measurement, including initialization
and validation. Rust receives a str.

[observed] Before the evidence rule change, raw tokenization matched all
548,751 rows in 4,163 sources on native and Wasm. Six tests passed with
140/219 sites approved in the library. One mutation initially survived
because the following token kept its column when a BOM changed category.
The added direct tag assertion killed it. All six seeds now fail.

[observed] Base had text and numbers at the merged snapshot identified by
`vendor/base/SNAPSHOT` (Git object name, no release number published here).
Copied both unchanged. K uses base_scalar, base_validate, base_emit,
base_digits and base_read_decimal. The original UTF-8 trial came from
the line break example. The local decimal copy has been removed. The
join expands indentation in scratch. Reading a record field directly
as a range bound failed Lean cutpoint checking in nine functions.
Hoisting bounds into locals cleared those failures. See the reproducer
in the lane's BLOCKERS.md. The first 113-vector full replay checked
only raw rows. The revised replay compares the public logical results,
including exact UTF-8, numeric bits and diagnostics.
