# Presentation reads experiment

## Clock slice

[observed] The unmodified release crate and the Waiting setup in
tests/before.rs supplied two first deadlines and a shared second deadline.
The six steps include a repeat. Additional thresholds exercise zero,
the 32-bit boundary, u64 maximum and a deterministic generator. All 252
predicate results matched under the native ABI and in 16 three-arm tests.
Changing strict comparison to include equality failed. This isolated
measurement excludes scheduling and recorder cost. A scalar predicate owns
no heap. The initial paired process peaked at 2304 KiB including simulation.
See [raw pairs](clock.csv). The spread on this host precludes a speed claim.

[observed] The first harness build reported E0463. Cargo placed artifacts
under build subdirectories. Reading the JSON artifact paths fixed linkage.
The components macro also required CARGO_PKG_NAME in the rustc environment.

## Dependency recorder

[observed] The test-only unit beside read_routes.rs drives private Recorder
and Read in a scratch copy. Its 11 batches contain 537 operations and
ordered snapshots of both banks. A query builder alone left the dependency
list unchanged. Acquiring its iterator added the Value then Filter columns.
Seven fault masks suppress observations independently. Stale generations
stay outside the inline mask. The remaining batches include sparse masks
and deterministic mixed operations. The replay uses the landed World
allocator and a Transform as the presence carrier for the two-entity
fixture. The store supplies type-specific values in integration.

[observed] Matching the recorder snapshots alone missed one boundary.
Changing the spill limit from > to >= passed six tests because slot 4095
needs 63 spill words and the test loan had 64. The private exact-spill
case exercises two words with slot 191, then refuses 192 without changes.
The first integration run passed 186 unit tests but the suite returned
`558 passed; 1 failed; 17 ignored`. The registration test printed
`error: Bun 1.3.14 is older than the pinned Bun 1.4.5`. The adapter check
now selects the installed packageManager pin from the Exact3 checkout.
