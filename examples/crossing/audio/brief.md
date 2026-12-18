# Rolling clipped sample history, Darwin Arm64

Build an allocation-free history of signed 32-bit audio samples with
a per-block limiter. All sample arguments and results use the raw
two's complement bits in u32 words. Use these three ordinary checked
public K exports, or the same C ABI for a control. Status zero and
an out parameter in every case.

```
pub fn clear(edit history:Slice[u32])->u32
pub fn push(samples:Slice[u32],edit history:Slice[u32],cursor,limit:u32)->u32
pub fn peek(history:Slice[u32],cursor,age:u32)->u64
```

Capacity C = history.len in samples must be a positive multiple of
32 no greater than 65536. The persistent representation in those C
words is entirely yours. No extra storage between calls. The cursor
is a logical position, always less than C and a multiple of 32.
Buffers are disjoint, nonempty buffers 16-byte aligned. No heap, global
state, external workspace, calls outside the implementation language,
overreads or deferred access to borrowed input. Include any conversion
in your own implementation.

* clear starts a valid history with every logical sample zero and
  returns 0 (initial cursor). Ignore the previous contents.
* push accepts a positive multiple of 32 samples no greater than C,
  valid capacity and cursor and a magnitude limit 0..16777216 inclusive.
  For each input in order, clamp its signed value to [-limit,+limit],
  write this value at the logical cursor then advance by one modulo C.
  Return the new cursor. Untouched logical samples must survive.
  Each limit applies only to its own block.
* peek accepts a valid capacity and cursor and age < C. Age 0 is
  the sample just before the cursor, age C-1 the oldest sample.
  Return its raw u32 bits zero-extended to u64 in O(1) time.
* On invalid arguments return the maximum of the return type without
  writing history. Never modify samples. Any valid cursor is accepted.
  Successful push and peek may assume a representation produced by
  clear and zero or more valid pushes.

Primary workload per block is push plus eight age queries with changing
limits and cursors, C and block lengths (512,96), (4096,480),
(65536,16384). Include wrap, seam and no-wrap starts. Also measure
push alone and clear. Include validation. Targets are expert assembly
under the same checks and separately optimized Rust. No comparison
implementation or timings are available to the author.

For K, use only the frozen executable, checker and kit. You control
representation, schedule, control flow, physical registers, instructions
and helpers to the extent the language permits. Keep a readable K
specification and machine-checkable ownership and verification. Demand
the actual selected path and check linked instructions where possible.
Keep ordinary release as a control. Never patch tools or generated output.
Record missing capabilities, evidence, failed attempts and assumptions.
The public K program must stand alone even if selection fails. Supply
a runnable source, build commands, tests and short notes.
