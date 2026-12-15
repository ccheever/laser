# Origin engine study

## First workload

Measure one-based field numbering on a fixed 1,024-place array, 256
passes, alternating order across eleven pairs. Require equal checksums.
Record elapsed nanoseconds including generated K binding overhead, plus
the live input and scratch sizes. Rust uses the exact const function from
the pinned tree with rustc -O. K uses the release library. Both borrow
4,096 input bytes and have zero per-lookup heap allocations. No inference
about whole-engine performance or parity follows from this microbenchmark.

The exhaustive clock byte comparison checks the three flags independently.
The field domain ends at u32::MAX - 1. The extra ABI probe expects an
overflow trap for u32::MAX. This is outside the admitted field domain.

[Raw samples](oracle/field-baseline.csv) give median 123,166 ns Rust
and 205,125 ns K per 262,144 lookups, with two large K outliers. Each
checksum was 33,779,200. Memory figures above describe payload sizes,
not process RSS. Rust can inline a constant function. The measured
K path crosses an ABI for every place.

The first rustc invocation failed with E0463 when artifact search paths
included only rlibs. Including proc macro directories from Cargo's JSON
fixed the link. Two three-arm test groups cover 294 vectors. Three
deliberate result changes were refused. One residual check guards addition.
