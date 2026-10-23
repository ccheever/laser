# Complete branch author self-review

[observed] This is the implementing agent's self-review, not an independent
review or human acceptance. Fresh final-run evidence supersedes the retained
[development measurements](raw/proof-development/measurements.json).

[observed] Source coverage was checked against the bridge's complete typed AST:
every selected let, scalar assignment, compound-assignment old-value read,
conditional, finite for loop, checked operation/cast, absolute index, cursor
increment, early None, constructor, and push is interpreted in source order.
Expression conditionals and Boolean short-circuit evaluate only their selected
branches. Loop bindings have the checked range kind. Unsupported constructs and
nonconstant/oversized expansion bounds remain unsupported, not approximated by
smaller loops. A no-op selected encoder is supported and fails the frozen length
and byte obligations; bad guards and absolute indices are also represented.

[observed] Arithmetic storage matches Pilot i128, with wider pre-narrowing checks
for arithmetic. The actual size maximum is `2^53-1`; actual host lengths are
modeled up to `2^64-1` because `Value::size` bypasses range checking. The array
index sort is BV128 and input byte sort BV8. Cursor additions and old-prefix
indices cannot wrap under the stated domains; a cursor increment beyond the
size maximum traps before the next cursor write. The source's multiply is checked
before its add. Direct negative literals are normalized by the bridge as one
checked signed literal, matching Pilot's minimum-integer special case. Unsigned
integer complement masks before its range check, matching the runtime primitive.

[observed] Prefix domains are not sampled. Encoder prefixes contain arbitrary
bytes. Decoder prefixes contain arbitrary Null/Bool/Int/String values, with Int
payloads exactly BV64 and hence every signed i64, rather than an unconstrained
integer masquerading as a typed prefix. String prefix contents are an
overapproximation; only equality/preservation is used. Every old prefix index is
a free universally ranged query variable. The complete immutable input array and
length are explicitly proved unchanged. The valid/disjoint/exclusive-place
premises are trusted entry contracts; this is not a heap/alias proof.

[observed] Normal decoding requires `8 <= length-cursor <= size_max` and
`cursor <= size_max-8`. If the first inequality fails above size_max, checked
subtraction traps before any payload read, leaving cursor/output unchanged.
If the payload is complete but the cursor is too high, the overflowing increment
leaves cursor at size_max, preserves the old output, performs no push, and has
exactly `size_max-initial_cursor+1` completed payload reads. With fewer than eight
remaining bytes, the source returns None before any payload read. These are
separate universal queries with separately satisfiable assumption domains.

[observed] Successful pushes commit sequentially. Later numeric traps retain
completed pushes and the original prefix; the pending unsuccessful push is not
written back. Fatal resource abort is separate from a Laser trap. The semantic
artifact records a may-abort relation at every modeled transition and makes no
observable postabort state assertion. The abstract usize capacity boundary is
an overapproximation; real Vec capacity and available memory can fail earlier.
No unconditional termination/resource-availability guarantee is claimed.

[observed] Development runs established all G01–G07 on the original source.
Guard9 and input[0] mutations produced counterexamples, and the no-op encoder
failed G01/G06 rather than receiving a successful proof. A fresh final run is
required after the last metadata/source changes. The saved SMT2 contains every
queried original obligation and its exact assumption domain; dependencies prevent
failed prerequisites from authorizing composition or caller reuse.

[observed] An independent actual-Pilot oracle matched 210 concrete cases across
original, guard9, input[0], no-op, minimum signed literal, short-circuit, and
overflow-before-shift variants. Comparisons used status, trap code, absolute
cursor, and exact output including prior prefixes. These tests support specific
correspondence cases; they do not prove this interpreter's translation, nor do
they execute physically unrealizable huge buffers. Z3 unsat remains trusted,
without a checked certificate. Authoring effort was not fully instrumented.
