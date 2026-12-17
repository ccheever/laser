# Frozen compiler trial

Read only transfer.md, split.md, README.md, brief.md, public.src and
examples/reuse.src. No implementation or test code, git, network, agents,
existing-file changes, or native program execution.

- extra.src: standalone accumulate with no helpers, allocation or scratch
  buffers. Count mismatch precedes every edit; each index is checked before
  updating bins, in input order. Addition wraps and repeated indices reload
  the current bin. Examples are included as comments in the source.
- split.src: contains only the unchanged public unfold definition and split.
  Two real, sequential calls lend overlapping views in separate calls.
  The second call accepts a decoded zero as its seed. For example data
  [5,5,7], k=1 yields [5,0,7], return 1 (reasoned, not executed).
  Out-of-range k returns 2 before any call or edit.
- Exact scalar u32 is unsupported: refused-split.src retains that attempt.
  Its compile exited 1 with `Tide II error: invalid argument ['k', 'u32']`.
  The fallback uses u64 k and explicitly masks with 4294967295 on entry.
  Host widening obligation: declare the final argument uint64_t and widen
  the intended uint32_t k to uint64_t before calling; this is not the exact
  requested uint32_t scalar ABI. Buffer counts remain uint32_t.

All three attempts used `python3 -B build.py INPUT.src "$PWD/probe.o"`:

- extra.src, exit 0: `Tide II: 1 functions, 504 text bytes, max frame 224, schedule left`
- refused-split.src, exit 1: diagnostic above.
- split.src, exit 0: `Tide II: 2 functions, 720 text bytes, max frame 224, schedule left`

No extra machine controls were requested for accumulate. Original unfold's
x9 pin is retained unchanged. No other missed control beyond the exact u32
scalar type was encountered. Compilation is the only validation performed;
native behavior and byte correspondence were not tested.

The u32 refusal reused an existing object path. The evaluator repeated it with a fresh destination.
