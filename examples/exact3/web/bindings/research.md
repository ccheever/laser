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

## Finite CSS choices and larger DOM templates

[observed] The K parser refused a function-typed parameter (LSR0005).
The printer issues a request index to its caller, default first. The
caller can stop after the first mapper error. After successful mapping
the printer consumes the replies exactly once per attempt. A capacity
retry reuses the immutable replies. This retains the refusal order
without passing closures through the ABI. The CSS and emitted JavaScript
are UTF-8, and zero uses Object.is to distinguish the sign bit. Base
006 number and fields supply the Rust-format decimal spelling. Vectors
include the smallest normal and largest finite binary64. No new language
form is proposed because the index protocol is sufficient for this
bounded callback.

Before timing the larger splicer, use the original dom function on the
four combinations of sheet and scan flags, each with the original row
template, pins and placement from the probe. Consume all bytes. Use
the same nine alternated pairs, Rust controls and uncertainty rule as
rollback. This captures real template sizes, copying and ownership in
the interface. It excludes style callbacks and end-to-end publication.

## Evidence at the expanded boundary

The [differential run](differential.json) compares 244 output vectors
and 1,748 query vectors. Duplicate queries share test code. All 715
tests passed native O3, ASan/UBSan and Pilot. Wasm matched 3,328
calls. Lean approved 597 sites with 304 residual runtime checks on each
target. The 34 named mutations changed an observed byte or answer.
The [audits](oracle/audits) sampled 40 mutations per implementation
file, 320 in all. The per-file sweeps refused 309 and exposed 11
survivors. Further probes cover truncated reads, the empty yes branch,
invalid selectors and UTF-8, and conditional rendering with bounded
storage. The [recheck](oracle/recheck.json) tries both positions when
the line has two identical operators. Only the two equivalent mutations
in [the ledger](mutation-survivors.tsv) remain. This is a sample.

The full linked run used c54e9d211, then the expanded K was linked
for all library, dimensions, root height and dependent tests. The
full run and focused run have separate hashes and failure logs. The
fresh focused workspace lacked the directory used for the route
history and URL ledgers. Creating target under that workspace fixed
both on an unchanged binary. The harness now creates it. The failed
first run remains in focused.json. A full rerun on the expanded
source has not been claimed. No row earns rung 3.

The primer fixtures are only observations on the private boundaries.
The Rust adapter still projects plan inputs, calls the constant
evaluator and resolves writer sources eagerly. Source work therefore
can occur before the proof refuses a slot. K preserves refusal values
on the harvested inputs. This does not prove integrated effect order.
The binding styles and membership surfaces still lack a complete K
census and publication owner. See [the lead requests](NOTES.md).

## Paired timing and memory

Both binaries ran 4,096 calls per sample on this shared host. The
second and eighth sorted ratios give a nominal 96.1% median interval
only with independent continuous observations. The medians of elapsed
times are separate statistics from the median of paired ratios.

| Workload | Median K / Rust time in ms | Median paired ratio and interval | Median K / Rust peak RSS in bytes | K / Rust sum of result capacities |
|---|---|---|---|---|
| [Rollback](baseline.json) | 5.796 / 2.875 | 0.979 [0.526, 2.016] | 2605056 / 2670592 | 1161216 / 430080 |
| [Row DOM](dom-baseline.json) | 76.907 / 32.269 | 2.437 [1.056, 3.704] | 2588672 / 2949120 | 20504576 / 6189056 |

Rust/Rust ratios ranged from 0.207 to 9.434 for rollback and 0.509
to 4.113 for DOM. Every checksum and call count matched. The larger
template shows a slowdown and greater reserved result capacity.
Rollback parity remains unresolved. The per-call arena, repeated
scans and large initial Rust output reserve are candidates for later
profiling. No integrated cost comparison or adoption is justified.
Keep shipping Rust. No compiler or language changes are requested.

The stock control reran all 46 failed web tests and all six failed
dependent tests in the restored workspace. All 52 failed again at
the same panic locations. Both focused dimension assertions also
reported identical actual and expected SHA-256 maps on stock Rust.
This comparison only covers the observed failures. stock.json records
the commands and oracle/stock-*.txt records the outputs.

## Compiler audit after the merge

The machine already used Update 4. No entry in SILENT-FINDINGS or
STALE-BASE named bindings. The production unit had no duplicate declarations,
unresolved names, f32 arithmetic, signed 64-bit slices or oversized Wasm
locals. The 32 KiB fixed output in the generated native test is absent
from Wasm. The replay uses dynamic eq_at needles after checking the range.
The new negative probe compares different equal-length values. A bounded
arena also checks its eighth and ninth pushes. The check verifies the
published snapshot and the byte identity of vendor copies at build time.
