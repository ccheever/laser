# Test262 port observations

## Path selection

The first operation borrows a UTF-8 path for one call and neither
allocates nor holds a filesystem handle. The Rust sample exercises both
the positive paths and fixture exclusions. The explicit cases cover
staging, suffix and prefix boundaries. Rust str arguments provide the
UTF-8 guarantee at this boundary. Lean leaves a runtime bounds check
on the staging comparison. No error is represented as an empty path.
The selector alone says nothing about ledger equality or VM execution.

## Dependencies

The exact-js-test262 manifest is independent of the parent workspace.
It uses Oxc for syntax and static reference information, ibex3 to
compile, verify and evaluate, and plan and js/value for the public
engine traits. None of those operations can be credited to a runner
that only invokes them. No reviewer was requested under the lane fence.

## Metadata

Base 007 text.lsrk supplies Unicode decoding and whitespace. Returning
triples avoids borrowed record fields. A short workspace asks for retry
and the caller ignores all unpublished rows. The adapter still formats
metadata errors and owns Vec capacity. The Rust oracle compares full
metadata on generated strings and on every readable fixture. The three
build replay uses smaller cases with exact byte comparisons. Concurrent
development runs once used different ABIs in a shared scratch tree
(E0425 missing t262_parse and t262_opens_strict). Give each invocation
a separate overlay and regenerate its bindings.

The nine pairs in oracle/baseline.txt cover 500 scans of all 536 paths.
Medians are 4.81 ms Rust and 52.16 ms K with one ABI crossing per path.
Repeat Rust ranges from 1.77 to 63.75 ms. Peak combined process RSS was
2,670,592 bytes. Heavy scheduling noise and combined RSS prevent an
isolated memory or speed conclusion. Keep Rust in production.
