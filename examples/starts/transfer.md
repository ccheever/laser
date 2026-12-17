# Unseen program

Use the frozen compiler with no edits, no public program changes, no
foreign calls or host algorithm. Write a standalone file extra.src for
one new entry 'accumulate(index, value, bins)' under the same C ABI.
index is a read-only u32 buffer, value a read-only u64 buffer and bins
an editable u64 buffer. Unequal input counts return UINT64_MAX before
any edit. In increasing input order, if index[i] is outside bins return i
without applying this or later edits. Otherwise set bins[index[i]] to
its current contents plus value[i], wrapping modulo 2^64. Repeated
indices must see earlier updates. On success return the input count.
No additional scratch or allocations. Include an example and record
attempts, diagnostics, helper reuse and any missed control. Build it
using only the public guide, examples and CLI, never the implementation.
