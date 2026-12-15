# Display inspection study

[Observed] The initial carried-style pass used the style roster from the
schema disposition test, four boundary IDs and 32 deterministic random IDs.
One neighboring-ID mutation failed. The original release libraries here
contain LLVM 23 bitcode. Passing ThinLTO to rustc let Rust link it before
Apple's LLVM 21 linker. Native Laser tests use the platform linker on Darwin
because ld64.lld 21 rejected the SDK's arm64e.x1 TAPI architecture.

The paired [baseline](baseline.txt) counts six hits in 65,536 ID queries
on each side, with no working heap in either predicate. Eleven timed pairs
after warmup had medians of 33,833 ns Rust and 69,542 ns K. Combined peak RSS
was 2,031,616 bytes. Calls include Rust's black box and K's checked FFI.
The long tails on this shared host preclude a parity claim.

[Observed] Adding the plan scan and formatting raised this to 332 distinct
answers and 41 test functions. Skipped nodes, direct and nested strings,
the TextInput exception, all twelve edges and UTF-8 diagnostic text are in
the corpus. The test builds the projection from Rust rows including raw
instruction bytes. K walks the pinned plan layout and borrows the base
validator and radix formatter. The Rust boundary supplies storage and
interns the finite result dictionary for static Rust lifetimes. A short
output discards the dirty prefix. Input is a decoded plan, so this scan
cannot substitute for bytecode validation.

[Observed] A scratch observer at the display_in_scope boundary harvested 535
calls (206 distinct) from the unchanged crate tests. All 206 replayed on
the three Laser arms. The projection retains the other groups' instruction
order, component scopes and flow verdicts. K resolves the dependencies by
repeated scans. Its fixed point leaves cyclic inputs unavailable. In the
worst case this revisits each body once per dependency level. Slot order
is enforced separately. Pending frame paths are deduplicated by caller,
depth and remaining budget. Breadth-first traversal suffices because all
paths must agree and the callbacks are pure.

[Observed] Selection, grid, panel, offset and positioning functions joined
in scratch with the scope. All three assigned Rust modules were replaced
for the adapter run. The upstream census error persisted with identical
candidate bytes. Sibling groups still supply code walking, theme, catalogue,
layout callbacks, style parsing, region membership and literal semantics in
the Rust integration. These are projection inputs to this port.

## Final design and evidence

[Observed] The K library has 1,132 production lines in 13 fragments.
The Rust boundary is substantial because each callback has a different
borrowed signature. Query projects decoded rows and strings, never Rust
pointers. Immutable inputs can be repeated across calls. K builds readiness,
cycles, panel safety and root proof state in the loan and controls its
publication. There is no persistent allocator in this group. The owner
supplies capacity, grows on a frame retry and releases at admission end.
The offset proof initially invoked the parser too early. Now K rejects
duplicate or unwritten heights before requesting a scalar, asks for the
top witness before bottom regardless of declaration order and only commits
a completed parent proof. Tests check the pending reply as well as the
published cache.

[Observed] Unmodified copies of base snapshot 004 text.lsrk and radix.lsrk
supply UTF-8, whitespace and digit writing. plan/code/layout.lsrk supplies
the instruction layout. The group-local byte and number appenders, string
equality, direct-expression reader and dictionary implement the remaining
small operations. There is no external math library call in these paths.
No local copy of the lead's schema is required. Native record imports
cannot remove the assembly step for the shared wasm32 test source or the
private helper calls.

[Observed] The release library has 693 Lean-approved and 655 residual
sites. The replay and wasm32 build each have 802 approved and 687 residual
sites. Residual checks stay enabled. The Rust differential covers 671
distinct answers from the public harness and 206 scope traces. An observer
renames the reference scope entry in a disposable copy and records its
inputs and answer without changing its body or any test. The independent
adapter run replaces all three modules. Integration tests exercise cache
reuse across bindings. The scope TSV replays each distinct input cold.
The other methods use targeted public vectors and internal boundary
cases. We have no call-by-call transcript for every style or promotion
operation. There are no assigned Rust test files.

[Observed] With RUST_TREE pointing to an absent directory, the K release
build and both standalone packet probes succeeded. Native and wasm32
each checked all 1,014 packets including 137 private checks. The batched
suite ran 97 functions on the three Laser arms and 97 under Node. The
three deliberate alterations changed a carried ID, the TextInput branch
and a diagnostic string. Each failed its Laser test subset. The additional
kmutate run samples six faults per implementation file with seed 1 and
checks each against the packet corpus using the native development build.
Earlier samples exposed weak checks for short output, exact-size inputs,
duplicate callers, control-flow dependencies, selection flags, malformed
ordinals, grid choices, panel edges, percentage proofs and viewport
exceptions. The new boundary packets exercise those paths. This sample
does not establish exhaustive mutation coverage.

[Limit] The direct dependent is exact-engine-origin. Other candidates
failed on the stock tree as detailed in [BLOCKERS.md](BLOCKERS.md).
The failure of the pinned census prevents a passing integrated result.
The lead's combined source needs two other groups' vendor helpers.
[NOTES.md](NOTES.md) records the successful supplemental build. It
does not establish full K session integration.

[Limit] The predicate benchmark includes FFI, measures combined process
RSS and says nothing about peak memory of the integrated projection.
Re-scanning tables to resolve dependencies and projecting whole nodes
can cost more than the original indexed structures. The remaining work
for a whole-crate timing study is to link the other providers in K and
measure a full admission with real plans. No performance parity claimed.

[Observed] The [repeat on the final library](baseline.final.txt) had Rust
times of 33,208–33,875 ns and K times of 65,292–65,833 ns per scan.
Medians were 33,458 ns and 65,708 ns respectively. The median paired
difference was 32,083 ns. Both counted six every time. The combined
process peaked at 2,031,616 bytes RSS again. This is an observed slowdown
for this FFI microbenchmark. The data do not isolate call cost from
predicate execution.
