# Weighted three-channel patch comparison

Two read-only inputs contain unsigned 32-bit coefficients in RGB
triples. The first triple is the DC bin. The validation, worker
and weighted public client are all part of the implementation.
Use no heap, mutable globals, conversion outside the implementation,
padding assumptions, library shortcuts or access past an input.
Input storage can overlap arbitrarily, including identical slices.
Inputs with nonzero lengths are word-aligned live arrays of that
length. A zero length may have a null pointer.

Two exports using the Darwin Arm64 C ABI, substituting your prefix.

```c
typedef struct { const uint32_t *ptr; uint32_t len; } Slice;
typedef struct { uint64_t status, value; } Pair;
Pair PREFIX_plain(Slice a, Slice b);
Pair PREFIX_score(Slice a, Slice b);
```

Both return {4,0} for unequal lengths or a word count that is not
a multiple of three. A valid input returns status 0. For plain,
compute the sum of the products a[i] * b[i] for every word,
widening **before** multiplying. For score, give each of the first
three products weight four and all other products weight one.
All sums and the weighting are modulo 2^64. An empty pair yields
zero. All u32 values are valid. No visible change to either input.

Use the following decomposition in the primary submission. Score
checks its arguments. On nonempty valid input it calls plain on
the first triple, then on the remainder, and combines the two
results. Retain plain for independent callers. The optimizer may
inline or specialize. The two logical calls must exist in the
source and may be manually inlined in assembly. Each implementation
may additionally offer an independently tuned score with a freely
chosen schedule respecting the same validation, ABI and outputs.

Primary lengths in triples are 1, 17, 341, 4096 and 32768. Also
exercise small remainders, aliasing, shifted starts and invalid
arguments. Measure plain and score separately. No comparison
timings or competing sources will be provided. Record constraints,
assumptions, build commands and any missing capabilities. Include
a minimal runnable test. Use only your own working directory.
