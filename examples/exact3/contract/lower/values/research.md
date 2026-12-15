# Values port study

The primary microbenchmark compares optimized Rust and K on the same
sequence of target strings, checking a count of admitted values. Alternate
order across paired samples. Record raw elapsed nanoseconds and process
peak RSS. Startup, allocator high water and ABI costs limit any comparison.
Keep shipping Rust. See LLP 0041, Parallel handoff, and LLP 0041.004,
One decision before verification, for the ownership and width choices.

The target predicate passed 67 recorded inputs on three engines and Wasm
and one million generated native comparisons. Changing the lower bound
for decimal digits rejected window-0 and failed two test batches. The SDK
linker recovery is in the lane BLOCKERS.md. The first standalone run
used 2,588,672 bytes peak RSS for the combined process. K validated UTF-8
at the ABI and was slower than Rust on already typed strings.
