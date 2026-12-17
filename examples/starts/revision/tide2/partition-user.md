# Partition trial

Read partition.md, brief.md, README.md, revision.md, RESULTS.md and all supplied
language examples (*.src). No implementation or test code was read. Only the
documented build CLI was used for compilation; no native code was executed.

## Interface and behavior

partition.src defines partition(data,k), returning u64, and the reusable
two-edit helper swap_pairs. The helper swaps matching indices through the
shorter slice and returns the number of swaps plus 3. Only those indices are
written; both remainders are preserved. There is one scalar word temporary,
no scratch buffer, and an explicit function call rather than manual inlining.
The source handles zero counts, k=0, k=count and k>count (return 2 before edits).

Host widening: README.md lists u64 as the only scalar type; exact scalar u32
is not documented. Accordingly k is u64 with `(and k 4294967295)` on entry.
The buffer still has a pointer and u32 count. The host must widen k to u64;
the source-level name, argument order and result are preserved. High input
bits are discarded before checking k against the count.

Example host declaration (compile/link each standalone source separately):

```c
#include <stdint.h>
extern uint64_t partition(uint64_t *data, uint32_t count, uint64_t k);
/* For live, initialized, aligned data = {10,20,30,40,50}:
   partition(data, 5, (uint64_t)(uint32_t)2)
   should return 5 and leave {30,40,10,20,50}. */
```

Compile from this directory:

```sh
python3 -B build.py partition.src "$PWD/probe.o"
```

## Overlap classification and evidence

overlap.src changes only the left view's count: for 0<k<count it is k+1,
otherwise k. The right view remains [k,count). Both views are in bounds;
for interior k they share exactly word k. No argument expression writes.

Classification: **dynamic according to the documented contract**. Both files
compiled successfully with exit 0, so this overlap was not statically refused:

| Source | Functions | Text bytes | Maximum frame | Schedule |
|---|---:|---:|---:|---|
| partition.src | 2 | 704 | 224 | left |
| overlap.src | 2 | 776 | 224 | left |

README.md and revision.md specify that unresolved same-root overlaps are
accepted and rejected by the callee entry byte-range guard with UINT64_MAX
before body writes. Thus the example call above, linked instead with overlap.src,
should return UINT64_MAX and leave all five words unchanged. Empty boundary
slices do not overlap; k>count still returns 2.

Gaps: runtime rejection and unchanged memory were not observed, because native
execution was prohibited. Compilation alone does not prove guard emission,
behavior, ownership safety or correctness. The explicit helper call compiled;
its native call instruction and absence of inlining were not independently
inspected. Behavioral examples are expectations derived from source and docs,
not execution results. No linked-code checker, disassembler or test suite was
run. Both temporary probe.o outputs were removed. No existing file was changed.
