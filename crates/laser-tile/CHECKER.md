# TC3 frozen structured pattern, version 1

[observed] Implemented by [`src/check.rs`](src/check.rs),
[`src/check_pattern.rs`](src/check_pattern.rs), and
[`src/check_affine.rs`](src/check_affine.rs), under
[LLP 0010 §5.7.3–§5.7.4](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#573-the-path).
This checks one concrete `ThreadgroupProgram`, after schedule selection.
It is a runtime checker on compiler data, not a Lean proof of the checker.

## Boundary

[observed] `lower(instance, options)` produces inspectable, mutable data.
`check(&program)` returns `CheckReport` or a precise `Diagnostic`.
`emit(&program)` and `print_msl(&program)` return `Result<String>`: they check
the final immutable borrow and directly print that same borrow. No scheduling,
rewriting, or tile-IR traversal happens after the check. There is no reusable
"checked" flag that can become stale after mutation. `run_device` obtains its
source through `emit` before binding validation, compiler execution, temporary
files, or GPU access. Every call rechecks the final program.

[observed] `laser tile emit` checks before printing. `laser tile run`, including
reference-only runs, lowers and checks before executing; `run --device` also
uses the checked driver API. `tile check` remains TC1 instance validation.
The explicit debug escape is `--debug-skip-checks` on `emit|run`, or the APIs
`print_msl_debug_unchecked` and `run_device_debug_unchecked`. Debug source and
CLI run results say **DEBUG ONLY: UNCHECKED**. They provide no TC3 guarantee
and are not a shipping path. The escape does not bypass TC1 validation.

## Accepted structure

[observed] The pattern has synchronous, explicitly staged memory operations;
no asynchronous copy, hidden pipeline stage, pointer arithmetic outside indexed
buffer access, atomics, inter-program communication, or arbitrary source text.

* One two-dimensional positive u32 grid, 1–1024 threads per threadgroup, and
  a 32-lane SIMD execution width. The host enforces that width. External users
  of printed MSL must dispatch exactly the recorded grid and thread count,
  bind the declared allocations, and preserve distinct buffer bindings.
* Named, distinct device buffers, each exclusively read or write, and named
  threadgroup arrays with a positive length and at most 32 KiB total storage.
  Duplicate host bindings are rejected. Device outputs cannot be read.
* Lexical blocks, `If`, and ascending bounded `For` loops with positive steps.
  Bounds are immutable index expressions and threadgroup-uniform. Thus every
  lane that enters a loop has the same trip count; a surrounding mask may
  select lanes, but its body cannot contain a threadgroup barrier. The emitter's
  distributed scalar and matrix work uses uniform round loops and guarded work.
* Index locals are immutable; only numeric data locals may be assigned.
  Memory data and numeric casts cannot become indices, conditions, or bounds.
  Loop counters and parameters resolved to integer literals are uniform.
* Index expressions use signed i64 constants, thread/threadgroup/SIMD ids,
  loop counters, addition, subtraction, and multiplication by an integer
  constant expression. Products of two varying expressions are rejected,
  even if a small dispatch could enumerate them. Index casts are identity
  casts to `Index`; bit operations remain numeric data operations.
* Constant positive quotient and remainder, comparisons, conjunction, and
  selected index expressions express row-major coordinates and edge masks.
  These are finite affine pieces, not opaque nonlinear accesses: after exact
  specialization of thread ids and loop iterations, each residual index must
  be `c + a0*gid0 + a1*gid1` on its checked region. Quotient/remainder pieces
  that cannot be resolved symbolically force region splitting or concrete
  enumeration. No approximate index is ever accepted.
* Conditions have dependency scopes: threadgroup, SIMD group, or lane.
  Threadgroup ids, constants, and uniform loop counters are threadgroup scope;
  SIMD-group id is SIMD-group scope; thread and SIMD-lane ids are lane scope.
  Operations join their operands' dependencies. `If` joins the enclosing
  control dependency. A threadgroup barrier requires threadgroup scope;
  a SIMD collective permits SIMD-group scope. These structural checks include
  unreachable branches and empty loop bodies, so a lane-dependent condition
  does not become an acceptable barrier guard merely because it happens to
  be true or false on one instance.

## Collective contract and footprints

[observed] [`src/collective.rs`](src/collective.rs) defines
`CollectiveOperation { participants, footprints }`. Participants are either
each complete active SIMD group, or one declared contiguous SIMD-group set
`{ first, count }`. At execution checking, every one of the declared lanes
must be present at the same instruction and iteration. A partial hardware
group is rejected. A declared set must match the active lanes exactly.
Footprint offsets must agree across all participants; a group-set offset
must have threadgroup-uniform dependencies. SIMD-uniform guards may select
a declared set, but lane-dependent guards cannot contain collectives.

[observed] A footprint declares the buffer, read/write mode, element type,
offset, rows, columns, and row stride, in that buffer's storage-element units:
`offset + row*stride + column`. Zero extents, overlapping rows, and storage
type mismatches are rejected. Every cell is checked. The current adapter is:

| Instruction | Participants | Memory footprint |
|---|---|---|
| `MatrixLoad` | One full SIMD group | Read 8×8 at declared offset/stride; U16 for half, F32 for float |
| `MatrixStore` | One full SIMD group | Write 8×8 F32 at declared offset/stride |
| `MatrixMultiplyAccumulate` | One full SIMD group | None; matrix registers only |
| `SimdSum` | Each declared full SIMD group | None; fp32 registers only |
| `CooperativeMatmul` | One set `{ first: 0, count: 4 }` | Read lhs[M,K], rhs[K,N], optional fp32 initial[M,N]; write fp32 result[M,N], with each tensor clipped in two dimensions |

[observed] The current `MatrixLoad` printer explicitly casts a threadgroup
pointer, so that variant requires threadgroup storage. Matrix stores may
target either address space. The general footprint representation supports
both. MPP's synchronous `matmul2d` adapter is in
[`src/collective_mpp.rs`](src/collective_mpp.rs). It validates each tensor's
declared space, element type and bounds against its actual allocation,
matching M/N/K, full K with literal zero K origins, supported M/N extents,
and fp16/bf16 operands with fp32 accumulation. Dimensions and coordinates
must fit signed i32. The optional accumulator is an ordinary collective read.
There is one collective writer, with no implicit surrounding memory fence.

[observed] A footprint's optional `clipping` tensor supplies separate row and
column origins; its flat `offset` is zero. Origins must be inside the backing
allocation. Far edges clip independently on both axes before flattening, so
masked columns cannot wrap into the next row. The implementation in
[`src/check_clipped.rs`](src/check_clipped.rs) splits symbolic grid regions
when their clipped extents differ, then checks every retained cell through
the existing bounds, race and output-ownership rules. It never skips a
ragged collective or expands the allocation to its padded tile shape.

## GEMV register operations

[observed] `SimdSum` declares `Participants::SimdGroup`; a cross-group set is
rejected because MSL `simd_sum` reduces each group independently. Its operand
must be an existing numeric local and its result becomes a numeric local in
all participants. The common collective checks reject lane-dependent control,
including unreachable guards, and partial hardware groups. Lane-zero stores
are ordinary stores: bounds, ownership, and unique writers are checked by
the existing exact access log. Removing that guard is a negative test.

[observed] `Expression::Numeric` contains fixed vector loads, exact nibble
unpacking, component selection, horizontal addition, and explicit FMA.
`gemv_ir::Numeric::operands` exposes every memory operand: four storage cells
for a vector load and two bytes for a half load. These are per-lane reads,
not collective footprints. Numeric data cannot become an index or control.
TC3 checks the storage type and device-read address space before the pointer
cast is printed. `gemv_check` verifies every aligned half offset is even and
every fp32 vector offset is divisible by four; packed byte vectors need no
extra alignment. Device buffer bases must be 16-byte aligned, as guaranteed
by the supplied Metal host driver. External bindings must preserve this.

[observed] `Expression::Index32` is a range-checked index narrowing, followed
by widening back to the ordinary signed 64-bit index type. It preserves the
operand's dependency scope. Exact execution rejects any value outside
`0..=u32::MAX`, so it cannot silently wrap. This also applies to casts nested
inside vector-load addresses. No checker work limit or uniformity rule is
relaxed for GEMV. The existing scalar/matrix pattern is unchanged.

## Exact checking

[observed] Threads and loop iterations are enumerated. Threadgroup ids stay
symbolic over a rectangular region. Affine extrema over that rectangle are
exact. Signed i64 arithmetic is checked at each evaluated intermediate, using
checked i128 arithmetic internally; overflow rejects the kernel. When a mask,
quotient, or uniform loop bound cannot be resolved on the whole region, the
checker bisects a dependent grid axis and reruns the complete final program
on both disjoint subregions. Singletons are exact enumeration, not sampling.

[observed] Each barrier interval has a threadgroup access log. Reads and writes
include loads nested in numeric expressions and selected branches. Equal
affine coefficients use exact offset lookup; differing coefficients solve
address equality over the region, enumerating the shorter grid axis and
solving the other by divisibility. Any possible alias with a writer and
distinct threads rejects. Read/read and same scalar thread accesses are safe.
No program-order relation between different threads is assumed. A collective
footprint is one participant-owned event, avoiding fictitious internal
32-fold writes; conflicting accesses involving another collective event or
any scalar lane reject, including within the same SIMD group. Only a full
threadgroup barrier clears the threadgroup log. This is conservative about
vendor-intrinsic synchronization and may reject otherwise safe sequences.

[observed] Threadgroup bounds are checked for every scalar/collective footprint
cell. Device bounds are checked too. Q4 device addresses count bytes; other
device addresses count storage elements. Masked-out accesses do not occur.
For data short-circuit binary expressions the memory walk may inspect both
operands, a safe overapproximation that can only introduce rejection.

[observed] Device writes retain a separate log across **all** barrier intervals.
Within a threadgroup, their disjointness uses the same exact equality test.
Across threadgroups, outputs with `DeviceBuffer.output_tile` use this checked
ownership condition for each actual final address:

```text
logical_cell = address / (18 for q4b32, otherwise 1)
row = logical_cell / buffer_columns
col = logical_cell % buffer_columns
0 <= row - gid0*tile_rows < tile_rows
0 <= col - gid1*tile_columns < tile_columns
grid == ceil(buffer_shape / output_tile)
```

[observed] Distinct programs' rectangles are disjoint, so this condition and
within-group checking establish global write disjointness. Metadata is not
trusted as proof: mutated final addresses and incompatible grids are rejected.
These are the same ownership rectangles as TC1 and
[`Tile.IR.whole_kernel_exactly_once`](../../validator-tile/Tile/WholeKernel.lean).
That theorem establishes unique, evaluated IR output cells under its
`Successful` premise. TC3 independently checks final writes remain in those
rectangles; it does **not** prove coverage, values, or lowering refinement.
Missing ownership metadata instead triggers full grid enumeration and a
global address/writer log, including different program ids with the same tid.

[observed] Default caps are **20,000,000 work units**, **4,096 final regions**
(or enumerated threadgroups), and **64 levels** of expression/statement nesting.
Work includes expressions, lane/loop iterations, footprint cells, alias
comparisons, and abandoned symbolic attempts. `check_with_limits` exposes
work/region limits for callers; default emission uses the defaults. Reaching
any cap rejects with `E_CHECK_LIMIT`; no successful partial result is returned.

## Diagnostics and trust

| Code | Rejection |
|---|---|
| `E_CHECK_PATTERN` | Unsupported syntax, data-dependent indexing/control, mutable indices, invalid names/bindings/loop steps |
| `E_CHECK_UNIFORMITY` | Nonuniform loop bound or barrier control |
| `E_CHECK_COLLECTIVE` | Partial/disagreeing participants or malformed/mistyped footprint |
| `E_CHECK_RACE` | Threadgroup read/write or write/write conflict in a barrier interval |
| `E_CHECK_DEVICE_RACE` | Device writes by distinct scalar threads or collective events |
| `E_CHECK_OWNERSHIP` | Final write or grid escapes the output ownership contract |
| `E_CHECK_BOUNDS` | Invalid allocation or actual access outside its buffer |
| `E_CHECK_ALIGNMENT` | Half/vector read offset violates its declared alignment |
| `E_CHECK_OVERFLOW` | Index, loop increment, footprint, or checker arithmetic overflow |
| `E_CHECK_LIMIT` | Exact reasoning exceeds an explicit cost/depth cap |

[observed] Diagnostics identify instruction paths, buffers, offending ranges
or participants, and conflicting access sites/owners and barrier intervals.
The fixed numeric helper library has no memory effects. Numerical results,
functional preservation of lowering, completeness/correctness of declared
vendor footprints, the MSL printer, compiler, driver, and hardware remain
trusted. TC3 checks neither matrix-register initialization nor numerical
accuracy. It introduces no GPU workload, optimizer, general SMT solver, or
new blocking gate.

## TC4 attention extension

[observed] The frozen attention instructions are declared in
[`attention_lower.rs`](src/attention_lower.rs), printed directly by
[`attention_msl.rs`](src/attention_msl.rs), and adapted through
[`attention_check.rs`](src/attention_check.rs) into the **same** collective
checker. They have no arbitrary code text or implicit memory effects.

| Instruction | Participants | Full footprint |
|---|---|---|
| `Attention::Init` | One complete SIMD group | Read 64 F32 query coordinates; declare a register carry |
| `Attention::Step` | One complete SIMD group | Read `steps` rows of 64 U16 K and V elements, at the declared offset and element stride; update that carry in ascending-step order |
| `Attention::Publish` | One complete SIMD group | Write exactly one 66-F32 record; lane l owns coordinates l/l+32, lane zero owns max and denominator |
| `Attention::Merge` | Exactly the declared complete SIMD-group set, starting at zero | Read `count` consecutive 66-F32 records; write one 66-F32 partial or 64-F32 normalized output |

[observed] Step is bounded to 1..=4096 tokens, with stride a multiple of 64 in
64..=512. Merge accepts 1..=64 records and 1..=8 SIMD groups. The checker walks
every cell of these footprints and verifies participant-uniform offsets,
allocation bounds, storage types, writer ownership, and conflicts with other
access events. Init creates a separately typed register carry; Step and Publish
must refer to a declared carry. Numeric carries never become control or indices.
The fixed Step loop has the same trip count for all participants. Data-dependent
empty-record rescaling in Merge changes only numeric work, never accesses or
participation. These instruction contracts remain part of the trusted printer
and primitive semantics, just as vendor matrix footprints do.

[observed] The split's output has shape `[32,SPLITS*66]`, tile `[1,66]`, and
grid `[32,SPLITS]`. TC3 verifies the actual record address lies in its own
head/split rectangle. A full threadgroup barrier separates local Publish
writes from Merge reads. The combine has shape `[32,64]`, tile `[1,64]`, and
grid `[32,1]`. No checker limit is raised, no successful check is cached, and
the attention API and CLI always check both stages. The existing generic
TC2 debug escape remains explicitly outside these guarantees.

[observed] `attention::check_plan` additionally checks the cross-dispatch
materialization: the complete unconditional producer writes record
`(head*SPLITS+split)*66`, both stages bind the same exact allocation, and the
combine reads precisely SPLITS records starting at `head*SPLITS*66`. A
standalone stage check proves bounds/race properties; this plan check also
rejects omitted producers, mismatched allocations/bindings, and incomplete
combine record ranges. Dispatch order and the Metal buffer dependency barrier
are implemented by `host.rs`/`driver.m` through the attention driver extension.
The host and Metal's command-buffer dependency semantics remain trusted.

[observed] Negative tests mutate the shipped final IR: two splits map to one
record (`E_CHECK_OWNERSHIP`, or `E_CHECK_DEVICE_RACE` with metadata removed),
remove the local barrier (`E_CHECK_RACE`), declare incomplete participants
(`E_CHECK_COLLECTIVE`), read an extra record (`E_CHECK_BOUNDS`), and change the
record binding/count/producer (`E_ATTENTION_PLAN`). Numerical corruption is
checked independently under the envelope in [SEMANTICS.md](SEMANTICS.md).

## TC6 decode collectives, epilogues, and graph plan

[observed] [`layer_ir.rs`](src/layer_ir.rs),
[`layer_check.rs`](src/layer_check.rs), and
[`layer_msl.rs`](src/layer_msl.rs) extend the same final-IR collective adapter.
They add no unchecked source-text instruction or alternate success path.
The normal 20-million-work cap remains in force.

| Instruction | Participants | Complete footprint |
|---|---|---|
| `Layer::NormSquares` | The entire declared threadgroup, 1/2/4/8/16/32 SIMD groups | Read 2048 device F32; write one threadgroup F32 partial per group |
| `Layer::NormScale` | The entire declared threadgroup | Read 2048 device F32 input and gains, all threadgroup partials; write 2048 threadgroup F32 normalized values |
| `Layer::Dot` | One complete SIMD group | Read K/32*18 q4 bytes and K F32 input values at participant-uniform offsets; return one numeric register |

[observed] Norm width is fixed at 2048, participant count must equal dispatch
threads/32, and norm footprint origins must be zero. Input/gain are device read
buffers; partials and normalized values must be distinct F32 threadgroup arrays.
`NormSquares` owns disjoint lane-zero partial stores. `NormScale` owns disjoint
`tid + round*threads` output stores. There are **explicit IR barriers** between
square publication and scaling, and between scaling and dot consumers. Removing
either is rejected by the ordinary access log (`E_CHECK_RACE`). These fixed
instruction implementations contain no hidden inter-group synchronization.
Their internal arithmetic/ownership maps are trusted primitive contracts, as
with the existing attention collective and vendor matrix instructions.

[observed] Dot accepts K=2048/8192, q4 device weights, and an explicitly selected
device or staged F32 input. The checker rejects the wrong address space, type,
partial participant set, or out-of-bounds full footprint. Bytewise scale loads
and packed-byte vector loads impose no hidden half-pointer alignment. Its four
scalar input loads impose no hidden vector alignment. Printer temporaries use
the `tile_` namespace reserved by TC3, avoiding collisions with user registers.

[observed] RoPE, fp16 append, and residual epilogues are ordinary numeric
expressions and scalar stores. SiLU is a pure, fixed numeric expression whose
complete operands are exposed to TC3. All stores retain bounds and unique-writer
checks. QKV's three output regions use exact threadgroup enumeration (96 groups,
12,353,640 work units at the default schedule); no ownership metadata is invented
for its three differently shaped outputs. Other stages use existing checked
output rectangles. Removing the lane-zero store guard is rejected.

[observed] [`layer_plan.rs`](src/layer_plan.rs) separately checks the final host
plan before export. It pins each stage's full instruction sequence and binding
footprints to the selected explicit schedule, preventing missing producer stores
or changed epilogues from claiming valid coverage. It then checks exact resident
lengths, row strides, physical identity/offset, input regions, and the dependency
DAG. Every read range must be covered by an input or an ancestor's writes; every
conflicting read/write or write/write requires an ordering path. Distinct logical
resident bindings must not alias. KV writes are exactly eight 128-byte spans,
one at `(head*1024+len)*64*2` per cache, with `len=1023`. The prefix is input; the
append bytes are not, so attention scheduled before append cannot pass by treating
the uninitialized suffix as an input.

[observed] The emitted manifest describes one command buffer and six resident
stages, with explicit `after` edges and per-binding byte/stride/access spans.
The Metal host binds those allocations and uses a buffer dependency barrier
between stages in one compute encoder. Its driver/compiler/Metal dependency
semantics remain trusted. The manifest is a compiler artifact, not a safe parser
for arbitrary externally modified plans. Reordered, aliasing, missing-edge,
wrong-stride, wrong-position, and omitted-producer plans have negative tests.

## Prefill collectives and the shared host plan

[observed] `prefill_ir.rs`, `prefill_check.rs`, `prefill_msl.rs`, and
`prefill_attention.rs` add bounded collectives through one dispatch hook in
each shared checker/emitter adapter. They do not change TC3's work limits or
provide an unchecked emission path. Each final `emit` still checks its borrow.

| Collective | Participants | Complete footprint |
|---|---|---|
| `Norm` | One SIMD group | Read one fp32 2048-wide row and gain; write fp32 and fp16 rows |
| `RopeCache` | Four SIMD groups | Read one 3072-wide QKV row and 64 trig values; write one Q row and all eight 64-wide K/V head slices at this token |
| `Dequant` | Four SIMD groups | Read the declared q4 block bytes; write the transposed fp16 operand rectangle |
| `Q4Matmul` | Four SIMD groups | Read the full-K activation rectangle and q4 row bytes; write the fp32 output rectangle and clobber two exact fp16 scratch tiles |
| `Attend` | One SIMD group | Read one query, the selected full KV head, and write 64 fp32 coordinates |
| `Flash` | One SIMD group | Read eight query rows and the selected full KV head; write eight 64-wide rows and clobber all six exact scratch allocations |

[observed] Fused MPP and flash attention have fixed internal staging phases.
Their scratch is initialized internally before reading it; no old scratch
value is an operand. The checker models these allocations as exclusive
clobbers for the lifetime of the collective. Subsequent external scratch reads
still require a barrier. The fixed printers use unconditional threadgroup
barriers after staging and before reuse. The pattern adapter rejects both
instructions under anything other than threadgroup-uniform control, including
unreachable divergent branches. Their participant sets must equal every
thread in the declared 128-thread or 32-thread group respectively. Scratch
names must be distinct, with exact types and lengths. These fixed internal
algorithms, like vendor matrix collectives, remain trusted for functional
preservation and their stated internal synchronization; this is not a general
opaque-kernel escape.

[observed] Prefill tensor rectangles require monotone threadgroup-affine
origins and must fit wholly in their actual allocations. The prefill printer
therefore needs no implicit edge clipping. q4 reads retain byte units; fp16
storage retains U16 units. The existing checker checks every declared cell,
output ownership and writer uniqueness. RoPE/cache uses exact enumeration of
512 threadgroups because its head-major cache stores do not have ordinary
row-major output ownership. This costs 4,162,576 checked work units, below the
unchanged 20-million cap. Both attention schedules and all selected projection
schedules also pass normally. Rejected experimental schedules were replaced
with bounded collective representations; the checker was not bypassed.

[observed] `layer::HostPlan` gains an optional prefill schedule and a prefill
stage variant. Its existing allocation, alias, coverage and dependency checks
remain shared. The prefill canonical plan requires an empty cache, and its
single cache writer covers all bytes of K/V[8,512,64], exactly positions 0..512.
Changed positions/spans, missing producer edges, aliases, malformed schedules,
collective participation errors, footprint escapes and scratch type/length
errors have negative tests. Numeric equivalence is supplied by the separate
local checks in [SEMANTICS.md](SEMANTICS.md#tc6-prefill-reference-and-local-envelopes).
