# Attribute lowering study

The first workload is 900,000 is_div calls, six alternating pairs on the
same nine tags. oracle/baseline.json records elapsed nanoseconds and peak
process RSS for each invocation. Rust inlines the original predicate. K
includes a generated ABI call. Both accepted 300,000 names per sample.
The initial K samples were slower. RSS includes launcher high water and
cannot resolve an allocation difference here. Neither predicate allocates.
The workload isolates a name test and gives no integrated speed estimate.
Shipping Rust remains in place.
