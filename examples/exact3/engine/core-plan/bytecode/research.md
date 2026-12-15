# Bytecode port research

## Instruction scan

The named baseline is a 256-instruction mixed body (Number, Str,
Command, Return repeated 64 times). Time 2,000 complete scans per sample
with the same six scalar fields folded into a wrapping checksum. Compare
optimized Rust and release K through its native ABI, alternating order
after warmup. Keep all seven pairs, count the caller's fixed scratch
bytes and record process peak RSS. This measures a synchronous boundary,
including copying the K instruction window and folding it in Rust. It
does not measure whole-plan admission or establish shipping parity.

Vendor files are unchanged. The join selects ce_instruction and its
constants from core-eval. CpInstruction and CpLiteral come from the
frozen schema. Raw u64 payloads avoid float canonicalization. The Rust
harness links exact-core-plan and includes the private source unchanged
to observe instruction counts, order and errors. The test profile sets
external dependency optimization to zero for both reference and overlay
to bound cold build time on the shared machine.
