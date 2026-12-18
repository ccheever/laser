# Coral Arm64 kernels

Build and run in this directory on macOS.

```sh
clang -arch arm64 -c coral.S -o asm.o
clang -arch arm64 -O2 -Wall -Wextra -Werror check.c asm.o -o check
./check
```

All three entries use the brief's Darwin C ABI. The inputs must be live for their stated lengths and need only word alignment. They may overlap. Empty slices can be null. The assembly only reads inputs and uses caller-saved registers, with no stack frame or external calls. It needs baseline Arm64 Advanced SIMD.

* `coral_plain` uses a scalar three-word specialization, then a general path with eight widening NEON accumulators and a 32-word loop. Any 1–3 trailing words are scalar.
* `coral_score` manually inlines plain on the first three words and on the remaining slice. The outer validation proves both inner lengths are valid. It folds the DC term into the scalar subtotal with a two-bit shift. Peeling one word from odd suffixes restores original alignment for lengths divisible by four.
* `coral_tuned` computes the full ordinary dot and adds three more copies of the DC result. The first triple is reread on the general path. The wide loop preserves the original alignment and carries sixteen independent accumulators. Small or less common tails use the shared worker.

The inverse of three modulo 2^32 is -0x55555555. The unsigned quotient candidate must be at most 0x55555555, so multiplying it by three cannot overflow. This proves divisibility for every accepted length. All lengths use 32-bit unsigned arithmetic, with address offsets extended before scaling. Products widen before multiplication. Sums wrap modulo 2^64.

On Apple M5 Ultra with Apple clang 21.0.0 the scalar reference agreed for every word count from 1 through 4100, plus 12288 and 98304, including invalid and unequal lengths. Tests include null/empty inputs, identical and shifted slices, protected pages at both ends, read-only inputs, and runs of UINT32_MAX. The tests do not exhaust the 32-bit length domain. No local timing comparison was performed.
