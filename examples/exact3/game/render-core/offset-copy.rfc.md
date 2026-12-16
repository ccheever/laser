# Validate a bounded byte copy before entering the loop

**Type** RFC

**Status** Draft

**Parent** [Render core port study](research.md#shader-module-command-stream)

## Evidence

A shader source is an immutable byte slice. A renderer lends a disjoint
arena and a cursor. The [first version](device/stream/initial.patch)
used a loop with a nonzero destination offset and a length selected
by shader mode. In the [second version](device/stream/module.lsrk) a
private helper copies exactly the source length into the remaining
destination. The latter spelling allowed a faster native build on
3214567e. The recording and live frame encodings were unchanged.
The result does not isolate bounds checks from other optimizations.

## Proposal

When a byte copy has a single immutable source, a disjoint editable
destination and no callbacks, preserve the proven lengths through
a guarded offset. Treat a copy of length zero at the end as valid.
Only lower the copy to a bulk operation when every trap in the loop
is ruled out and both loans still hold. Keep the scalar path if proving
the range would move a trap ahead of a visible write. Keep the
existing source syntax.

## Validation

Compare the loop and the bounded helper for offsets zero, one and
the final byte, exactly full and one byte short, and zero-length text.
Exercise the end-of-buffer empty case without forming a pointer
outside storage. Reject aliasing and out-of-range inputs as before.
Test native optimized, sanitizer, Pilot and freestanding Wasm.
Compare both command bytes and resource state on a late refusal.
Measure the isolated copy and the fully encoded frame separately.
Include Clang 18 with its actual enabled WebAssembly features.
A faster helper on one platform is insufficient evidence to remove
any runtime check on another.
