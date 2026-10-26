# The remaining scalar gap: copies, value placement, and unfused recipes

**Status:** Unverified measurements and prospective proof pricing; no proofs
**Author:** Codex, lane sc-s4vec, session 2
**Date:** 2026-10-26 UTC

[observed] On the accepted concatenation, `all-postopt` executes
**145,935,366** core instructions; arm (c) executes **64,016,356**.
The difference is **81,919,010**, or **56.455 instructions/input byte**.
The instruction ratio is **2.280×**, against **1.77–1.78× elapsed time** in
two new interleaved sessions. Process cycle accounting estimates **6.52–6.54
IPC for all-postopt**, versus **5.04–5.11 for arm (c)**. Extra instructions
explain the direction of the gap; higher throughput partly offsets them.

[observed] Register copies contribute **57.9% of the instruction difference**;
explicit address arithmetic **15.1%**; directly addressed private memory
**12.3%**; compare/branch work **9.3%**. Signed offsets in other classes make
the complete table sum to 100%. These are instruction shares, **not cycle
shares**. An additional copy-routing ablation removes 22.0 M instructions
but saves only 7.3–7.4% of time. Fusing just the root newline loop removes
24.6 M and saves 8.8–9.1%. They close about **17% / 20–21% of the elapsed
gap to clang**, separately; their overlapping gains cannot be added.

[inferred] The next measured lever is operand/result routing and fused
predicate/address recipes, followed by keeping state and descriptors in
usable locations. Ordinary register reuse is already present in the measured
`all-postopt`; proving that existing prototype cannot claim another speedup
on top of this row. The data does not price a route all the way to parity,
or justify resuming a 28–60 lane-hour allocation attempt for that purpose.

## Boundary and sources

[observed] Governing context: [SEARCH.md](../../../SEARCH.md),
[LOWERING.md](../../../LOWERING.md), [SHAPE.md](SHAPE.md), [VECTOR.md](VECTOR.md),
and [LLP 0002.003 §§11.5, 11.7, 11.8](../../../../llp/0002.003-validated-native-backend.rfc.md#115-for-ccheever).
Foundation is empty. This is a measurement assignment, not a new compiler
or proof layer. Frozen S2 IR, S3 theorem, admission audit, literal, default
arm (d), s4homes, and existing tracked sources are unchanged. No held-out
input, remote command, subagent, index operation, or commit was used.

[observed] Input: only the existing 310 dev files, 32 goldens, and
`showcase/lexer/bench/raw/dev-accepted.cat`. The latter has **1,451,061 bytes,
259,741 tokens, zero refusals**, SHA-256
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
All timings here are **unofficial, shared Studio B**, Apple M5 Ultra/macOS
Arm64. Toolchain is the VECTOR.md toolchain: clang 21.0.0, Rust 1.99.1,
Lean 4.34.1, Node 26.11.1, Python 3.9.6.

[observed] Sources introduced here:
[gap_count.py](gap_count.py) constructs counter builds;
[gap_driver.rs](gap_driver.rs) supplies the common harness and repeated-call
cycle boundary; [gap_usage.c](gap_usage.c) reads process accounting;
[gap_measure.py](gap_measure.py) checks bindings and runs rotated sessions;
[gap_analyze.py](gap_analyze.py) produces categories and summaries;
[gap_recipes.py](gap_recipes.py) constructs two additional unverified
ablations. Generated assembly, objects, executables, counters, source
snapshots, timing rows, summaries and logs are under ignored `raw/gap-*`.
Equality receipts are `raw/shape-gap-{final,copies,newline}-equal.json`.

## Counting method and checks

[observed] Clang is run with the ordinary arm-(c) flags:
`-std=c11 -O3 -ffp-contract=off -mcpu=native -g -w
-fno-strict-aliasing -DLSR_COUNT_ALLOC`, changing `-c` to `-S`.
Reassembling this uninstrumented assembly reproduces **every byte** of the
existing arm-(c) object's 14,536-byte text section, SHA-256
`b03dd615fb0ae29790072be2e8c6ecf8eb53d3af6268d31a19aa6f7827a790cd`.
The walker uses VECTOR.md's flags without `LSR_COUNT_ALLOC`; its 11,288-byte
text section also reproduces exactly, SHA-256
`da310948f9507ea18d3d56bd66e52a0c5e6985f221f9d93ba393c54ceca66f2f`.
Source: `raw/gap-object-equality.json`. An initial walker build accidentally
enabled the allocation-count macro; it was corrected before final counts
and timings.

[observed] A software counter is inserted at every function entry, branch
target, LLVM basic-block label (including indirect jump targets), and
fallthrough after a branch/call/return. Each original instruction receives
its block's visit count. Totals are the sum of those counts, **excluding
all probes**. The same parser/probe method is applied to S3 and all-postopt
assembly, not a separately inferred C cost model. Original instruction text,
assembly line, labels, source locations and inline call-site locations are
retained in `gap-*-blocks.json`; visits are in `gap-*-counts.txt`.

[observed] Probes save x16/x17 and NZCV below Darwin's 128-byte red zone,
restore SP and flags, and touch no SIMD register. One clang byte jump table
is widened together with its load; short TBZ/TBNZ branches receive local
trampolines. Those changes exist only in counter builds and preserve the
original dispatch decisions. Original table-load/branch instructions each
retain weight one; trampoline words retain weight zero. Initial assembly
attempts exposed the byte-table and test-bit displacement limits, then the
need for Mach-O-local trampoline labels. Final counter builds pass all
comparisons. No instrumented executable enters a timing table.

[observed] Independent method check: the new probes reproduce SHAPE.md's
**650,328,387 S3 instructions exactly**, including every nonzero per-function
count, and reproduce **145,935,366 all-postopt instructions exactly**.
Arm (c)'s selected static bridge/`_f_*` intervals total **3,474 words**, also
matching SHAPE.md. Arm (c) has **no executed external library call** on this
input. Thus its core count needs no omitted-library correction. Sources:
`gap-{baseline,all-postopt,arm-c}-dynamic.json`, `gap-arm-c-blocks.json` and
the pre-existing `bc-static.json`.

[observed] Before timing, all **16 selected binaries plus arm (b)** passed
span equality on all 310 dev files, the accepted concatenation, and all 32
goldens. This includes both instrumented and uninstrumented versions of
S3, all-postopt, arm (c), walker, `-O1` and `-fno-inline`. Both additional
ablation/counter pairs separately passed the same comparisons before their
timings. Every applicable new harness also passes the common expected
golden projections. Logs: `raw/shape-gap-*-{dev,cat,golden-spans}.log` and
`raw/shape-gap-*-goldens-*.log`.

## Comparable totals and per-function attribution

[observed] Executed **original core instructions**, not sampled PCs or
static size. Attribution uses compiled function intervals, as in SHAPE.md.
Clang inlines `scan_line`, `ident_end`, trimming, vendor and template work
into `f_lex_spans`; zero standalone cost does not mean that work vanished.
Sources: `raw/gap-*-dynamic.json`.

| Compiled function | all-postopt | arm (c), O3 |
|---|---:|---:|
| lex_spans / f_lex_spans | 58,342,192 | 54,777,735 |
| scan_line | 80,221,346 | inlined above |
| emit | 0 (inlined) | 9,238,560 |
| trimmed_end | 4,215,037 | inlined above |
| at | 310,707 | inlined above |
| ident_end | 29,677 | inlined above |
| vendor_end | 81,081 | inlined above |
| frame | 154,606 | inlined above |
| template_end | 2,580,720 | inlined above |
| C bridge | included in root | 61 |
| Other standalone functions | 0 | 0 |
| **Total** | **145,935,366** | **64,016,356** |
| **Instructions/byte** | **100.5715** | **44.1169** |

[observed] Debug inline locations give a finer, incomplete split of clang's
54,777,735 root instructions: **29,758,889** have `scan_line` in their inline
chain, **20,612,690** have only root work in that chain, and **4,406,156**
are unattributed (mostly line-zero scheduling/merge instructions).
The scanner calls `f_emit` 218,898 times; root calls it 24,222 times.
Every accepted-path call executes 38 instructions, so their emit charges are
**8,318,124 / 920,436**. Inclusive identified regions are therefore
**38,077,013 scanner / 21,533,126 root**, plus the **4,406,156 unknown**
and 61 bridge instructions. This does not silently assign line-zero work
to a favored region. The whole-core category subtraction below avoids that
debug-attribution uncertainty. Sources: `gap-arm-c-categories.json`, original
`main.c` definitions at lines 1513/2303, and inline-location records.

[observed] The C walker's core executes **44,730,856 instructions**
(**30.8263/byte**): `vector_ceiling` 41,625,323; `vendor_end` 41,411;
`template_end` 1,189,257; `punct` 1,874,865; others zero. Its one external
site, `__memcpy_chk`, executes **24,331 calls** for indentation snapshots.
Process accounting below measures approximately **45.77 M instructions**
including those copies and driver/kernel overhead. The roughly **1.04 M**
difference is not presented as an exact library-only count. This exclusion
does not affect the all-postopt/arm-(c) comparison, whose external counts
are both zero. Sources: `gap-walker-dynamic.json`, `gap-cycles-*.jsonl`.

## Time, cycles, and IPC

[observed] Unchanged `bench/run.mjs`, two sessions, **nine rotated rounds,
50 timed samples/process, five warmups, batch one**; session two reverses
the binary list. Each cell is the median of nine process medians, with
their min–max. All **180/180** main timing rows have the input/output counts
above and `official:false`. Controls and replacement harnesses are in the
same sessions. Raw: `gap-timing-{1,2}.jsonl`; summary: `gap-results.json`.

| Row | Session 1 ms [range] | Session 2 ms [range] |
|---|---:|---:|
| arm (b), unchanged | 1.519 [1.492–1.537] | 1.513 [1.501–1.727] |
| arm (c), ordinary binary | 2.941 [2.916–3.032] | 2.966 [2.920–3.020] |
| S3, ordinary arm (d) | 32.545 [32.425–33.169] | 32.787 [32.311–33.192] |
| all-postopt, original harness | 5.211 [5.169–5.568] | 5.268 [5.206–5.960] |
| C walker, original harness | 2.684 [2.673–2.715] | 2.725 [2.683–3.003] |
| arm (c), new measurement harness | 2.932 | 2.947 |
| all-postopt, new measurement harness | 5.251 | 5.250 |
| C walker, new measurement harness | 2.723 | 2.729 |

[observed] The earlier kperf interface remains unavailable; no counting
configuration or machine setting was changed. A different **read-only**
interface works: `proc_pid_rusage(getpid(), RUSAGE_INFO_V4, ...)` returns
nonzero `ri_instructions` and `ri_cycles`. Local SDK authority:
`sys/resource.h:289–326` and `libproc.h:111`; [gap_usage.c](gap_usage.c) uses
the SDK struct rather than assumed field offsets. Separate counter-accounting
sessions rotate six uninstrumented binaries over nine rounds, reversing
order in session two. Five calls warm the buffers; accounting brackets
50 lexer calls, with allocation, input reading and output projection outside.
The process remains single-threaded. Raw: **108/108** successful rows in
`gap-cycles-{1,2}.jsonl`.

[observed] Cycle figures below are median process cycles per call. IPC is
the median of **software core instructions / process cycles per call**;
it is an estimate because the accounting interval also includes the small
driver and kernel cost. Median process instruction totals agree with software
counts within **0.008–0.040% for S3**, **0.010–0.015% for all-postopt**,
**0.016–0.017% for arm (c)**, and under 0.02% for O1/no-inline. Walker's
2.32–2.33% excess includes its explicitly excluded copy routine. These are
independent checks of the software totals, not corrections forced to match.

| Core | Cycle session 1 M/call | Session 2 M/call | Estimated IPC, session 1 / 2 |
|---|---:|---:|---:|
| S3 | 137.880 | 139.011 | 4.717 / 4.678 |
| all-postopt | 22.304 | 22.377 | **6.543 / 6.522** |
| arm (c), O3 | 12.697 | 12.518 | **5.042 / 5.114** |
| C walker, excluding library from numerator | 11.653 | 11.575 | 3.839 / 3.864 |
| C walker, process instruction numerator | same | same | 3.933 / 3.954 |

[observed] Effective cycles/wall-nanosecond are about **4.23–4.26** in these
runs; no nominal CPU frequency is assumed. The cycle ratio is
**1.757× / 1.788×**. The decomposition
`cycles_d/cycles_c = (instructions_d/instructions_c) * (IPC_c/IPC_d)`
gives the same result, up to the stated process overhead/median convention.
Using the common-harness times alone gives **28.0 / 27.7 GIPS** for
all-postopt and **21.8 / 21.6 GIPS** for arm (c).

[inferred] This is predominantly an instruction-volume problem, with an
IPC advantage for all-postopt rather than an IPC deficit. It does **not**
follow that removing a third of its cheap moves saves a third of its cycles.
Likewise the C walker saves roughly 29% of clang's process instructions but
only roughly 8–9% of time: its instruction mix sustains lower IPC. Neither
accounting nor these timings provides per-PC stall/misprediction/cache data.

## Instruction gap by class

[observed] Exact signed subtraction, every original core instruction in
one class. `mov` register-to-register is a copy; immediate `mov`/`movk` and
`adr[p]` are constants/pool addresses. Private-relative memory means `[x6]`
in the prototype and `[sp]`/`[x29]` in clang; accesses through aliases remain
in other memory. Address arithmetic is the **within-block producer slice**
of memory base/index operands, propagated through moves/arithmetic, counting
each arithmetic PC once. Folded addressing is charged as one memory
instruction. Cross-block producer arithmetic stays in other arithmetic.
This is a reproducible syntactic partition, not an alias proof or a claim
that every address producer is removable. Sources: `gap_analyze.py`,
`gap-*-categories.json`, `gap-results.json`.

| Class | all-postopt M | arm (c) M | Extra M | Extra/byte | Share of 81.919 M gap |
|---|---:|---:|---:|---:|---:|
| Register copies | 50.162 | 2.750 | **47.412** | 32.674 | **57.88%** |
| Explicit address arithmetic | 12.822 | 0.470 | **12.352** | 8.513 | **15.08%** |
| Direct private-relative loads/stores | 12.496 | 2.406 | **10.091** | 6.954 | **12.32%** |
| Compare, Boolean materialization, branch/layout | 46.931 | 39.294 | **7.637** | 5.263 | **9.32%** |
| Scalar constants and pool addresses | 5.223 | 2.030 | 3.193 | 2.200 | 3.90% |
| Other memory: source, output, state, aliases | 9.284 | 6.120 | 3.164 | 2.180 | 3.86% |
| Other bit operations/width normalization | 3.363 | 1.368 | 1.995 | 1.375 | 2.44% |
| Call/return opcodes | 0.142 | 0.486 | **−0.344** | −0.237 | −0.42% |
| Other arithmetic | 5.511 | 9.092 | **−3.580** | −2.468 | −4.37% |
| **Total** | **145.935** | **64.016** | **81.919** | **56.455** | **100%** |

[observed] Gross hot-region counts, before the cross-program subtraction;
clang's root contains the inlined scanner and helpers. This preserves the
same compiled-function attribution as SHAPE.md without pretending those
symbol columns describe equivalent source regions.

| Class, M instructions | all scan_line | all lex_spans | clang f_lex_spans | clang f_emit |
|---|---:|---:|---:|---:|
| Register copies | 27.357 | 19.224 | 2.507 | 0.243 |
| Direct private-relative memory | 5.962 | 5.911 | 1.919 | 0.486 |
| Compare/branch | 26.243 | 18.708 | 35.647 | 3.647 |
| All arithmetic | 9.657 | 7.944 | 7.860 | 1.702 |
| Constants/pool addresses | 2.926 | 2.111 | 1.544 | 0.486 |

### lex_spans: a byte loop accounts for 30% of the instruction difference

[observed] The physical-newline loop visits its byte body **1,451,061**
times and advances on **1,423,147 non-newline bytes**, across 27,914 lines.
Original all-postopt labels `L1d0–L238` (actual assembled offsets
`0x124–0x188`) execute **36,136,955 instructions**. Clang's corresponding
blocks 38–40 execute **11,524,746**. Difference: **24,612,209**, or **30.04%**
of the whole gap. These are exactly matched loop events, not a PC sampler.
The frozen source is `fragment/ir/F0017P0000.lean`, `LaserFragment.stmt_935_0`, its
`while@5479` preparation and increment. Raw side-by-side blocks are in
`gap-{all-postopt,arm-c}-hot.txt`.

[observed] The prototype performs two cursor comparisons and creates their
Boolean values before the byte load. It then materializes newline equality,
inverts it through an immediate-one XOR, copies the Boolean again and
branches. Cursor increment moves through x0/x4. The hot-loop accounting is
**20 instructions/visited byte + 5/non-newline byte**. Clang uses
**5/visited byte + 3/non-newline byte**, including a retained source-index
check. Representative loaded-byte/test sequences:

```asm
// all-postopt: address, load, materialized comparison, Boolean inversion
lsr x0, x13, #0
ldr x1, [x6, #0x4b60]
add x0, x1, x0
ldrb w0, [x0]
mov x3, x0
cmp x3, #10
cset x0, eq
mov x1, #1
eor x0, x0, x1
mov x3, x0
mov x0, x3
cbz x0, done

// clang, after its two-instruction source-index check
ldrb w11, [x25, x13]
cmp w11, #10
b.eq done
```

[inferred] A result/operand recipe can remove copies and fold addressing;
condition-context lowering can branch directly on flags. Eliminating the
**duplicated semantic comparison** and reusing the source base across the
loop require a larger local rewrite/dataflow fact or a function-local IR
refinement. The measured eight-instruction replacement below combines those
mechanisms; it is not evidence that branch threading alone buys 9%.

### scan_line: output addresses, indirect state, and identifier tests

[observed] The common inlined token-store block (`L76e4–L77dc`, block 860)
executes **61 instructions × 218,898 visits = 13,352,778**. It reloads the
ntok pointer, dereferences ntok, shifts by four and reloads the token base
for **each of four fields**, then repeats the ntok load to increment it.
Each field address passes through x0/x3/x1. Clang's accepted emit payload
uses one indexed address and paired field stores:

```asm
// all-postopt repeats this prefix for each field, then adds field offsets
ldr x16, [x6, #0x43d0]
ldr x0, [x16]
lsl x0, x0, #4
ldr x1, [x6, #0x46b8]
add x0, x1, x0
mov x3, x0
// ... normalize value; move address to x1; str w0, [x1]

// clang's f_emit payload (checks/prologue occur separately)
ldr w12, [x5, #24]
orr w11, w1, w11, lsl #8
ldr x13, [x0]
add x8, x13, x8, lsl #4
stp w9, w10, [x8]
stp w12, w11, [x8, #8]
```

[observed] The complete accepted `f_emit` is **38 instructions/call**, with
capacity, conversion and overflow checks still present. Thus the payload
excerpt is not used to claim a six-instruction complete emit. The prototype's
61-word block and clang's whole emit are recorded separately; scanner call
preparation and continuation also cost instructions in clang.

[observed] The identifier loop reads **637,253 bytes** in both versions.
The prototype's table-read/test block alone executes **13 × 637,253 =
8,284,289** instructions, plus its five-word cursor comparison, copied
increment and branches. Clang's ordinary word-test block is **8 × 637,253 =
5,098,024**, using indexed byte loading and `ccmp` chains; it still has
separate cursor/source bounds checks, hyphen/lookahead and loop increment.
This does not credit a table/NEON algorithm change with the difference.

[observed] Of all-postopt's **12,496,254** direct private accesses,
**5,414,272** touch buffer descriptors, **3,359,518** inout-pointer homes,
**2,536,299** originally register-assigned homes, **905,981** other local
homes, **280,164** result/link slots, and 20 host saves. The scanner alone
has **2,287,533 descriptor accesses + 3,140,539 inout-pointer-home accesses**.
Role attribution uses exact `shape-all-base.json` offsets; it does not label
all private traffic as register spills. Descriptor/pointer homes constitute
**70.2%** of these direct accesses. The existing promotion prototype excludes
parameters/indirect and address-taken homes (`promote.py:candidate_slots`).

[observed] Bounds/overflow **proof guards already emit zero instructions**
in this lowering (SEARCH.md and `Statements.statement`). Their share of
extra executable work is therefore **zero**. Explicit conversion predicates
are different: a common scanner column-range test still executes two
constant words plus `cmp; b.hi`, **875,592 instructions**, a **1.07% subset**
of the gap, overlapping the constants/compare bins above. That is not a
complete all-predicate-elimination estimate. Clang has not eliminated all
checks either: **8,008,722** counted instructions carry the `lsr_index`
source line, and its newline loop retains one compare/branch source check
per byte. A blanket check-elimination explanation for this gap is false.

[observed] `number_overflows` and `threshold_digit` have **zero calls** in
all-postopt, arm (c) and the walker on this accepted input. Redundant loads
of the **threshold pool contribute zero** here. The identifier tables are
different pools; their loads/addresses are counted. Remaining call/return
opcodes favor all-postopt by 344,233 instructions; call setup, saved homes,
descriptors and spills are charged to the memory/copy/constant bins instead
of being omitted. Simple BL/RET elimination cannot explain the residual.

## Two measured ablations: instruction shares differ from cycle shares

[observed] [gap_recipes.py](gap_recipes.py) constructs independent variants
from the exact all-postopt image. `copies` propagates register aliases through
memory operands, store values and conditional branch operands, then removes
dead recipes; the existing pass omitted these operand positions. It also
recognizes zero-shift copies. `newline` replaces only the matched 25-word
root loop with eight scalar instructions, fusing tests and indexed loading;
the original slice is checked in full and the existing liveness analysis
checks discarded scratch values at its exit. Neither variant is a proof,
accepted compiler change, or a proposed handwritten serial-function proof.

[observed] Both pairs passed dev/golden equality before two new nine-round
sessions, with arm (b), arm (c), and all-postopt controls. **90/90 timing
rows and 72/72 cycle rows pass**. Sources: `gap-ablation-{timing,cycles}-{1,2}.jsonl`,
`gap-{copies,newline}-dynamic.json`, equality receipts, `gap-results.json`.

| Variant | Core instructions | Session 1 / 2 ms | Session 1 / 2 M cycles |
|---|---:|---:|---:|
| all-postopt control | 145,935,366 | 5.203 / 5.206 | 22.227 / 22.787 |
| copy routing | **123,960,687** | **4.822 / 4.819** | **20.515 / 21.093** |
| fused newline loop | **121,351,071** | **4.743 / 4.733** | **20.124 / 20.985** |
| arm (c) control | 64,016,356 | 2.928 / 2.928 | 12.518 / 13.200 |

[observed] Copy routing removes **21,974,679 instructions (15.1%)**, while
time improves **7.3–7.4%**, cycles **7.4–7.7%**. The root rewrite removes
**24,584,295 (16.8%)**, while time improves **8.8–9.1%**, cycles **7.9–9.5%**.
The newline variant remains **1.62× arm (c)**; the copy variant **1.65×**.
These independent variants overlap, so they establish neither a combined
gain nor the cycle cost of all 47.4 M extra copies. Unmeasured cache/branch
effects and scheduling remain possible; no causal cycle percentages are
assigned to the global instruction classes.

## Which proof layer could remove each class?

[observed] `atomicWide`/`atomicOperands` are named in the brief but are not
in this worktree's starting main. A read-only sibling snapshot from
`../sc-s4qexpr`, HEAD `7697331672786cdde070922140aa0ac0d6b10f17`, is retained
in `raw/gap-recipe-{Symbolic.lean,RECIPE-SPLIT.md}` with receipt
`gap-recipe-snapshot.json`. `Symbolic.lean` SHA-256 is
`45d2b4b4a58cfae1870c8f9f13b4b7cbfcfbf25a426a2e6af9115ced2270be09`.
The option sends literal/local/buffer-length RHS leaves directly to x1,
preserving the LHS in x0. It does not route arbitrary results to their final
register or maintain a cross-statement cache. This lane does not claim to
have checked that sibling's proofs or its current integration status.

[inferred] Prices below are **additional lane-hour estimates, not proofs or
authorized budgets**, with at least factor-two uncertainty. Classes overlap
in proof infrastructure and the estimates must not be added. SEARCH.md
prices reusable allocation at **14–30 h**, scalar postopt at **22–42 h**,
combined recipes at **10–20 h**; §11.8 budgets allocation conservatively at
**28–60 h**. SHAPE.md prices the complete `all` IR refinement at **11–26 h**
plus **0.25–1 h** transport/instantiation, excluding those lowering layers.
The sibling recipe plan's **4–8 h remaining generic integration** is a
recorded estimate, not a new measured rate.

| Counted class | Removing mechanism / layer | Price source and uncertainty |
|---|---|---|
| Copies: 57.9% of instruction gap | Direct result destinations, full operand-use forwarding, coalescing. Local expression recipes can avoid x0/x1 shuttles; cross-block aliases need checked dataflow. Shared-register allocation alone is already included in all-postopt. | Atomic-style local kernel **1–3 h**, integration **2–6 h**, guessed from SEARCH/S3 row costs; full coalescing/dataflow can enter the existing **14–30 / 28–60 h** allocation scope. The measured 7% ablation does not price every copy. |
| Address arithmetic: 15.1% | Indexed/shifted addressing, immediate field offsets, common token address. Recipe/peephole for a single expression; dataflow or program shape for reuse across four stores. | **1–3 h local + 1–4 h consumers/instance**, guessed; reuse SEARCH's **10–20 h** combined layer if its certificate already covers the needed facts. |
| Direct private traffic: 12.3% | Keep descriptor bases/lengths and inout pointers available; alias-safe state load reuse; avoid caller home round trips. Address-taken state may require a program-shape refinement rather than ordinary allocation. | SEARCH forwarding analogy **3–6+ h** for reusable state facts, plus instance work; complete shape scope **11–26 h**. Do not charge the already-promoted row another allocator speedup. |
| Compare/Boolean/branch: 9.3% net | Branch directly on flags; remove `cset`/invert/copy/test chains; simplify duplicated loop predicates. Local recipes first, then a local loop IR refinement or larger dataflow rule. | **1–3 h local recipe**, **2–5 h local root refinement**, both guesses; generic consumers can repeat the recipe plan's **4–8 h** integration. Root ablation saves 9% time while spanning several counted classes. |
| Constants/pool addresses: 3.9% | Immediate operands and hoisting immutable descriptors/table addresses. Atomic RHS emission helps within its expression boundary; hoisting requires a loop-valid fact. | Immediate row **0.75–1.5 h** in the sibling plan; broader caching overlaps SEARCH's **8–16 h** cache layer. No threshold-pool budget on this input. |
| Other memory: 3.9% | Paired stores, shared output address, cached local state; alias-aware forwarding or explicit IR snapshots. | Same address/state layers; no independent additive price. |
| Bit/width normalization: 2.4% | Use W destinations/normalized facts, omit redundant casts and shift-zero copies. Recipe change if canonical zero extension is preserved. | **0.5–2 h local**, guessed; consumer/instance cost shared. Zero-shift instructions also occur in the address budget, not a new additive saving. |
| Bounds/overflow proof guards: zero executable excess | Already erased. Only real conversion/Option predicates can be refined away. Clang still pays runtime checks. | SEARCH's conversion estimate **0.5–2 h** exists, but its `ranges` result justifies **zero standalone proof budget** now. |
| Call/return: −0.4%; other arithmetic: −4.4% | No positive gap to recover from these bins. Direct argument/state passing could reduce work already charged to copies/memory; inlining has already removed hot emit/ident/punct calls in all-postopt. | SEARCH allocates **zero** to call filtering/branch threading alone; a new convention or IR inlining refinement is a different, larger layer. |

[inferred] Prioritize the demonstrated result-routing and root-predicate
opportunities within the current recipe direction. Measure cached
descriptor/state and shared token-address forms next before buying a new
alias/dataflow relation. These measurements favor improving walker lowering
over classification, but **do not settle how to erase the remaining
1.6× after the best ablation**. The table-bearing all-postopt remains an
unaccepted measurement candidate; §11.8 decision 7 still requires a canonical
pool-compatible/table-free refinement. These prices must be rechecked on
that candidate before an acceptance proof starts.

## Optional clang controls

[observed] Same generated source and flags, changing only `-O3` to `-O1`,
or adding `-fno-inline` at O3. Both instrumented/uninstrumented pairs pass
all dev/goldens. They are included in both main timing/cycle sessions.

| Clang build | Core instructions | Time session 1 / 2 ms | Software IPC session 1 / 2 |
|---|---:|---:|---:|
| O3 | 64,016,356 | 2.932 / 2.947 | 5.042 / 5.114 |
| O1 | 82,110,753 | 4.006 / 3.993 | 4.824 / 4.790 |
| O3, no-inline | 156,767,666 | 8.987 / 9.104 | 4.198 / 4.020 |

[inferred] Clang's optimization is material on this fixed algorithm:
O1 costs 28.3% more instructions and about 36% more time; no-inline costs
145% more instructions and about 3.1× the time. `-fno-inline` also prevents
inlining checked arithmetic/index helpers and the simplifications that
inlining enables; it does not isolate BL/RET overhead or scanner inlining
alone. `gap-noinline-dynamic.json` exposes those helper charges individually.

## Reproduction, checkpoint, and verification

[observed] Commands run from the repository root. `E` below is
`showcase/lexer/arm-d/experiments`. Existing SHAPE/VECTOR raw inputs and
builds are reused; their reproduction instructions regenerate them on a
fresh worktree. All subprocesses are joined; no detached process is used.

```sh
E=showcase/lexer/arm-d/experiments
export PYTHONDONTWRITEBYTECODE=1
python3 $E/gap_count.py build arm-c walker baseline all-postopt O1 noinline
python3 $E/gap_measure.py verify
python3 $E/gap_measure.py counts
python3 $E/gap_measure.py bench --session 1
python3 $E/gap_measure.py bench --session 2
python3 $E/gap_measure.py cycles --session 1
python3 $E/gap_measure.py cycles --session 2
python3 $E/gap_recipes.py
python3 $E/gap_count.py build copies newline
python3 $E/gap_measure.py verify-ablations
python3 $E/gap_measure.py count-ablations
python3 $E/gap_measure.py ablations --session 1
python3 $E/gap_measure.py ablations --session 2
python3 $E/gap_analyze.py
```

[observed] Exact clang/assembler/rustc and driver commands are recorded in
`raw/gap-commands.txt`. Count invocations and their stderr bindings are in
`gap-*-counts.{txt,err}`. Final-source metadata extension reproduced all six
original counter assemblies byte-for-byte. Executable bindings, input hash,
all categories and timing/cycle summaries are in `raw/gap-results.json`;
the analyzer checks all equality and cycle-run digests against the retained
binaries. No timing row is accepted with a count/refusal failure.

[observed] Early checkpoint, before the requested one-hour mark:
**02:27:45 UTC**. Settled: both comparable totals and their exact S3 check;
the cycle/IPC direction; dominant instruction classes and both hot-loop
examples; two independently checked/timed recipe ablations; optional clang
controls; default S3 build/audit. Left at that checkpoint: finish this
document and source/gate checks. Still unmeasured: a per-PC causal cycle
allocation, combined ablation gain, cached-state/shared-address variants,
and the complete path to parity. No proof work was started. This assignment
finishes before **03:02:29 UTC**, so there is no unfinished one-hour session
to checkpoint then; the two-hour deadline is **04:02:29 UTC**.

[observed] Verification commands/results (full output in `raw/`):

| Command / command family | Result |
|---|---|
| `gap_count.py build arm-c walker baseline all-postopt O1 noinline` | Six ordinary/counter pairs build; clang, assembler and rustc pass; accounting shim passes `-Wall -Wextra -Werror` |
| `gap_measure.py verify`; `counts` | 310 dev + accepted cat + 32 golden spans equal across 17 arms; expected projections pass; six final counts; S3 and all-postopt reproduce SHAPE exactly |
| `gap_measure.py bench --session 1/2` | **180/180** successful common-harness timing rows, nine rotations each |
| `gap_measure.py cycles --session 1/2` | **108/108** successful process-accounting rows; no PMU setting change |
| `gap_recipes.py`; `gap_count.py build copies newline` | Two independent ablations and counters build; original root slice and scratch-liveness assertions pass |
| `gap_measure.py verify-ablations`; `count-ablations` | Each pair passes 310 dev, accepted cat, all 32 golden spans and expected projections; counts 123,960,687 / 121,351,071 |
| `gap_measure.py ablations --session 1/2` | **90/90** timing and **72/72** accounting rows pass |
| `gap_analyze.py` | All totals reconcile; signed classes sum to 81,919,010; all equality/accounting executable bindings pass |
| Independent Mach-O text-section comparison | Byte equality for ordinary arm (c) and walker, 14,536 / 11,288 bytes |
| `LEAN_NUM_THREADS=1 lake build` in `validator` | **Pass, 4,394 jobs**, exact zero-admission S3 audit, standard headline axioms only; sampled peak RSS **95,436,800 bytes**; no process reached 40 GB |
| `npm run check` | **Pass, 22/22** cap regressions; issues pass; **127 LLP docs / 2,630 refs / 4,814 tracked files**, zero errors, 5.11 s |
| `git diff --check`; protected-tree `git diff --exit-code`; separate new-file checks | Pass; no existing tracked file changed; seven new files pass Python syntax, line caps, trailing whitespace, final newline, document-link and reference checks |

[observed] New files are this document plus the six named sources above;
all remain untracked. No existing tracked file changed. `npm run check`
therefore cannot cover their tracked-file inclusion: the orchestrator must
rerun it after adding them. The separate checks cover all seven new files.
Source hashes and worktree HEAD are recorded in `raw/gap-source-checks.json`.

[inferred] Choices beyond the brief: direct assembly probes rather than
clang coverage; the red-zone/dispatch-preserving instrumentation scheme;
read-only process accounting after discovering it works; separate common
harness and accounting sessions; nine rotations/50 calls and reversed order;
keeping line-zero debug instructions unattributed; two extra recipe ablations,
with at most eight copy-routing/dead passes; and the explicitly guessed
local proof prices. No new proof budget or acceptance decision was made.

[observed] UTC milestones (`date -u` start/checkpoint/end; intermediate
stamps retained by the drivers in `raw/gap-milestones.txt`):

| Milestone | UTC, 2026-10-26 |
|---|---|
| Start | **02:02:29** |
| Final controls/counters span-equal and counted | 02:14:04 |
| Main timing session 1 | 02:14:49–02:15:27 |
| Main timing session 2 | 02:15:27–02:16:05 |
| Cycle session 1 | 02:16:05–02:16:33 |
| Cycle session 2 | 02:16:33–02:17:02 |
| Both ablations span-equal and counted | 02:22:11 |
| Ablation session 1 | 02:22:27–02:22:47 |
| Ablation session 2 | 02:22:47–02:23:08 |
| Early settled/open checkpoint, default S3 build complete | **02:27:45** |
| Final-source equality/count rerun complete | 02:36:31 |
| Gate and protected-tree checks complete | 02:37:29 |
| Final per-function/static/object reconciliation | 02:40:19 |
| End | **02:41:30** |

[observed] All requested measurements, attribution, prospective layer
mapping, and optional clang controls are complete. Still open are the
explicitly unmeasured cycle causes/combined variants and the route to full
parity; no proof, accepted artifact or official Studio A result is claimed.

[observed] Elapsed **39.02 minutes**; completed before the one-hour checkpoint and two-hour deadline.
