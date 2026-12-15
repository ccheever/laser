# Experimental K page directory

[observed] [Directory](../examples/directory.lsrk) maps the two halves of a 128-bit page number to a 32-bit slot. The largest slot number represents absence. The payload stays in the caller's table. This is a closed storage experiment under [LLP 0034.000](../llp/0034.000-memory-regions.rfc.md#where-this-grows).

Build with the Lean checker available. Link the static archive and use the matching generated Rust module together.

```sh
cargo build --locked --release --bin laser
target/release/laser build examples/directory.lsrk --owner Directory --paged \
    --release --emit-abi target/pages --static-lib target/pages/libpages.a --json
```

```rust
let mut pages = directory::host::Session::new(1)?;
pages.create(0)?;
assert!(pages.put(0, 0, 12, 37)?);
assert_eq!(pages.get(0, 0, 12)?, 37);
assert!(pages.erase(0, 0, 12)?);
for () in pages.retire() {
    // Each step frees a data block and at most one table.
}
```

[observed] The [generator](../crates/laser-emit-c/src/owner.rs) builds a private native binding. It keeps every dynamic check. Lean checks portable IR and cannot verify the allocator or the generated binding. The [admission rules](../crates/laser-emit-c/src/paged.rs) restrict the owner to a closed module, scalar or flat numeric fields, and private numeric record arenas initialized with `arena_new(0)`. The host selects this representation once at build time. There is no conversion from a contiguous or fixed arena. A session is local to one thread. A native trap poisons that session until restart. The Rust wrapper owns the session allocation. The native provider owns the blocks.

[observed] The [backing](../crates/laser-emit-c/src/pages.c.in) starts each arena at four elements and doubles the first block up to 256. Later blocks contain 256 elements. Directory growth copies pointers and retains the previous smaller table so shrinking can release storage without allocating. A push can refuse. The directory reserves sparse links before moving entries out of a dense chunk. A refused insertion preserves logical contents, though physical capacity can change. A duplicate, the reserved slot, or lack of capacity returns false. Each arena is limited to 2,147,483,647 elements.

[observed] `a.pop()` removes the final Copy element of a mutable growable arena. It returns false on empty and true on removal. A contiguous arena retains capacity. A paged arena releases a block as it empties. The operation can release storage and never requests a new allocation. The verifier forgets prior length facts. [The regression test](../crates/laser-emit-c/src/storage_tests.rs) checks the final-element trap. [Binding tests](../crates/laser-emit-c/src/owner_tests.rs) exercise rollback, poison, cancellation and single-slot size hints.

[observed] The [retirement iterator](../crates/laser-emit-c/src/pages.rs.in) consumes the session. Its single-slot size hint counts remaining blocks without scanning the directory. A multi-slot iterator can skip empty slots in one call. Dropping the iterator early frees the rest synchronously. Explicit retirement lets the caller spread the work over several turns. The example does not provide a destructor for arbitrary payloads.

## Layout lifetime graph

[observed] [LayoutGraph](../examples/layout_graph.lsrk) combines constraint spaces, reference counts, token storage and a release queue. Its private arena rows can contain other Copy records with checked natural layout and scalar leaves. Direct nested fields, stored views, handles and owning row components remain outside this paged binding. A method can pass its borrowed scalar inputs and editable outputs through helpers for the duration of the call. The binding supports indexed loads and stores and checked little-endian reads of a byte slice. It rejects derived slices and borrowed results. If a call traps, discard all output even when an earlier write succeeded. The separate standalone page loan accepts no extra slice parameters.

```sh
target/release/laser build examples/layout_graph.lsrk --owner LayoutGraph --paged \
    --release --lean --emit-abi target/graph --static-lib target/graph/libgraph.a --json
```

[observed] Paging applies to all arenas in the owner. The [packed ring trial](../llp/0035-exact3-release-port.research.md#packed-release-ring) reduced idle storage after a queue spike, but slowed mixed and burst workloads relative to shipping Rust. Growth can still copy a variable number of directory pointers. Exact3 keeps its Rust implementation.

[observed] The [fragment experiment](../llp/0035-exact3-release-port.research.md#fragment-tickets-and-publication) adds a monotonic ID and a reusable slot per fragment. Validate both on access. The count includes tickets already assigned to queued releases. A direct release can spend only an unticketed reference. Tags 8, 9 and 10 identify a deferred final release, an inline child and a chunk cursor. For these tags, `advance` peeks. Hold the exclusive host storage borrow until `fragment_finish` consumes the head or reports refusal. Keep the payload intact on refusal. Publish the corresponding payload changes before any callback. Never replay a completion, even if the next job looks identical.

[observed] This private interface trusts the adapter to describe the outgoing references once and in order. Rust still owns the payloads, references held by unscheduled children, shared chunk storage and callbacks. The claim table retains its peak capacity for reuse. Allocation failures can invalidate the host session. The experiment does not supply general recovery from interrupted transfers.
