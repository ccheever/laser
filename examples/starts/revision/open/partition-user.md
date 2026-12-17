# Partition user trial

Read partition.md, brief.md, README.md, revision.md, RESULTS.md and all existing
`.src` examples. Used only documented Sprig syntax and the build CLI; did not
read implementation or test code, use git/network/agents, or execute native output.

## Interface and behavior

`partition.src` defines `partition(data: edit64, k: u64)` and the reusable
two-edit helper `swap_two`. README.md documents real non-inlined ABI calls.
The buffer interface remains pointer followed by u32 element count, with a u64
return. Exact scalar u32 is unsupported by the documented type list: **host
widening is required for k**, whose C argument must be uint64_t. The first
statement explicitly masks it with `& 4294967295`.

The masked k above count returns 2 before any write. Otherwise the helper swaps
corresponding words through the shorter slice and returns swaps + 3. Only scalar
locals are used; neither remainder is touched. Empty data and k equal to zero
or count return 3 without accesses. These are source-level conclusions, not
native behavioral test results.

## Compile evidence and overlap classification

Both commands exited 0 and reported the object built:

```sh
python3 -B build.py partition.src "$PWD/probe.o"
python3 -B build.py overlap.src "$PWD/probe.o"
```

The temporary object was removed between builds and after the final build.
`overlap.src` differs only in the left slice's upper bound: for an interior k
it extends by one word, overlapping the right slice at index k. Endpoint cases
retain the original split and k above count still returns 2.

Classification: **dynamic rejection according to the documented contract;
not a static refusal**. Compilation accepted this runtime-sized overlap.
README.md and revision.md specify a same-root address-interval check before
entering the helper, returning UINT64_MAX on conflict. Since the entry performs
no preceding writes, that contract implies no writes for interior k. No native
execution, generated-code inspection, or linked checking was performed, so the
actual guard and no-write outcome for these sources remain unverified. Compile
acceptance alone does not prove alias safety or correct lowering.

## Usage example

Compile either standalone source with its command above, independently; both
define the same symbols. A host declaration for either is:

```c
uint64_t partition(uint64_t *data, uint32_t count, uint64_t k);
```

For partition.src, input `[10,20,30,40,50]`, count 5 and widened k 2 should
return 5 and leave `[30,40,10,20,50]`. For overlap.src, the same call should
return UINT64_MAX with the original words unchanged under the documented
dynamic guard. These examples are expectations only; neither was executed.
The host must supply live, initialized, non-null, naturally aligned storage,
including for count zero, as required by README.md.
