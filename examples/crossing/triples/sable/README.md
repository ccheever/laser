# Sable Rust implementation

Darwin arm64, Apple M5 Ultra, rustc 1.97.0 (2d8144b78), LLVM 22.1.6.
Run these commands from this directory.

```sh
rustc --edition=2024 -Ctarget-cpu=native -Copt-level=3 -Cpanic=abort --crate-name sable --crate-type=lib --emit=obj=rust.o,asm=rust.s rust.rs
cc -std=c11 -O2 -Wall -Wextra -Werror test.c rust.o -o test
./test
nm -g rust.o
size -m rust.o
```

The three entry points use the brief's C structs by value. Nonempty
ranges must be live, initialized, u32-aligned arrays that stay unchanged
for the call. Each input may overlap any part of the other. Empty ranges
may use null. There is no heap allocation, mutable global, external
runtime call, padding requirement or inline assembly. All lengths count
words. A u32 length and its byte extent fit the 64-bit address arithmetic.

## Implementations and observed code

- `sable_plain` validates length equality and divisibility by three before
  a scalar Rust loop. Both factors widen before multiplication. The sum
  wraps. LLVM emits a 16-word main loop with four independent NEON
  accumulators, a four-word cleanup loop and a final scalar loop.
- `sable_score` validates both inputs and returns zero for fewer than three
  valid words. It calls the same always-inlined plain implementation on
  the first three words and then on both suffixes of length a.len − 3.
  Both calls must succeed by construction. LLVM specializes the first
  call to three scalar products and keeps a divisibility check on the
  suffix. The long loop starts 12 bytes into each range.
- `sable_tuned` handles a single triple directly after checking equality.
  On longer valid inputs it computes the unweighted sum starting at the
  original base and adds three additional copies of the DC contribution.
  This reads the first triple twice and preserves any existing alignment.
  Each 16-word NEON block uses four load pairs, eight independent widening
  multiply-accumulates, a decrement and a branch. The low four bits of
  the word count choose complete 8/4/2/1-word groups for the tail. The
  separate accumulators trade more setup and reduction for shorter
  dependency chains. Reassociation is exact modulo 2^64.

The object has 1,300 bytes of text (380 plain, 432 score, 488 tuned).
The emitted functions have no stack frame. The NEON implementation
assumes this target and the generated code observations depend on the
toolchain. The C test linked directly to this object printed `sable OK`.
It checked a scalar reference for 0–511 words and all five requested
primary sizes, with mismatches, null empties, partial and full aliasing,
offset starts and all-ones overflow. The smoke test checks results only.
No timings or relative speed claims are included.
