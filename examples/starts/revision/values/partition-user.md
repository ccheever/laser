# Partition trial

Both standalone sources compiled successfully (exit 0) with the permitted CLI:

```sh
python3 -B build.py partition.src "$PWD/probe.o"
python3 -B build.py overlap.src "$PWD/probe.o"
```

The temporary object was removed. No native execution, linking, implementation
inspection, test-code inspection, network access or git operations were used.

`partition` retains the buffer pointer/count argument order and returns u64.
Exact scalar u32 parameters are unsupported by LANGUAGE.md. The permitted
fallback uses `k: u64` and explicitly applies `k = k & 4294967295` on entry.
The host must widen its uint32_t k to uint64_t; a matching C declaration is:

```c
uint64_t partition(uint64_t *data, uint32_t count, uint64_t k);
```

`swap_parts` is a reusable two-edit function. It swaps only the shorter length,
leaves both remainders intact, and returns that length plus 3. LANGUAGE.md says
source functions are exported without inlining. No scratch buffer is required.
For every count, including zero, k greater than count returns 2 before views
or edits; k equal to zero or count gives an empty side and returns 3.

## Overlap classification: dynamic (documented; execution unverified)

`overlap.src` differs only in the prefix-length calculation: for 0 < k < count,
the prefix gains one word while the tail still starts at k. Compilation accepts
this runtime-sized conflicting pair; it is not a static refusal. LANGUAGE.md
and revision.md specify a same-root interval guard before the helper call,
returning UINT64_MAX for nonempty overlap. There are no source writes before
that call, so this documented rejection preserves the entire input. Endpoints
retain the valid empty-side behavior.

Evidence here is successful compilation plus the documented guard contract.
The compiler implementation and machine code were not inspected. Runtime guard
presence, actual rejection, write preservation, ABI lowering and native results
were not independently verified because native execution was prohibited.

## Usage example (expected results, not executed)

Compile either source separately; both export `partition` and `swap_parts`.
For words `[10, 20, 30, 40, 50]`, call `partition(words, 5, (uint64_t)2)`.
The positive source should produce `[30, 40, 10, 20, 50]` and return 5.
The overlap source should return UINT64_MAX and preserve all five words.
Calling either with count 0 and k 0 should return 3 without accessing elements;
k 6 with count 5 should return 2 without writes.
