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

## Plan selection, catalog and first integration

The observer rebuilds a disposable copy with read-only taps on the Rust
paths. The taps capture the normalized schema and the Rust descriptor,
selection outcomes, site offsets, turns and next-page checks. Repeated
projections are deduplicated after capture. This compares decisions and
record contents, not complete per-session traces. The first mixed run
passed 177 origin and five development tests. It left the rest of the
session in Rust. Catalog SHA-256 and UTF-8 validation use the unchanged
collection-api lib and digest files. All direct dependency K sources are
snapshotted under vendor from 57ddbe47c, excluding tests, harnesses and
transitive vendor trees. Engine API includes the images and collections
doors. No generated bindings are tracked.

The schema transport is private. The Rust projection uses the plan's
row_field rule, flattens field, entity and enum names, and lends one
buffer. K computes the digest parts in order, stable shape id, collection
id, field numbers, optionality, signed keys, projection and source.
Only well-formed admitted plans may use this transport. The adapter still
allocates the Rust descriptor mirror and leaks it for the static return.
Digest code uses private fixed arrays and no heap. Pilot replay includes
the wide 200-field declaration. A Rust compile failure E0463 with a
dependency-only search path was fixed by making the generated binding
rlib visible to the direct caller. The original unsafe-code ban stays.
