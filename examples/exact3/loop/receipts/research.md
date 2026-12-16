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

## Keys, control paths and history

The native parser comparison uses the pinned cargo_packages,
option_values and partial functions. history_ref runs the original
History::load against a process double and records old-object reads.
It omits serde derives. The one-million-case generator for each parser
passed. It composes quoted commands, segment separators, option forms,
empty names, multibyte paths, malformed records, duplicate diffs,
deletions and first-parent log fragments. These are correlated seeded
cases. The histories are short. Empty and invalid replies have separate
state tests. The control map imports shared/unit_controls.lsrk and
borrows catalog counts. The adapter still builds the TOML projections,
provides old and new readings and materializes maps for Rust consumers.

The fixed suite passed 190 tests on each arm. It includes 40 components,
54 qualification, key and tool contracts, 91 grammar cases and five
projection and state tests. The last five are K-only and cannot establish
agreement with an independent caller. See oracle/grammar.tsv and
oracle/contract.json. Fields in contract.json come from Rust.
