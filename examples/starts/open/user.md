# Frozen compiler trial

Read only the supplied requests, README.md, brief.md, public.src and language examples. No implementation or test code, git, network, agents, compiler changes or native execution.

- `extra.src`: standalone `accumulate` compiled on the first attempt. Equal counts are checked before edits; each index is checked before its update. Increasing iteration order reads the latest bin, including repeated indices; u64 addition wraps. No scratch allocation or helper reuse. Example: index `[1,1,0]`, value `[3,5,2]`, bins `[10,20]` returns 3 with bins `[12,28]`. Index `[0,2]`, value `[1,9]`, bins `[10]` returns 1 with bins `[11]`. Unequal counts return UINT64_MAX without edits. These are reasoned examples, not executed tests.
- Exact `split(data, k: u32)` was refused: `error: line 14: unknown argument type u32` (exit 1). The complete attempt remains in `refused-split.src`.
- `split.src`: compiled on the first fallback attempt. Includes the original public `unfold` definition unchanged and only the requested `split` in addition. It makes two real calls with sequential, temporarily overlapping edit views; the first loan ends before the second. It masks k with `& 4294967295` immediately on entry. Out-of-range k returns 2 before edits, and a failed first unfold returns 0 without the second call. A decoded zero remains a valid second seed: data `[5,5,7]`, k=1 returns 1 with `[5,0,7]` by inspection.

Host widening obligation: the fallback ABI is `uint64_t split(uint64_t *data, uint32_t count, uint64_t k)`. Declare and pass k as uint64_t, explicitly widening the intended uint32_t value. This is not the requested exact uint32_t scalar ABI. Buffer counts remain uint32_t. Hosts must supply the documented valid, initialized, aligned storage and disjoint edits (in particular bins disjoint from index and value).

Commands used, sequentially with the same temporary output:

```sh
python3 -B build.py refused-split.src "$PWD/probe.o"
python3 -B build.py extra.src "$PWD/probe.o"
python3 -B build.py split.src "$PWD/probe.o"
```

Both supported builds exited 0 with `built .../probe.o`; no other diagnostics. Compilation establishes acceptance only; behavior and linked-code correspondence were not tested. The only missed requested control was exact u32 scalar k; the original unfold's x9/eor controls were retained.
