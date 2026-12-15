# Session evidence

The first slice harvests the exact stateful component and the delta
sequence from tests/state.rs. The other input is apps/hello. The oracle
boots the real Rust session on both paths and compares launch errors,
raw clock bits and presence of mounted state. It exercises negative
and nonfinite deltas, the exact clock limit, 50 seeded increments and
parent slot generation reuse. The K owner stores its own clock and
attachment map. Its linear search differs in cost from the Rust map.
The input needs_session remains admission's responsibility. The K
selection bit gates that decision. A full graph mount is outstanding.

The first 183 operations across 19 traces passed the three arms. Nine
initial source mutations were refused. There is no integrated session
claim. The Rust executable and fixture extraction only collect vectors.
