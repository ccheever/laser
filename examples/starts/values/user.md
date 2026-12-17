# Frozen compiler user trial

Read transfer.md, split.md, README.md, LANGUAGE.md, brief.md, public.src
and examples.src only. No implementation or test code, git, network, agents,
compiler changes or existing-file changes. No native binaries were run.

## accumulate

extra.src compiled on the first attempt (exit 0, no diagnostics):
`python3 -B build.py extra.src "$PWD/probe.o"`.
It checks input counts before edits, visits indices in order, checks each
destination before its write, and uses documented wrapping u64 addition.
Repeated indices load the latest bin value. No helpers, scratch or allocations.

Example (reasoned, not executed): index [1, 1, 0], value [5, 7, 3], bins
[10, 20] returns 3 with bins [13, 32]. Index [1, 2, 0] with the same values
and initial bins returns 1 with bins [10, 25]. Unequal input counts return
UINT64_MAX without edits. No requested algorithmic control was missed.

## split

The exact u32 scalar demand is unsupported. Preserved refused-split.src;
`python3 -B build.py refused-split.src "$PWD/probe.o"` exited 1 with:

```text
relation: unknown parameter type u32
```

The permitted fallback split.src compiled (exit 0, no diagnostics):
`python3 -B build.py split.src "$PWD/probe.o"`.
It includes the public unfold definition verbatim, exports only unfold and
split, and makes two real sequential calls using dynamic views. It checks
k before constructing views and stops on the first unfold's zero status.
The shared element is a seed for the second call, so decoded zero is valid.

ABI limitation: split takes `(uint64_t *data, uint32_t count, uint64_t k)`
and returns uint64_t. The host must widen its uint32_t k to uint64_t and
declare that widened signature; the source explicitly masks k with
4294967295 on entry. This does not provide the requested exact u32 ABI.

Example (reasoned, not executed): data [5, 5, 7], k=1 returns 1 with
data [5, 0, 7], demonstrating a zero second seed. k=3 returns 2 unchanged.
Data [5, 0, 7], k=1 returns 0 unchanged at the first call's zero input.

Compilation is the only validation performed; runtime behavior and linked
instructions were not tested.
