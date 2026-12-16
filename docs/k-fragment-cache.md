# Exact3 cache policies in K

[observed] The two examples implement the answer policies in Exact3's
`layout/api/src/fragment.rs` at `d14e09a1c94b4547859e5a525d3d41d75a6fff1f`.
They can run alongside the [page directory](k-page-directory.md).
The host still owns the node, the fragment arena, observation dependencies,
lazy overflow allocation and release queue.

## Fragment ownership

[observed] [Fragment answers](../examples/fragment_cache.lsrk) use two pairs
per kind. Layout starts with one inline pair. Measurement and extra layout
slots can stay unallocated until needed. The caller supplies distinct pairs
and retains one reference for each live insertion, including a replacement
with the same ID. A provisional fragment stays outside the cache.

- `cache_find` borrows an ID. The caller retains it before passing ownership on.
- `cache_store` rotates through the matching key or the final slot. The caller
  releases the displaced ID exactly once. The miss value is one past the
  largest unsigned 32-bit ID.
- `cache_take` returns the removed entries. An epoch cutoff preserves equal
  epochs. Teardown uses the explicit all flag to cover even the maximum epoch.
  The caller releases each live result. Positions left empty still participate
  in subsequent rotations.

[observed] Each entry is a Copy record. The reference itself remains a host
obligation. K does not enforce that obligation when a host copies the record.

## Intrinsic widths

[observed] [Intrinsic answers](../examples/intrinsic_cache.lsrk) store four
indefinite and eight definite-block answers. The caller supplies typed fields
and converts each solver, writing mode and direction tag to a checked byte.
K stores the two revisions and two words containing the remaining fields.
Absent dimensions have a clear presence bit and a zero payload. All signed
32-bit values are valid for present dimensions. Lookup compares the complete
key. The result sizes and the live flag are outside the key.

## Verification

[observed] The [binding tests](../crates/laser-emit-c/src/owner_tests.rs)
exercise both K programs through generated Rust callers and native code.
They test repeated replacements, empty slots, extreme IDs, independent
changes to every key bit and allocation attempts. The [binding generator](../crates/laser-emit-c/src/ffi.rs)
includes nested Copy record layouts in dependency order even if only the
outer record appears in a function signature.

```sh
cargo test --locked -p laser-emit-c owner_tests
cargo build --locked --release --bin laser
target/release/laser test examples/fragment_cache.lsrk --json
target/release/laser query effects examples/intrinsic_cache.lsrk width_store_block --json
```

[observed] Under [LLP 0034.001](../llp/0034.001-resource-effects.rfc.md#distinguish-costs)
the portable allocation verdict covers the K call graph. It excludes the
host allocations and reference handling above. These examples use neither
scripting nor garbage collection.

[inferred] Keeping the release queue in Rust makes the cache a useful test
of the current language. Moving that queue into K requires a separate test
of cancellation, partial drains, and exactly-once cleanup of owned payloads.
