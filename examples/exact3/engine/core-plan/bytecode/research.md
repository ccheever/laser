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

## Domain analysis

The first Lean gate refused cp_bytecode_valid with "function 17 failed
Lean cutpoint check". Binding both endpoints to locals passed. The
branch walker uses a stack of deferred right arms and one bit per
derive and depth. It rescans the byte ranges for decisions instead of
building a vector of decoded steps. This saves a body-sized loan at
the cost of repeated decoding on a deep branch. The limit remains 32.
The caller supplies transient backing. The domain owns publication of
the ordered value prefix and discards the entire branch on failure.
Slot writers retain their already observed prefix.

## Queries and dependency order

The local dependency queue follows exact-core demand/bindings.rs,
whose DependencyOrder has no provider in the merged core K work. It
records one edge per read, in order, and keeps FIFO readiness and join
tracking separate. Resource surface reads use a LIFO walk with derive
bits, two resource flags and an ordered unique UTF-8 result. Host and
runner name classification uses plan/semantics/sources.lsrk unchanged.
The new query ABI returns one body per predicate call batch. Rust
makes the external calls. The fixed command predicates execute in K.

The optimized driver first failed with "panic strategy abort ... incompatible"
and then "could not parse bitcode object file" (LLVM 23 versus Apple 21).
Matching the release profile with -Cpanic=abort and using rustc thin LTO
fixed linking. wait4 records the child peak RSS without the compiler.
