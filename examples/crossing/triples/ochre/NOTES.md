# Weighted RGB comparison in K

Run `sh build.sh replay2` in this directory using a fresh output name.
In a clean source copy beside `freeze/`, `sh build.sh` produces the
default paths below. The script sets both frozen compiler paths, a
local cache and Homebrew LLVM 22. The original archives and a fresh
`sh build.sh replay` were byte-identical for all three builds.

| Source | Archive | Value symbols | Lean source sites approved, plain / score |
|---|---|---|---|
| src | native/lib.a | ochre_value_plain, ochre_value_score | 2/2, 5/5 |
| control | basic/lib.a | basic_value_plain, basic_value_score | 2/2, 1/4 |
| selected | fixed/lib.a | fixed_value_plain, fixed_value_score | 3/3, 5/5 |

Both public functions require equal lengths divisible by three. The
value ABI returns status 4 and zero on a failed contract. Nonempty
inputs must be live, word-aligned arrays for their declared lengths.
Read-only slices can overlap. An empty call returns before slicing.
K widens both operands before wrapping multiplication and addition.
Both modules certify no allocation.

In the primary score, a validated length below three means zero.
Taking that length from b gives both operands the same checked extent.
The control uses an equality test against zero and b directly. Three
control slice sites retain runtime checks before optimization. Both
value calls are requested inline. LLVM 22 emits a scalar first triple
and a 16-word loop with four vector accumulators using UMLAL/UMLAL2,
then vector and scalar cleanup. The score still checks divisibility
of the tail. The two value entries pass object leaf checks. See each
output's `*.selection.json` and `*.leaf.txt`. Source checks and leaf
inspection do not prove the full algorithm or final linked code.

The separate selected trial proves `mul x8, x8, x9` (0x9b097d08)
against the scalar K product. That fixes the multiply but leaves a
scalar loop. The frozen checker accepts `probes/baseline.lsrk` and
rejects `probes/umlal.lsrk` at the vector instruction. Reproduce
with `../freeze/laser check probes/umlal.lsrk`. Keep the portable
loop as primary. No timing claims.

`test.c` checks 6,161 pairs per export against a 128-bit calculation,
including all primary lengths, lengths 0–1024, null empty slices,
shifted, overlapping and identical inputs, mismatches, overflow and
unchanged storage. To test existing outputs alone, run

```sh
clang -std=c11 -O2 -Wall -Wextra -I. test.c native/lib.a basic/lib.a fixed/lib.a -o check
./check
```
