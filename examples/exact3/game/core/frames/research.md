# Frame experiments

The primary baseline times 2,000 copies, orders, deduplications and
full result checks of two ascending 500-index runs overlapping by 250.
Alternate arm order and keep the first pair cold. See bench.csv.
The K specialization uses in-place heap sort for unordered u32 targets.
The stable key and permutation scratch in game/data serves arbitrary
types. Equal target indices have no separate identity. The Rust arm
uses the actual shared sort and reusable scratch. Both reuse a Vec of
1,000 u32s. K uses no extra heap. The initial paired process peaked
at 2,304 KiB on Linux. Compiler, allocator and boundary effects are
combined and shared machine noise is uncontrolled. No parity claim.

The first harness link failed with E0463 for exact_game_core because
Cargo put dependencies below build directories. The harness now reads
artifact locations from Cargo JSON. A piped diagnostic also hit a broken
pipe when head exited. The recorded checks capture full output.
