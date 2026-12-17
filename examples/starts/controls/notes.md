# Timing controls

Two independent Codex sessions each received the public semantics,
the accumulation problem and the ABI. Each wrote its own code and
differential tests. Neither inspected the other controls or entrants.
The common evaluator supplies independent answers.

For both controls the host provides initialized, live, naturally aligned,
non-null storage even when empty. The lengths are accurate u32 counts.
Edited regions are disjoint from every other argument, reads may overlap.
Each function checks its own task-specific conditions. Neither control
uses allocation, recursion or unbounded stack. Neither has a machine
proof. See the [brief](../brief.md) for failure and partial-write rules.

Rust uses raw pointers, unsafe NEON intrinsics, paired 128-bit operations
and a change mask reduced once per pass. The C wrappers share private
implementations with the composed caller. The Arm64 control skips the
first row's unnecessary reads of defs, keeps the decoded word in x9,
unrolls four original words with ordered failure tests and uses NEON
for the solver. It may read ahead inside the supplied buffer. Rust
has no x9 requirement. Both use the same dense pass algorithm. These
are achieved times for two implementations, with different tuning
choices and no claim of optimality.

Run from this directory on an Arm64 Mac with the toolchains in the
[parent guide](../README.md).

```sh
out=$(mktemp -d)
rustc +1.99.1 --edition=2024 -O -C panic=abort -C codegen-units=1 --crate-type lib --emit=obj rust.rs -o "$out/rust.o"
clang -O2 -Wall -Wextra rust-test.c "$out/rust.o" -o "$out/test-rust"
"$out/test-rust"
clang -O3 asm-test.c expert.s -o "$out/test-asm"
"$out/test-asm"
```
