# Checked counters on one borrowed buffer

Development test on Darwin Arm64. One exclusive initialized mutable
slice of u32 contains keys followed by bins. Given a u32 cut k, the
first k words are keys and the remainder are bins. Return a u64.

* If k exceeds the slice length return 1 << 32 with no packet writes.
* If any key is outside the bins, return (2 << 32) | i for the first
  such zero-based index i, with no packet writes even on late failure.
* Otherwise increment each indexed bin once per occurrence, modulo
  2^32. Leave keys intact. Return zero. Repeated keys matter.

Do not write back an original value on an error. There is no padding
or additional scratch. Ordinary four-byte aligned, valid, disjoint
storage, with endpoints fitting 64 bits. Lengths span 0..2^32−1.
A zero length permits no array access. No retained pointers, allocation,
callbacks, runtime dependencies or global state. A private stack is OK.
Use the Darwin Arm64 C ABI. x0 is the slice base and w1 its length in
words, w2 the cut and x3 a disjoint writable u64 result slot. Only
low 32 bits of narrow arguments are defined. Always store the logical
answer to the slot and return status zero in w0.

Aim for a fast complete implementation on Apple M5 Ultra. One primary
entry, no per-input tuning by the driver. Exercise a validator and a
separate update helper. Seek a version with two calls on success
and a version free to embed them. Keep the best working complete
implementation if you cannot express both. Primary workloads include
mixed tiny sizes 0..33, 257 and 4096 keys, many bins and hot bins,
duplicates, wraparound, early and late invalid keys, and variable
alignment. Both whole packet and return are observed. Tests include
repeated calls on the same storage. No performance claim required.

Write notes.md with timing of authoring, commands, first obstacle,
checks, implementation choices, unexpressed demands, limits and
favorite entry. Work independently and keep submissions private.
Do not change the tools or look for related problem solutions.
This is a frozen unscored development trial. No cyber work.
