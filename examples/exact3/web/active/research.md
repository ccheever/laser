# Web active port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

## Reader input

The oracle links the original reader module against exact_markdown built from the
pinned sources. Twenty resize transitions check zero fill, preservation, shrinking
and the 16 KiB threshold. K keeps a logical length in caller storage. Rust grows
a thread-local Vec. The input byte loan ends at return. Neither the allocator nor
the final Wasm pointer interface is compared by this experiment. The boundary
mutation accepted 16383 but incorrectly rejected 16384 and failed replay.

The baseline workload will alternate optimized Rust prepare and K prepare over
the same sizes, check retained bytes and report all paired times and capacity.
Measure resizing only after warming both buffers. Shared host timings cannot
establish a shipping performance win.

## Reader ABI and parser

[observed] The vendored Markdown implementation matches the integrated
markdown directory byte for byte. The group uses the internal piece table
after styling and flattening. It encodes flags, weight, scale bits, length
and text directly. The C bridge owns instance storage and exposes pointers.
K clears regrowth and reports logical lengths. Invalid input has no visible
output. No caller slice survives a call. The Wasm adapter reserves 16 MiB of
word scratch, 128 KiB of output and 16 KiB of input. This is considerably
more committed address space than a small Rust Vec. No allocation parity
claim follows. The original resize-only observation above predates this ABI.

[observed] In [baseline.json](baseline.json) the median of eleven 14,000-call
batches is 378916 ns for optimized shipping Rust, 402750 ns for K and 388875 ns
for the repeated Rust control. The paired K minus Rust median is +23834 ns,
with a distribution-free interval from the second to tenth ordered difference
of -208334 to +278125 ns. The checksum touches the last byte, which is zero on
this sequence. Both implementations have 16384 writable bytes after warming.
No conclusion on integrated timing. Keep shipping Rust.

[inferred] The first optimization trial should size the word loan from actual
block and piece counts. A shared Markdown piece visitor could expose a stable
interface without a syntax change. A private joined table is workable today.
No language change proposed. The lane brief bars reviews, so Astra 6.3, Fable
and Neon remain open. These conclusions are the author's.
