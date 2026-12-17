# Partition trial

Both standalone modules compile successfully (exit 0) with the frozen CLI:

```sh
python3 -B build.py partition.src "$PWD/probe.o"
python3 -B build.py overlap.src "$PWD/probe.o"
```

Each module preserves the entry name `partition` and calls the reusable
two-edit function `swap_pairs`. README.md documents actual ABI calls without
body cloning. Build these alternative modules separately; they export the same
names. No existing files were changed, and the temporary object was removed.

## Interface and usage

The documented language has no scalar `u32` type. The entry therefore uses
`k: u64` and explicitly applies `k = k & 4294967295` before validation.
The host must widen its uint32 k to uint64; this is an ABI limitation rather
than an exact preservation of the requested scalar width. The buffer count
retains its uint32 ABI width. The resulting C declaration is:

```c
uint64_t partition(uint64_t *data, uint32_t count, uint64_t k);
```

For example, with `partition.src`, passing `[10,20,30,40,50]`, count 5 and
widened k 2 should return 5 and leave `[30,40,10,20,50]`. Only the shorter
slice's pairs are swapped; both remainders stay unchanged. Masked k exceeding
count returns 2 before any edit. k=0, k=count, and count=k=0 perform no swaps
and return 3. These are source-level deductions, not executed observations.
The host retains the documented storage validity and alignment obligations,
including a non-null pointer for count zero. No extra scratch buffer is used.

## Overlap: dynamic, documented but not executed

`overlap.src` changes only the left slice count, from k to
`k + (k > 0 && k < data.len)`. For every interior split it overlaps the
right slice by one word, while endpoint splits remain unchanged.

Compilation accepted this module, so there was no static refusal. README.md
and revision.md specify dynamic checks for uncertain same-root loans before
callee entry, returning UINT64_MAX from the caller on overlap. Consequently,
the documented expected result for count 5, k 2 is UINT64_MAX without writes:
the caller performs no stores before the checked call, and all stores are in
the helper. This is the language's documented dynamic rejection mechanism,
not an explicit source guard added to hide the conflicting loan.

Evidence is limited to successful compilation and the documented semantics.
No native code was executed, no implementation or test code was read, and
no linked-code verification was performed. Actual runtime rejection, absence
of writes, emitted call behavior and boundary-case correctness remain
unverified. Neither compilation nor the documentation proves those behaviors.
