# Frozen compiler user trial

Used only README.md, brief.md, transfer.md, split.md and the supplied .src
examples; invoked build.py only through the requested CLI. No implementation
or test code inspected, no native binaries run, no existing files changed.

## accumulate

extra.src compiled on the first attempt:

```text
python3 -B build.py extra.src "$PWD/probe.o"
compiled accumulate; frames accumulate=176
```

C ABI: `uint64_t accumulate(const uint32_t *index, uint32_t index_count,
const uint64_t *value, uint32_t value_count, uint64_t *bins,
uint32_t bins_count);`

Example (reasoned, not executed): index=[1,1,0], value=[5,7,UINT64_MAX],
bins=[1,10] returns 3 with bins=[0,22]. Index=[0,2,0], value=[3,4,5],
bins=[10] returns 1 with bins=[13]. Unequal input counts return UINT64_MAX
before stores. The explicit index check returns the required position;
ordinary wrapping addition and sequential loads handle repeated indices.
No helpers, allocations or scratch buffers required. No requested control
was missed for accumulate.

## split

The exact u32 signature is retained in refused-split.src. Its build failed:

```text
python3 -B build.py refused-split.src "$PWD/probe.o"
build: line 15: unknown type u32 (near u32)
```

The permitted fallback in split.src compiled:

```text
python3 -B build.py split.src "$PWD/probe.o"
compiled unfold, split; frames unfold=128, split=208
```

C ABI: `uint64_t split(uint64_t *data, uint32_t count, uint64_t k);`
The host must widen its uint32_t k to uint64_t when calling this signature.
The first statement masks k with 4294967295. Exact scalar u32 ABI control
is unsupported.

The original public unfold definition and refinement are included unchanged;
the only other public function is split. Two real calls reuse unfold.
Separate lexical split scopes recover the parent between calls, allowing
the shared element at k to be decoded before it becomes the second seed.
There is no rejection of a decoded zero seed. Example (reasoned):
data=[5,5,7], k=1 returns 1 with data=[5,0,7]. k>=count returns 2 before
edits; a failed first unfold returns 0 immediately, preserving its edits.

Both successful builds used the requested probe.o path, removing that
temporary object between builds and after the final build. Compilation
acceptance is the only observed validation; behavior examples were not run.
