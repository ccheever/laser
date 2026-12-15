# Tiles experiment

The first slice uses raw f64 bits, including both neighbours of the
one-way threshold and NaN. The reference links the release library.
Both the strict comparison and dropped direction faults fail. The
paired crossing loop in oracle/baseline.txt includes scalar ABI
overhead, uses a shared input vector and needs no per-call allocation.
It says little about a whole sweep. Keep shipping Rust.
