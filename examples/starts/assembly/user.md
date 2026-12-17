# Frozen compiler trial

Read only the requested task files, README.md, brief.md, public.src and
the two documented .src examples. No implementation/test code, git,
network, agents, compiler changes or native execution.

- `extra.src`: standalone `accumulate(index: read32, value: read64,
  bins: edit64)`. Count mismatch returns UINT64_MAX before edits. The
  increasing loop checks each destination before updating it, preserving
  earlier updates on failure; repeated indices read their updated bins.
  Arithmetic wraps by the documented u64 semantics. No scratch or allocation.
  Example: index=[1,1,0], value=[3,4,2], bins=[10,20] returns 3 with
  bins=[12,27]. With index=[1,2,0] and the same other inputs it returns 1
  with bins=[10,23]. These are reasoned examples, not executed tests.
- `split.src`: includes the original public `unfold` definition unchanged
  and only the required `split` entry in addition. Uses two actual calls,
  sequentially lending views whose counts are k+1 and count-k. The shared
  word at k remains the second seed, including when decoded to zero.
  Example: data=[7,3,5,9], k=2 returns 1 with data=[7,4,1,8]. A zero
  input in the first call returns 0 without starting the second call.
  k >= count returns 2 before edits. No algorithm was copied into split.

Attempts and diagnostics (all builds used
`python3 -B build.py INPUT.src "$PWD/probe.o"`):

1. Exact scalar `k: u32`, retained in `refused-split.src`: exit 1,
   `build: unknown type u32`.
2. `extra.src`: exit 0, `compiled accumulate (frame 96 B)`.
3. `split.src`, using `k: u64` and explicit `k = k & 4294967295;`
   as its first statement: exit 0,
   `compiled unfold (frame 64 B), split (frame 96 B)`.

Exact requested u32 scalar ABI is unsupported. The host must widen its
u32 k to uint64_t and declare/call the fallback as
`uint64_t split(uint64_t *data, uint32_t count, uint64_t k);`.
The entry mask explicitly limits k to its low 32 bits; this does not
make the scalar parameter's ABI type u32. Buffer counts retain their
documented uint32_t ABI. The accumulate declaration is
`uint64_t accumulate(const uint32_t *index, uint32_t index_count,
const uint64_t *value, uint32_t value_count, uint64_t *bins,
uint32_t bins_count);`.

Helper reuse: split reuses unchanged unfold, including its x9 pin;
accumulate needs no helper. No additional expert controls were demanded
or attempted. The missed demand is exact u32 scalar representation.
Host storage, alignment, initialization and disjointness obligations
remain those in README.md. Compilation alone does not establish native
correctness or performance. No binaries were run.
