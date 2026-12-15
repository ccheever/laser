# JS Intl port study

The lane pins are in evidence.json. The reference has four inline tests.
The first 27 fraction cases include all four inputs from the defaults
test. Three source edits changing decimal, percent and compact defaults
failed the Rust vectors. This pure projection has no allocation or
verification sites. It says nothing about precision of decimal conversion.
The example target in scratch appends a harness to the exact private
module source and links the unchanged library for public entry points.

## Decimal preparation

Base snapshot 002 number.lsrk supplies the internal shortest digit routine.
Joining it unchanged lets K request even ties without writing and parsing
a scientific notation string. The scale is applied to the decimal point
before rounding, with 660 stack digit slots and a separate 20-byte
significand. The API covers the scales used here (0 and 2). The oracle
includes all ten percent examples, raw extremes, NaN and infinity refusal,
padding to 255, carry and negative zero. The three inline catalogue tests
are represented. Scalar option equality is for well-formed encoded options.

[Raw paired samples](oracle/bench.txt) use 20,000 conversions to owned
UTF-8 strings per sample, optimized builds on this Linux host and a Rust
control after each pair. The first pair warms both arms. Median K time was
5.56 ms against Rust 3.27 ms. All nine pairs were slower in K. The 2,504
KiB high-water RSS includes both arms, allocator and harness. The binding
copies into a String and checks UTF-8. This cannot isolate kernel cost.
Keep shipping Rust.
