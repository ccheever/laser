# Browser host port study

## Rate

Rust supplied 39 rate vectors including the sizes in pool/even.rs, both sides of the first price increase, the maximum and seeded sizes. The additive price mutation failed. The division still has a runtime check. In oracle/bench.txt each row records sum, Rust ns, K ns for one million calls in alternating order. Both paths need one u64 result and no heap allocation. The native K path includes the checked ABI call. Wide timing variation on the shared machine makes relative speed inconclusive.

## Ledger, pool and packets

A fixed source join keeps private helpers and borrowed data together. K owns the ledger, the inventory prefix, slot state, raw offsets, alignment and request progress. The caller supplies backing for two columns, lends packet bytes and constructs the Rust API types requested by the store. The generated bindings take scalar slices. A view into a session cannot outlive its caller. Host handles and Vec allocation calls stay in the adapter.

The unmodified native suites reached K via the reader's path import. Direct typed comparisons matter because a valid count does not prove the slices or earlier state survived a refusal. The trace covers an uncertain unit write, a retry, a refused flush, a reread after failed extension, a short file and a Busy hand-out. The reader also reopened crash images in its two hourly tests. The first pool sweep missed growth, read failure and the post-reservation directory transition. Added separate checks for those three paths.

The API's key validation, charge and word writer, the web store's shared types and Castagnoli checksum and the file layer's request definitions are unchanged vendored copies. There is no local substitute for the underlying store. The adapter calls the real typed Rust store at that dependency boundary. The worker integration therefore measures a mixed-language stack. The K tests replay selected transcripts. The full generated schedules run natively, without their enormous intermediate disks being serialized into K literals.

## Worker

The same Wasm imports ran against both modules on Node. The harness compares the order and byte ranges of effects, visited rows, details after pointer normalization, debt queries and SHA-256 of every raw file after every request. Four failed length completions precede the successful open. This does not exercise browser locking, OPFS or an actual exhausted allocator. The host retains Vec storage, pointer lifetimes, mapped errors and Rust WebStore objects. Compiler-generated C is compiled freestanding for the Wasm link with contraction disabled.
