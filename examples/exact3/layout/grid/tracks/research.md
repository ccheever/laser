# Grid track study

The first join reused the grid snapshot of layout/unit. The stock grid
fixtures produced 3,529 distinct arguments to unit. Compact byte batches
kept Pilot and both native builds on the same vectors. Replacing the
saturation with a narrowing cast failed replay. This only tests the
conversion. Rust still owns the solver that supplies its inputs.

Fraction arithmetic uses signed two-limb weights. The cast to binary32
rounds directly using the guard bit, discarded bits and significand parity.
A first equality mutant survived when the test carry was unchanged. The
trace also lacked expected calls because Cargo reused a test binary across
scratch overlays. Separate target directories and a nonintegral equality
case fixed both gaps. The three arms agreed on 3,927 vectors, including
signed weight subtraction and sums over 64 bits.
