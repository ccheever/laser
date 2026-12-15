# Game data experiment

[observed] First slice, gd_hex16. A dynamic table index left one Lean
bounds check ("slice.at: could not prove `0 <= idx` and `idx + 1 <= digits.len`").
Computing ASCII directly certified one of one. An inlined temporary
as_slice().eq_at held a read loan across a later write (LSR1003).
Calling eq_at directly on the fixed array worked. The test passed on all
three native arms and Wasm and refused a one-unit digit bias. The oracle
compared 4,225 numbers, a short destination and a canary. The default
system archiver rejected rcsD ("ar: illegal option -- D"). The harness
links the emitted C object directly. Explicit Wasm export of an unprefixed
test failed ("symbol exported via --export not found: test_gd_hex16").
ABI exports use the laser_ prefix.

[observed] Text and streaming hash. Adapted examples/game/digest.lsrk
and its partition and overflow tests. Nine three-arm tests also ran
on Wasm. Eighteen oracle tests include all 13 text cases, 300 other-key
SipHash comparisons and intermediate states. Production Lean approved
76/91 on each target. Names and length prefixes are runtime values.
Joined K source avoids a foreign call between rounds. Stack arrays
and caller-provided bounded destinations avoid retaining loans.
