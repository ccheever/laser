# Plan analysis research

The page export uses exact-plan's PlanPage and bit normalization unchanged.
The caller lends the word and retains storage. The scalar projection has
no heap allocation on either side, one u32 input and one boolean output.
The K ABI also carries a status. In the first eleven alternating million-call
samples (oracle/bench-initial.csv), median Rust took 537456 ns and K 1599278 ns.
K includes an out-of-line ABI call where optimized Rust can inline. The
measurements are a baseline on a shared host, with no speed or replacement
claim. The paired checksums matched. After switching to the merged plan/page
implementation I repeated it (oracle/bench-previous.csv). Median
Rust took 1,342,544 ns, K took 3,345,559 ns, a 2.49 ratio. Each returned
500,000 true answers per million inputs. On the compiler recorded in evidence.json the eleven-pair
rerun (oracle/bench.csv) gave medians of 1,238,239 ns for Rust and
2,730,780 ns for K (2.21×) with the same checksums. The host was
running concurrent builds. There is substantial timing variance.
This is the scalar workload only.
Allocation accounting covers no dynamic storage, the four-byte word,
boolean and K status. It excludes RSS, call frames and compiler temporaries.
The vector harness lends 4,096 bytes of output and 16,384 bytes of work
for each call. The native adapter starts with 128 bytes and 128 u32s.
For an independent process measurement, I ran the same optimized
binary again in the benchmark output directory with
`LC_ALL=C /usr/bin/time -v ./bench`. The process peaked at 1,536 KiB
(oracle/bench-memory.txt and oracle/bench-memory.csv). That includes
both implementations, the loop, runtime and printing. It cannot
attribute resident pages to either implementation or predict application
peak memory.

The oracle includes the crate's inline page inputs plus seeded words and
invalid names. The retry convention discards all output beyond the returned
prefix. No user state survives between calls. The page comparison covered
6570 vectors in each build and Wasm, with five refused mutations.

The 58 non-base vendor files match the plan, num, js/value and data/seam
sources frozen at ff2f0569f by Git blob identity. Later upstream additions
are outside this snapshot. Six base files match snapshot 007 byte for byte.
The check now verifies the latest published snapshot on each invocation.
The frozen Plan types contain nested records and booleans. A scratch join
keeps one declaration and lets helpers accept records within a module.

Viewport uses base_display for Rust-style lengths, checks grid capacity
before publication and treats validation of a fold separately from a
viewport. The adapter selects checked or wrapping multiplication
from the overflow setting used to compile Rust. Crossed settings in
oracle/overflow.rs vary debug assertions independently. The 65,537 by
4,294,901,761 case wraps to one cell or panics before allocation.
The output and scratch loans now cap their last doubling at u32::MAX,
tested by arithmetic on lengths. The request representation still
requires the packed plan and input together to fit a portable slice.
The caller assembles pages with a u64 cell cursor. A short loan for
one page never publishes a partial grid. A late trap drops the Vec.
See AUDIT-RESPONSE.md for the tested sizes and NaN convention.

Device uses a static table of 35 rows with parallel indexes for policy,
needs, conflicts and narrowing. The byte-for-byte oracle checks every
platform column. Parsing stores at most three words per device, with
purpose spans into the input. All 885 cases matched. Lean needed a
separate line consumer. Invalid specifications discard the whole grant set.

Delivery has a separate development link for replay. The ordinary link
returns production authority for every tag. Base JSON validates complete
metadata. The permissive extractor scans immediate members even when later
data are truncated. A Wasm case starting with a quoted fragment exposed
an absent-member bug, fixed by checking the occurrence count before
unquoting. Boundary cases now include the first byte after the exact trust token,
an empty store, escaped f and malformed g hex digits, and three compact
size tests backed by real 1 MiB Rust inputs.

Plan scans use a read-only column projection. The local plan.lsrk supplies
string offsets, alias traversal and table indexing for this projection.
The first version had a local instruction width table. The merged Plan
decoder now supplies the step. code.lsrk bounds each reader to the body
and reads the first argument of the accepted instruction. layout.lsrk
commits the layout emitted by plan/code/generate.lsrk via the schema
projection of plan/tables/format.json at the pin. The K build has no
dependency on that JSON or the Rust tree. It assumes validated row links
and acyclic ancestry. The dependency union ascends once from each candidate to its owning arm. K appends five-byte dependency keys, heap-sorts the unsorted
prefix and removes adjacent duplicates in place. This costs O(n log n)
for n emitted keys, including duplicates. The temporary footprint can
exceed the final set size. No new bound is claimed on walking ancestors
or performing repeated string or derive scans. The local
value reader in lib.lsrk canonicalizes boolean bytes, validates UTF-8,
depth and counts and discards malformed placeholders. The seam's merged
request.lsrk now supplies the 16 MiB host work limit. pa_answer returns a discriminant for BadArguments or Unavailable
and the exact payload. This local boundary remains because the seam
does not publish the matching Rust DataError interface. The scan and value cases cover invalid code, alias and cycle boundaries,
declaration failures and nested Each depths on both sides of 64.

Tools receives already constructed Shape and serde_json::Value nodes as
typed bytes. The local adapter passes through field iteration order and
numeric kinds. K selects the first diagnostic and renders mismatched JSON,
using base quote and number routines. The existing js/value port supplies
no matching Shape and serde_json node interface. The six inline inputs and
15 additional cases passed, with five refused mutations.

Surface record decoding uses a local iterative JSON reader because this
API exposes byte offsets and custom errors for malformed strings, keys
and numbers. It uses exact-num's num_read_decimal and a temporary tape
of eleven u32 words per node, decoded text and 33 shape frames.
Two child links and a height per node let each object index its keys
in an AVL tree. The original sibling list still determines iteration
order. A fixed path of 48 links exceeds the possible AVL height in
a u32-indexed tape. Each key lookup or insertion takes O(log n) key
comparisons. The cost of comparing the bytes depends on common prefixes.
The cases include duplicate escaped keys, surrogate pairs, list maxima,
missing records and published host fields.
Native limits tests compare actual inputs one byte below the limit, at
it and one byte above it. Compact length vectors exercise the same size predicate inside K and Wasm.

Viewport reads use operand offsets into the immutable bytecode and a
two-ended stack for temporaries and locals. K counts equal Code pairs,
marks reachable derives and subtracts paired action and argument uses.
The adapter passes each_code as a complete field projection. The key
uses exact-num's ShortestDebug for whole sizes. The 46 scan and 569
projection cases passed, with 14 rejected mutations including a two-hop
derive. Comparison and media order are observable.

## Shared timer limit

The K module boundary exposes functions. A zero-argument u32 accessor
lets the difftest due loop import the fixed allowance without the plan
reader or any scratch loans. The caller tracks consumed fires or the
remaining allowance. The accessor must agree with PA_TIMER_FIRE_LIMIT
and the value that oracle/values.rs records from Rust. The import test
checks 4,095 and 4,096. A separate Wasm caller also checked zero, 4,097
and u32::MAX. No consumer source was edited.

The new module has its own [two sampled faults](shared/sweep.tsv).
On the round 3 compiler both literal changes failed the fast scalar
comparison. The timer check verifies the [digest](shared/sweep.sha256)
of the compiler pin, both K files, checker, production lib and Rust
vectors. Run the timer sweep only after its inputs change.

## Ownership and dependencies

The parser allocates nodes by advancing the work cursor and returns the
first failure. Values, grants, sorted inputs, operand records and media
answers live in the candidate loans for one synchronous operation. A
failed attempt gives the caller no result prefix. It can start again
with larger backing. K has no finalizers, callbacks or retained addresses.
Views into inputs stay with the owner. The adapter can recover an original
string by id, a borrowed purpose by span or an immutable device by ordinal.

The Plan reader replaced the local UTF-8 test and count policy. The
full Plan value store required Arena and failed to build for Wasm
on the original pin. The slice-only pa_value_bytes in lib.lsrk walks the wire directly,
using the shared reader and 66 pending-count slots. It validates a
placeholder before publication. The adapter materializes
already typed outputs using constructors so it can also carry unbounded
type defaults and explicit infinities. Field and type offsets, the
bounded derive alias walk and the local Shape carrier remain specific to
the loan interface. No analysis requires Rust serde parsing. space.lsrk
implements trim and token boundaries, strings.lsrk implements the two
escape policies and format.lsrk adapts decimal display to the byte writer.
The device table and compact rule indexes are committed K data.

The early compiler required a single module for Wasm. Update 3 supports
multi-file targets and record arguments. The join remains useful for
selecting the authority implementation, sharing unchanged vendor files
and testing individual groups. Shared analysis records live in types.lsrk.
See BLOCKERS.md for observations on the earlier compiler.

## Integration and misses

There are no dedicated test files. The Rust suite contains 28 inline
tests. The driver extracts those modules verbatim, records their digests
and requires the same test names as stock Cargo across analysis and the
nine tests in exact-plan-kernel-helpers. Many of the dependent tests touch
only vocabulary. oracle/wake.rs exercises its real activation path through
K, including a width comparison, query and match result. oracle/boundaries.rs
compares native results and all published ROM with stock Rust. They include actual
delivery and surface byte limits, empty reads, Rust trait presentation,
page projections, default fold, infinite and negative-zero fields and a nested 66-level default. The
adapter also regenerates ten answer files and six panic files for byte
comparison. The K-only tests cover scratch, short output, private state
and production authority. The production Wasm checks require denial of
development authority even when presented with valid metadata.

## Standalone audit

The Update 7 run takes the compiler pin from the environment, hashes
the executable and records the actual rustc version. See REPORT.md for
the archive and Lean counts. The production join and build also ran
in a separate directory containing only K files, vendor, order and
join.py with RUST_TREE unset. Neither the device table nor the plan
layout requires Rust to generate it. All tests ran on Linux x86-64.
The Python scripts use 3.9-compatible syntax. The independent round 3 review
reproduced the preceding Update 7 receipt on macOS arm64, including Wasm.
The additional probes and vectors here ran locally on Linux.

The Rust panic oracle runs in debug mode to allow unwinding. It checks
invalid public row indices, missing handlers and derives, bad code spans,
reads of known facts on the default carrier, and grid product overflow.
Fifty-one range and three checked overflows are separate from recoverable
output exhaustion. The adapter turns terminal refusals back into panics.
Short loans and checked wide products have private tests. Grid counts
and gap validity precede multiplication, while an invalid surface type
precedes malformed JSON. Table contents and relationships still need to
satisfy the internal input contract in README.md.

The unchanged baseline compared 10,572 vectors and a million generated
rounds on the new compiler using the original revision and its original
snapshot directory. The first run on the merged tree rejected the 006
marker. Snapshot 007 changes TOML only. All six local base copies were
byte-identical and the refreshed marker now agrees. Baseline Lean
approvals increased from 8,142 to 8,163 across twelve builds. No build
lost an approval.

The round 3 Pilot sample for reader.lsrk and row_deps.lsrk rejected
76 of 80 changes. The remaining four passed Wasm and have the same
equivalence reasons as before. The other 25 samples are historical.
The preceding run on authority.lsrk and linked.lsrk rejected all four changes. The combined
table covers 27 files, including layout.lsrk and types.lsrk with no
applicable seeds. It rejected 840 of 861 changes, with no timeouts.
oracle/kmutate-counts.tsv records the actual compiler pin per file.
mutation-survivors.tsv explains the 21 survivors and two further reviewer
cases. The new entry probes reached all 146 local K functions. Entry
alone cannot show branch coverage. Each of the 93 permanent faults in
the full check must fail its own test.

In an exploratory incremental run the Python driver was loaded before
the overflow flag change and compiled the later adapter without its
checked flag. The panic replay failed at adapted_panics. Reloading the
driver paired the rustc and K settings and restored the expected panics.
The clean check uses one archived version of all sources.

## Const evaluation through Wasm

The missing capability was a way for stable Rust to evaluate the compiled
K code in a const expression. Native calls are forbidden there. K exports
two tiny scalar functions for this boundary. Their Laser Wasm instructions
run unchanged at compile time and at runtime. The Rust execution support
is 55 lines and knows only the Wasm instruction subset and the one-word
result ABI. It has no application vocabulary. The normal runtime path
takes the bytecode through black_box, and the trap probes check that it
really executes. The Rust authority type now carries the same private
enum representation as stock and derives Debug without a handwritten
formatter. The previous Rust-only const configuration is gone.

The approach depends on the emitted instructions. A different compiler
may introduce an instruction this interpreter rejects. The check compares
the two original modules with Node and stores the exact bytecode in the
receipt. Wider programs or arbitrary Wasm inputs are outside this runner's
scope. No VM is required for a native K client.

## Failures and corrections

| Observed output | Correction |
|---|---|
| `error[E0425]: cannot find function view in this scope` | Qualify the fact codec in the default reads generator |
| `K line 5552: index a named slice` and `kmutate: the command does not pass on the unchanged copy (exit 101 after 0 s)` | Name the jump table before indexing and rerun the skipped format sample |
| `3-arm parity test fault_scans.lsrk: 1/9 passed` | Adding a When fixture overwrote the nested Match fixture. Keep both, then verify the same nine faults again. The overlapping run on the old corpus was stopped. |
| Rust E0514 when building the oracle | Select the pinned toolchain for the oracle in scratch |
| `device.function 30 failed Lean cutpoint check` | Extract the line step and group the four cursors in PaGrants |
| `integer literal 18446744073709551615 does not fit u32` | Use a typed u64 constant and a separate shift count |
| `--target requires a standalone K or Beam source file` | Join the imported base sources in scratch |
| `error: use of undeclared identifier 'LaserArena'` | Use the portable Plan reader and the local wire walk |
| `AssertionError [ERR_ASSERTION]: length 197`, `78 !== 69` | Check member presence before interpreting a quoted fragment in delivery |
| `AssertionError: if op==0:` | Make the mutation target unambiguous |
| `error[E0592]: duplicate definitions with name keyword` | Restrict declaration extraction and reject implementations and functions |
| `error[E0463]: can't find crate for exact_plan_kernel_helpers` | Use canonical rlib names for both explicit replacement crates |

The evidence covers the pinned schema, valid plan relationships and the
recorded malformed cases. It does not establish equivalence for all input
sizes, every diagnostic or every possible mutation. The plan projection
copies complete columns and some lookups still scan strings or rows.
Large plans, highly nested JSON, arbitrary floating-point round trips and
peak memory under sustained load need more measurement. Lean's residual
sites retain their runtime checks. Independent rung 4 review belongs to
the coordinator. Shipping Rust remains unchanged.

## Audit run corrections

| Observation | Correction |
|---|---|
| Before the grid fix Pilot reported `viewport #1436` with `Return(Int(4294967293))` against `Return(Int(76))`. The wrapping single-cell case also returned PA_LIMIT instead of a one-byte result. | Preserve release multiplication behavior and use a separate checked operation for the debug panic oracle. |
| Infinite width produced NaNs whose sign bits differed across builds. | Compare NaNs by class on grid output and retain every other bit. |
| `error: failed to get bitcode from object file for LTO (Can't find section .llvmbc)` | Disable release Cargo LTO and remove the standalone fat-LTO link. |
| E0277 on copying a Device and E0308 on Value::str in the new generator | Sample the device by index and pass a borrowed string. |
| The first bytecode generator emitted a u32 operand for a narrower opcode and stock Reads panicked at viewport_reads.rs:152 on a nonexistent derive. | Generate the random u32 payload only for four-byte operands. Keep the deliberate missing-derive and truncated-body panic cases in panics.rs. |
| E0015 and E0658 on stable Rust const evaluation | Execute the same K Wasm bytecode in both contexts. The stable native FFI restriction remains. |
| `AssertionError` on the merged base snapshot marker | Confirmed six byte-identical copies, adopted 007 and reran the original and updated checks. |
| LLVM 18 llvm-objdump failed while inspecting the small Wasm experiment | Read the Wasm export and code sections directly. Node independently executes the same modules. |
