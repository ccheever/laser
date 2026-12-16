# Store web A research

## Checksum baseline

[observed] The first independent replay of the A prefix passed 84 split
CRC vectors in all three arms and on Wasm. Both targets approved 461 of
737 Lean sites. The initial benchmark in [oracle/bench.txt](oracle/bench.txt)
measured 4.778 ms median Rust and 4.867 ms K for eight 1 MiB inputs.
The repeated Rust median was 4.818 ms. The combined child peak was
10,752 KiB. Both paths reuse one allocation and return a scalar. The
process peak includes runtime overhead and cannot isolate either kernel.

[inferred] These shared-machine samples do not establish parity. The
measurement exercises the IEEE eight-byte loop on x86-64. It says
nothing about multipart overhead, CPU instructions or store latency.

## Partition fixtures

[observed] The expanded Rust collector uses the unchanged crate dependency
and private format module. It reads the pinned SplitMix64, head and layout
constructors. The first 287 tests agreed across all four executions.
The crate's cases cover duplicate generations, a damaged newest root,
missing head slots, 136 and 137 files, an unhydrated list, 2,408 short
CRC slices and two 1 MiB slices. The large inputs use the same generator
in 1 KiB windows. K has no persistent loan between windows. The replay
also includes the first difference from the seeded CRC-32C substitution.
The fixed input tests alone leave many private capacity guards untested.
