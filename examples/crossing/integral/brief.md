# Four-channel summed-area table

A pixel is a u32 with four independent unsigned byte values, starting
at the least significant byte. Compute four inclusive rectangular
prefix sums, modulo 2^32. Build once from a row-major image and answer
many rectangle queries from persistent caller-owned storage. Target
Apple M5 Ultra, Darwin Arm64. Each slice is contiguous with only u32
alignment. Shared inputs may overlap. Mutable storage is disjoint
from all other arguments. No heap, scratch buffers, global state,
host-side work, hidden conversion, padding or extra row.

Use these three public functions, normal K status plus out pointer ABI,
symbol prefix as assigned. Name the entry file `area.lsrk`.

```
pub fn extend(row:Slice[u32],prev:Slice[u32],edit dst:Slice[u32])->u32
pub fn construct(w:u32,h:u32,src:Slice[u32],edit table:Slice[u32])->u32
pub fn query(w:u32,h:u32,table:Slice[u32],x0:u32,y0:u32,x1:u32,y1:u32,c:u32)->u64
```

* `extend` is a standalone conventional row update. Require
  `prev.len = dst.len = 4 * row.len` mathematically. Any width,
  including zero. Write `dst[4*x+c]` equal to `prev[4*x+c]` plus
  the sum of channel c of row pixels 0 through x. Accept arbitrary
  previous words, including near overflow. Read no old destination.
* `construct` requires positive w and h, `w*h <= 1073741823`,
  `src.len = w*h` and `table.len = 4*w*h`. Compute the complete
  2D prefix table for all four channels. The physical layout is
  yours to choose. Document how to read every field. Overwrite
  every table word independent of initial contents. No retention
  of the input image. Width, height and multiplication need checks
  before any write. Reuse row work if practical.
* Return 1 on success for both operations, 0 on shape failure
  without writing anything. All calls use normal ABI success,
  including shape failures. No traps. No partial writes.
* `query` uses the same dimensions and table length rules and
  requires `0 <= x0 <= x1 <= w`, `0 <= y0 <= y1 <= h`, `c < 4`.
  Return the selected channel sum over the half-open rectangle as a
  zero-extended u32 (zero if empty). Return u64 max on invalid input.
  Use O(1) work from the table alone. Interpret arbitrary table values
  as modular prefixes and apply inclusion-exclusion. Never modify it.

Primary widths for standalone rows are 17, 256 and 1920. Also time
construction plus 64 queries at 17×19, 256×128 and 1920×1080.
Test tails, unaligned-to-vector data, overlaps of the two shared
inputs, saturated inputs, high seeds and invalid shapes.

Deliver independent readable K, full checks and the fastest
implementation you can justify. Try to control instructions, loop
branches and registers, compose reusable helpers, verify them and
require the selected result. Record exact commands, rejected
attempts, compiler limitations, what you could actually prove
and what remains trusted. Keep a runnable submission even if some
of those goals prove impossible. Leave the compiler, generated
sources, checker and frozen examples unchanged. No workarounds in
another language.
