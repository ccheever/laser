# Browser host port study

## Rate

Rust supplied 39 rate vectors including the sizes in pool/even.rs, both sides of the first price increase, the maximum and seeded sizes. The additive price mutation failed. The division still has a runtime check. In oracle/bench.txt each row records sum, Rust ns, K ns for one million calls in alternating order. Both paths need one u64 result and no heap allocation. The native K path includes the checked ABI call. Wide timing variation on the shared machine makes relative speed inconclusive.

## Ledger, pool and packets

A fixed source join keeps private helpers and borrowed data together. K owns the ledger, the inventory prefix, slot state, raw offsets, alignment and request progress. The caller supplies backing for two columns, lends packet bytes and constructs the Rust API types requested by the store. The generated bindings take scalar slices. A view into a session cannot outlive its caller. Host handles and Vec allocation calls stay in the adapter.

The unmodified native suites reached K via the reader's path import. Direct typed comparisons matter because a valid count does not prove the slices or earlier state survived a refusal. The trace covers an uncertain unit write, a retry, a refused flush, a reread after failed extension, a short file and a Busy hand-out. The reader also reopened crash images in its two hourly tests. The first pool sweep missed growth, read failure and the post-reservation directory transition. Added separate checks for those three paths.

The API's key validation, charge and word writer, the web store's shared types and Castagnoli checksum and the file layer's request definitions are unchanged vendored copies. There is no local substitute for the underlying store. The adapter calls the real typed Rust store at that dependency boundary. The worker integration therefore measures a mixed-language stack. The K tests replay selected transcripts. The full generated schedules run natively, without their enormous intermediate disks being serialized into K literals.

## Worker

The same Wasm imports ran against both modules on Node. The harness compares the order and byte ranges of effects, visited rows, details after pointer normalization, debt queries and SHA-256 of every raw file after every request. Four failed length completions precede the successful open. This does not exercise browser locking, OPFS or an actual exhausted allocator. The host retains Vec storage, pointer lifetimes, mapped errors and Rust WebStore objects. Compiler-generated C is compiled freestanding for the Wasm link with contraction disabled.

## Evidence and limits

The complete native run passed 106 regular and 41 hourly web-host tests, plus 42 regular and two hourly reader tests. The reader directly includes the pool despite the lack of a Cargo reverse dependency. Test-only seeds use their original ordinals. They execute the wrong behavior on purpose so the original negative tests can detect it.

The worker comparison now refuses a skipped preparation by failing the hand-out flush on raw file 3 following a successful commit. Before that addition the control returned zero without updating the pending result and still passed. The final comparison covers 46 worker calls and 87 file effects. The 22 skipped-entry controls return default values without calling K. The oracle rejects each. The named example's 36 cases match the Rust JSON including the newline. It uses the K memory registry and reduces overwritten large values to their validated byte charge.

The other sampled survivors were unknown allowance below minus one, file dispatch outside visit, a non-Busy commit refusal and exact directive capacity. All have witnesses now. The recorded sample refused 47 of 47 faults. Sampling does not establish completeness for other possible mutations. Generator counts and acceptance splits are in evidence.json. The million unit cases test classification including later layouts, lengths below a unit and bit flips. The generator compares normalized typed results, not just successes.

The worker build retained 355 checked sites. In addition to the 112-byte ledger backing, the inventory uses two u64 columns with 32 bytes of metadata. Twelve slots need 224 bytes before the host's allocation headers. Both implementations reuse one 4096-byte unit buffer per scan. The native paired rate benchmark excludes these larger paths. No integrated throughput or shipping parity claim follows.

The host still supplies synchronous import operations and owns actual Rust object lifetimes. K cannot directly import a Wasm file function or store a borrowed input slice in a record across calls. The host code keeps the Rust directory and answer objects alive and projects result offsets. The release worker remains an experiment with partial host rows. No independent review was performed.

## Timing and verification notes

The final seven alternating pairs gave medians of 495,041 ns in Rust and 749,833 ns through K per million calls. K was slower in every pair. This is a boundary-sensitive scalar microbenchmark, with no heap allocations on either side. The full store remains unmeasured for performance. The inventory test also verifies the allocation ceiling and detects the growth seed. The evidence for allocator exhaustion is weaker than for a refused file effect.

As in LLP 0041's advice on parallel handoff and LLP 0041.004's conversion rules, the host keeps ephemeral references and K carries fixed-width progress. The K compiler accepts native record imports, but the web and memory stores' private records and helpers require a fixed join. The check compares the vendored files with their providers. The generated code is build output.

The combined repository check reported `caps tests: spawnSync ... ETIMEDOUT`, `issues: spawnSync ... ETIMEDOUT`, `LLP references and metadata: spawnSync python3 ETIMEDOUT` and `Gate exceeded its 60-second budget` after 60.23 seconds. The separate results are in the lane report.

All four components passed separately, including 22 budget tests and 2,305 checked references. A second combined run passed in 24.21 seconds.
