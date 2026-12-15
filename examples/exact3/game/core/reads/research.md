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
