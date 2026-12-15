# Layout lists experiment

## Constraint normalization

The workload is 512 sweeps of the captured and seeded spaces, with one warmup
of equal length per process. Report elapsed ns including the fixed-width input
and output conversions and full comparison against Rust, and process high-water
RSS in KiB. Alternate order over seven pairs and repeat Rust for noise.
Use median elapsed time descriptively. This measures a foreign call on the K
side. There is no performance adoption claim. Both use the same release inputs
and stack scratch. The host owns the input file, clock and verification.

The record has optional and nested fields. Native record imports at dc92ac9b
cannot carry it. The fixed join lets core share hint accessors and the vendored
unit arithmetic. Rust puts optional payloads behind tags. K zeroes inactive
payloads in the stored representation so equality and hashing agree.

The first 307 cases include 51 distinct inputs from 706 calls in 112
release tests and 256 generated cases. Native, forced checks, Pilot and
Wasm agreed. Six executable normalization mutants failed. The first
[raw samples](oracle/samples.csv) show median K 15.00 ms against 4.78 ms
Rust, with 2628 KiB median high water for both processes. This includes
conversion and call overhead, and work on the shared machine was noisy.
