# Origin start observations

## Unix path slice

Measure eleven alternating pairs of 50,000 successful directory constructions
for the same absolute Notes base and 64 hex bytes. Record elapsed nanoseconds
and total allocation and reallocation requests and requested bytes per arm.
Include ownership of the returned PathBuf and its destruction. The counting
allocator adds contention-free atomic increments to each allocation, so
these samples are a baseline only. No shipping replacement decision.

K preflights the complete write, borrows an opaque Unix base and accepts
ASCII hex only. It reuses sapi_copy from store/api. Separate the short
buffer status from the two Rust failures. Input is immutable even when
the output must be discarded. The directory and layout graph examples
informed the owner split. Neither supplies a filesystem path operation.
