# Values port study

The primary microbenchmark compares optimized Rust and K on the same
sequence of target strings, checking a count of admitted values. Alternate
order across paired samples. Record raw elapsed nanoseconds and process
peak RSS. Startup, allocator high water and ABI costs limit any comparison.
Keep shipping Rust. See LLP 0041, Parallel handoff, and LLP 0041.004,
One decision before verification, for the ownership and width choices.
