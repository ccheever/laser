# Borrowed schedules

## Paired depth scan

The release benchmark times 262,144 selections from 243 five-pass
schedules. It rotates three arms, drops three warmups, keeps 21
triples and compares every digest. K was 4.81% faster (paired median,
bootstrap 95% interval 3.59 to 7.84% faster) than the source expression
on minimal schedule records. It was 18.58% slower (10.99 to 19.62%
slower) than optimized Rust given the same byte flags. This is a
kernel comparison. Packing the flags and resolving names are outside
the timed loop. The original loop needs no temporary array, the two
flat versions read five additional bytes per schedule, and none of
the measured loops allocate. The integration has 32 bytes of stack
scratch and falls back to a heap vector for larger schedules. Retain
shipping Rust.

## RFC candidate for bounded integer expressions

The portable verifier rejected indexing by i % 2 and adding two
zero-extended u32 values. An explicit guard and a documented
wrapping addition resolve these cases. The guard is unreachable.
Track modulo ranges for nonzero constants and widened operands
through expressions. Verify both targets keep the bounds proof,
reject a zero divisor and preserve wrapping only where requested.
The next comparison should also test two cursors over the same
attachment table, with no copied flags or escaped borrows. Astra
6.3, Fable and Neon remain open under the lane rules.
