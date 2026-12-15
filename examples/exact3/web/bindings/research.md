# Web binding experiments

Draft local research for LLP 0042, Language and Interop, 2026-12-15.
Author assessment only. The lane brief disallows independent reviewers,
so the Astra 6.3, Fable and Neon seats remain open.

## Rollback protocol

Primary baseline before measurement is a batch of four rollback calls,
including warm and cold success, missing and duplicate hooks. Compile
both at O3, consume every output byte, drop each result and alternate
order after a warm pair. Use the median of nine paired K/Rust ratios,
the second through eighth ratios for uncertainty and nine Rust/Rust
controls. Report peak process RSS and result capacity separately. The
decision requires the upper ratio below one and integrated evidence on
all primary paths. Shared-host observations can be correlated.

The Rust comparison uses the two original bodies directly. K includes
UTF-8 validation, the safe generated ABI, a private arena and a copy to
an owned result. The comparison includes those costs. Neither process
peak nor result capacity measures transient allocator traffic.

[observed] The first rollback run in rollback-baseline.json had a median paired
ratio of 0.542 with a central range of 0.172 to 2.362. Peak RSS medians
were 2,588,672 K and 2,670,592 Rust bytes. The small batches and large
Rust control spread leave parity unresolved. A private in-place shift
keeps repeated hooks ordered. Moving loop bodies to separate functions
allowed Lean certification. Keep this K syntax and revisit allocation
costs after integration. No language change proposed.

## Cache and scope hooks

[observed] 164 Rust answers including all five membership tests' input
families passed in three builds and 326 Wasm calls. Fourteen mutations
changed the output or status. A host reservation at __heap_base caused
a Wasm bounds failure at the 10,186-byte mutation template after smaller
arena calls. Reserving fresh host pages with memory.grow before the first
K call isolated them. The runtime scripts are committed byte literals.
An arena draft avoids a fixed template size and is dropped on every exit.
The existing rollback benchmark samples the same splicer, with no evidence
of parity for the larger templates. No language change proposed.

## Plan decisions

[observed] Plan reader, entry, types, opcode layout and decode are
unchanged local copies from exact3/plan. Base text 006 is joined in the
same module so that plan_utf8 can prove no_alloc. The shared plan
decoder owns operand widths, truncation and instruction order. There is
no duplicated decoder. For the scalar leaf walk a sentinel bit preserves
the depth of an all-composite stack. Each of 32 instructions can add
at most one value. Three 32-entry u64 arrays hold the saved stack,
locals and pending join result and target, 768 bytes before lowering.
No per-instruction heap allocation is needed. The stop proof keeps
16 eight-byte payloads until success. Equality is on raw bits to
preserve signed zeros. Slot decisions consume handlers, scheduled
writes, delivered values and special slots as separate sets.

[observed] The probe adds child functions to read private Rust results
without changing production bodies. The length fixtures supply actual
compiled rows. The writer fixtures exercise dependency decisions, while
the full document and the deliberately incomplete inventory need the
linked suite. Stop vectors preserve the source map's writer order,
including repeated expanded calls. They do not validate a K parser or
source resolver. The stand-alone compiler and parser groups lack the
CompileSession symbol and source map path used here.

[observed] 1,304 query rows and 164 byte rows ran in the differential
check. Identical query rows share tests. The 279 three-arm tests include
short buffers and invalid inputs. Wasm ran 2,213 calls. A test held a
shared facts view across a mutation and failed Law 1 with LSR1003.
Lending each slice at its use kept ownership visible. No syntax change
is proposed. Performance of the decision paths is unresolved.

## Writer inventory, visits and DOM

[observed] At this checkpoint 244 emitter rows and 1,718 query rows
passed 685 three-arm tests, 3,135 Wasm calls and 32 targeted mutations.
The Rust inputs include the deliberately incomplete writer inventory.
A K scratch byte per slot suffices to deduplicate arbitrary writer
order. The caller's cached set is still a Rust BTreeSet. The worst
case scans the whole slot domain even for one writer. The Rust
implementation may win for sparse plans. The first mutation sweep also
found missing malformed-reference and branch cases. The expanded
suite includes unpublished short output and malformed index tests.
Visit operations borrow frame and route identifiers and return a
depth or an optional pair, so resource quoting stays in its owner.
Base 006 radix owns decimal slot counts. The scope header crosses the
48-node boundary in the oracle. The viewport, shape and route facts
still need integration. These are partial sources and timing of the
new paths is open. No language extension proposed.
