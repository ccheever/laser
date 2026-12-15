# Count unicode scalar columns

The first slice uses base snapshot 002 for UTF-8 where needed. Check the Rust
answer first, then time 10,000 calls per arm in alternating order. Pair zero
warms the code. Record elapsed nanoseconds and joint process peak RSS on Linux.
Storage is borrowed and the K function allocates no heap. This comparison
includes the ABI but excludes setup and cannot establish integrated parity.
