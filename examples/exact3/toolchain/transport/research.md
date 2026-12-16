# Transport port observations

## Baseline

The inherited graph implements transport policy, worker scheduling,
bounded reads, decoding, head verification and archive callbacks.
It borrows storage and returns offsets. LLP 0041#what-the-ports-taught-us
and LLP 0041.004#one-decision-before-verification motivate separate
progress and publication, u32 indices and u64 sizes. The shared API,
trust, base and storage implementations come from the lead's graph.

Run `./check.sh bench` for seven alternating pairs with a second Rust
process as a noise control. Each process runs a million calls over
eight labels and accepts 500,000. The median elapsed times in
[the raw run](oracle/bench.txt) are 60.55 ms for Rust, 13.71 ms for
K and 71.33 ms for the Rust control. Median peak process sizes were
5,996,544 and 5,963,776 bytes for Rust and K. Rust splits the version
into a vector while K scans borrowed bytes. Process RSS includes
the linked program. These samples on a busy machine show wide
variation and establish no shipping performance claim.
