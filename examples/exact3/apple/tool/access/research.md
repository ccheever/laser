# Access fixture study

## Workload fixed before measurement

Compare creation of an owned resident socket file name for every fixture
and PID in socket.jsonl. Use the original Rust format expression and the
release K writer with one caller-owned Vec. Both publish an owned UTF-8
string, check all bytes before timing and drop the result on every call.
Exclude temporary directory lookup and filesystem actions. Use nine pairs
of 2,000 passes in alternating order, measured in nanoseconds with the
Rust global allocator counting requested bytes and allocation calls. Include
a repeated Rust control. This shared-host baseline cannot qualify a release.

## Socket results

The first run matched 30 names on three native arms and Wasm. A separate
test refused malformed UTF-8. Base 007 supplies validation and decimal
formatting. For 60,000 names each arm made 60,000 allocations. K requested
2,100,000 bytes and Rust 2,400,000. The first baseline's medians were
2.48 ms K and 2.65 ms Rust. The repeat control moved substantially, so
this does not establish parity. See baseline.json for raw samples.
