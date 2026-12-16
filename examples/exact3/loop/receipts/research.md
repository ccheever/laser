# Receipt projection study

The component boundary uses the shared K tree digest and snapshot 007
digest and text. The adapter will lend a byte buffer for length framing,
release it after hashing and retain the 64-byte result. The original
streams the length and bytes into sha2. The K loan adds one allocation.
The host still owns the decision to publish a passing receipt. No code
from piece-table is called by the two Rust modules.

The test oracle adds a test to a disposable library root and calls the
unchanged private receipt module. The three Laser arms compare actual
digest text with the recorded Rust answers. The Wasm driver separately
checks that short loans publish nothing, including a one-byte shortfall.
The seeded change replaces the single part length with zero. A Lean build
alone cannot distinguish that empty message from the intended one.

The ordered projections use the reservation discipline of directory.lsrk
and layout_graph.lsrk. No tree implementation is copied from either.
The source path assertion in key_compatibility.rs covers the Rust sources,
so the adapter must leave those files available to include_str!. It cannot
establish compatibility of the K code by hashing those Rust files.

In seven alternating pairs of 60,000 calls (oracle/bench.csv), median
time was 8.18 ms for release Rust and 37.22 ms for K including its ABI
and UTF-8 validation. Peak RSS via wait4 was 15,892,480 bytes in every
process, consistent with an inherited launcher high water mark. That
measurement cannot resolve the extra K loan. The slowest and fastest
pairs differ substantially. This gives no reason to replace shipping Rust.
