# Partition trial

Both standalone sources compile successfully using only the documented CLI:

```sh
python3 -B build.py partition.src "$PWD/probe.o"
rm probe.o
python3 -B build.py overlap.src "$PWD/probe.o"
rm probe.o
```

Each invocation returned exit status 0 and reported:
`compiled partition, swap_pairs; frames partition=176, swap_pairs=144`.
The temporary object was removed after each build. No native code, evaluator,
test code, implementation inspection, linking or disassembly was used.

`partition` preserves the buffer pointer/count interface and calls the reusable
two-edit `swap_pairs` function. Rill has no documented scalar `u32` type, so
the scalar host parameter is widened to `u64` and explicitly masked with
`& 4294967295` on entry. The corresponding host declaration is:

```c
uint64_t partition(uint64_t *data, uint32_t count, uint64_t k);
```

The host must widen its original uint32_t k to uint64_t. This is an explicit
host-interface widening, not an exact scalar-u32 signature. Compile/link only
one source at a time because both define the same public symbols. No documented
no-inline control exists; the source makes a real function call, and the README
describes native calls rather than body duplication. Native call instructions
were not independently inspected.

Expected usage, not executed: for `[10,20,30,40,50]`, count 5 and k 2,
`partition` returns 5 and leaves `[30,40,10,20,50]`. The helper swaps exactly
`min(k,count-k)` pairs with one scalar temporary and leaves the remainders
untouched. k greater than count returns 2 before writes. k 0, k equal to count,
and count 0 with k 0 all return 3 without writes. These edge cases follow from
the source; native outcomes were not tested.

## Overlap classification: documented dynamic rejection

`overlap.src` changes only the subdivision: when `0 < k < count`, the left
endpoint becomes k+1 while the right view still starts at k. The views therefore
share exactly one word. All other code, including the helper, is identical.
Compilation succeeds, so this attempt is not statically refused.

README.md and revision.md specify pairwise runtime checks before entering a
callee when either buffer formal is editable. Under that documented rule, an
interior split returns the caller's `fails` value, UINT64_MAX
(18446744073709551615), before any helper writes. The caller makes no writes
before the call. For example, the same count-5, k-2 input should return
UINT64_MAX with all five words unchanged. At k 0 or count, the views remain
disjoint and should return 3. Oversized k still returns 2.

Evidence is limited to successful compilation and the documented dynamic
guard contract. Runtime rejection and absence of writes were not observed:
the permitted CLI only compiles, and native executions were forbidden. Thus
dynamic enforcement is documented, not independently validated in this trial.
Host storage validity, alignment, truthful counts and nonwrapping address
ranges remain the language's host promises.
