The oracle compiles the actual Record accessors and opcode declaration
with validate, the backing policy and the pinned segment expressions.
The million generated record inputs have the declared opcode arity.
Unknown and malformed inputs also have fixed cases. Grapheme boundaries,
list decoding, the retirement queue and synchronous shaping remain
outside this group. The shaper still receives Rust-owned run slices.

The first new replay checks run, settlement and recording decisions on
seven verdicts. The first challenge stopped with `AssertionError: verdict==3`
because two functions now handle stale generations. Scoping the seed to
the post branch restored the check. 339 cases pass, including eight
refused seeds and six skipped entry points. In the first seven pairs for
one million bitmap admissions, median K time was 1.884 ms versus 1.479 ms
in optimized Rust, with median peak RSS 2,080,768 bytes for each. See
[raw samples](bench.json). K pays for the binding. Measurements on this
shared machine do not support a speed claim.
