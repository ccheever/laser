The oracle compiles the actual Record accessors and opcode declaration
with validate, the backing policy and the pinned segment expressions.
The million generated record inputs have the declared opcode arity.
Unknown and malformed inputs also have fixed cases. Grapheme boundaries,
list decoding, the retirement queue and synchronous shaping remain
outside this group. The shaper still receives Rust-owned run slices.
