# LLP 0046 — Direct control of data and instructions in K

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Language, Verification, Ibex3, Exact3
**Author:** Codex
**Date:** 2026-12-16
**Related:** LLP 0044, LLP 0045, LLP 0034.012, LLP 0000.000

## Goal

[confirmed] Charlie Cheever, 2026-12-16, put the ability of an agent to
write the lowest level of a performance critical routine first. Preserve
the readable language, explicit ownership, verification and portable
execution. Keep pursuing control where an experiment falls short.

[inferred] The test is whether an expert can express a routine as
efficiently as handwritten assembly entirely in Laser K. They should
be able to specify every byte of live data and every executed instruction
in the chosen routine, with progressively stronger evidence of correctness.
A stable interface should let the rest of an application stay ordinary K.
The compiler can still optimize other functions. A programmer who chooses
an instruction needs a way to detect its removal or replacement.

[confirmed] On 2026-12-16 Charlie Cheever asked to carry this goal
through the language design, including physical registers, with
verification, correctness, compilation speed and disk use preserved.

### Three consecutive independent demonstrations

[confirmed] On 2026-12-17 Charlie Cheever set the A+ standard at
three consecutive independent experiments on unfamiliar algorithms.
Each author must implement the entire subsystem in K with the
compiler frozen, control storage, registers and instructions, reuse
verification and ownership guarantees, and match or beat expert
assembly on representative workloads. Inspect the final linked
machine code independently.

[inferred] Freeze the same tools and reusable libraries for the
series. Set the task, workload sizes and comparison rules before
revealing timings. Use a fresh author for each problem. Choose
different dependency structures and storage needs. Keep validation,
construction and consumption inside the timed boundary. Show that
the actual selected path carries the guarantees and the final
instructions. A fast private row, a replay of a familiar task or
a repair by the compiler author cannot advance the count. A failed
attempt or a required tool change restarts the count. Record the
missing capability, fix it generally and change the problem. Retain
the independent Rust comparisons and the production adoption bar.

[observed] The [frozen pyramid](0049.015-frozen-pyramid.research.md#decision)
fell short. Its [extent follow-up](0049.015.001-reusing-extents.rfc.md#revision)
is a toolchain change after the experiment. The count starts at zero.
The [audio history](0049.016-frozen-audio.research.md#decision-after-review)
then exposed separate representation, initialization and exact
selection costs. The second author supplied a different schedule for
comparison. Only the original counts. The streak remains zero.

### What to let an author decide

[inferred] A function can keep its K interface as its implementation
changes. Start with the portable body. Let the author choose any of
the following independently where the target permits it.

- Place the data. Choose caller storage, scratch lifetime, alignment,
  capacity, layout and whether growth can relocate live elements.
- Choose the operation. Use a portable vector or an intrinsic when
  the result matters more than the instruction sequence.
- Fix a region. Specify the registers, flags, instructions and, where
  necessary, exact encodings. Name the boundary so compiler-generated
  work on either side is visible.
- Check the result. Keep the portable reference executable. Verify
  access rights, failure behavior and arithmetic separately. Bind
  evidence about machine code to the actual linked target.

[inferred] A required choice must survive lowering or produce a
diagnostic. If the target lacks a requested instruction, an author
can explicitly choose a portable build. Silent substitution in an
exact build would break the contract. For operations unique to a
device, specify the allowed effects and ordering directly. See
[the systems strategy](0034-k-systems-architecture.research.md#where-to-spend-performance-work)
and [the evidence questions](0044-performance-control.research.md#evidence-for-a-chosen-implementation).
This is a development direction. The current implementation covers
only the cases measured below.

## What the existing work teaches

[observed] [The performance objectives](0000.000-fire-goals.principles.md)
and [hand-tuned alternatives](0001.001-hand-tuned-variants.rfc.md) supply
the motivation. [LLP 0044](0044-performance-control.research.md) records
a narrower reality. The current `query layout` and `query effects`
describe compiler facts. A native object listing precedes the link.
`compact/assembly.rs` allocates symbolic operands, limits a template to
twelve instructions and admits no memory. `laser-emit-c/src/assembly.rs`
requires a restricted portable body, checks results in one mode and
declines to transfer certification. Those separations are valuable.

[observed] [The release queue](0035-exact3-release-port.research.md)
reports retained storage after draining of 524,288 versus 2,096 bytes,
a ring ahead of shipping Rust by 23% on one workload and behind by
18.8% on a burst, where the paged version was 26.4% behind. The checks
and call boundaries varied. [The Ibex decoder](0045-ibex3-port.research.md)
pays for a 40-byte row even when a consumer needs only instruction
boundaries. Its reusable output path took about 1.44 and 1.47 times
matched Rust on the two recorded workloads. Neither result identifies
an instruction as the cause. Reusing a buffer, shrinking the row,
avoiding its construction and fusing a consumer test distinct hypotheses.

[observed] [The linked experiment](0034.012.001-instruction-checks.rfc.md)
explored ten modeled Arm64 instructions. A match of bytes does not
establish what they compute. Two K execution modes can also share a
mistake upstream. Use a separate oracle, including original Rust where
available. State exactly which bytes, inputs and call boundary each
check covers.

## Design choices

[inferred] Start with fixed data. A source offset provides a useful
maintenance check even before the author can force unusual alignment.
Ordinary records can express field order and named padding. Stride,
packed subfields, endian conversion, tags and relative references need
separate value semantics. Never create an aligned reference into packed
bytes. Prefer a byte codec when a wire representation differs from the
native one. For storage, express location, access, capacity, initialization
and permission to relocate separately. A heap-free call may still exhaust
stack or scratch. A growing buffer can invalidate outstanding views.

[inferred] Give a single function paired implementations. Keep its portable
body executable and make the exceptional part visible at the definition.
Start with a straight-line leaf so every register use, memory access and
exit can be enumerated. Feed typed instructions back to Clang. Arbitrary
text, hidden calls and an open-ended backend would lose those checks.
Build up to labels and bounded loops using control-flow joins, stores
using exclusive ranges and isolated validation buffers, then calls using
a declared ABI, frame, unwind and clobber model. A less restricted routine
may need an explicit trust boundary. No implicit proof inheritance.

[inferred] Distinguish the author selecting an operation, a register,
a sequence and finally its encoding. Each extra constraint can increase
spills or prevent inlining. Count bridges, copies, guards and feature
selection in application timings. Use a tiny model for the operations
we actually need before choosing a general intermediate language.
A separate backend needs new workload evidence and a scope decision.

## Implementation order

[inferred] P0 measures progress from source through a linked executable.
P1 supplies the machine types and ownership rules P0 needs, then widens
them. Pull one P2 check forward to make exactness falsifiable.

- P0 [Require a physical record layout](0046.000-record-layout.rfc.md)
- P0 [Control placement and capacity](0046.001-scratch.rfc.md)
- P0 [Author an entire machine leaf](0046.002-machine-body.rfc.md)
- P0 [Inspect the implementation an agent chose](0046.003-inspect.rfc.md)
- P0 [Compare implementations before timing them](0046.004-compare.rfc.md)
- P1 [Give vector operations explicit shapes](0046.005-lanes.rfc.md)
- P1 [Check a machine read against the loan](0046.006-footprint.rfc.md)
- P1 [Assign physical registers and define the call boundary](0046.007-registers.rfc.md)
- P0 [Choose a representation per consumer](0046.008-storage.rfc.md)
- P0 [Choose which record function to inline](0046.010-inline-record.rfc.md)
- P0 [Keep registers without a second call](0046.011-register-block.rfc.md)
- P0 [Align private scratch](0046.012-aligned-scratch.rfc.md)
- P1 [Extract fields and choose shifts](0046.013-bit-fields.rfc.md)
- P1 [Use local flags for selection](0046.014-conditions.rfc.md)
- P1 [Map block inputs and results to registers](0046.015-block-registers.rfc.md)
- P1 [Place an exact block inside a K caller](0046.016-inline-blocks.rfc.md)
- P1 [Schedule a bounded set of reads](0046.017-read-windows.rfc.md)
- P1 [Combine and reduce byte vectors](0046.018-byte-vectors.rfc.md)
- P1 [Return several register values](0046.020-register-results.rfc.md)
- P1 [Combine record inlining with exact blocks](0046.021-inline-with-registers.rfc.md)
- P2 [Check exact words in the linked routine](0046.009-words.rfc.md)
- P2 [Prove selected results against typed K](0046.019-machine-equivalence.rfc.md)

## Decision rule

[inferred] Keep mechanisms that express a real choice and reject a
deliberate violation. Keep a speed claim only with equivalent work,
paired measurements, memory costs and uncertainty. Show the complete
path including a consumer before replacing Rust. A microkernel can
demonstrate control even when it loses. Record the loss, try a second
implementation and identify the next concrete obstacle. Withdraw an
unsound shortcut. Preserve the goal and the failing example.

[inferred] Apply the decision to the author as well as the workload.
Can a maintainer debug ordinary K, switch off one tuned routine and
reproduce the failing input? Measure the cost of an unrelated edit,
an edit to the chosen implementation and a public layout change.
Reclaim temporary outputs and account for retained artifacts. A
faster routine that requires every user to run the target assembler
or retain a second build tree needs a different integration.

[inferred] After the decoder, examine Ibex value tags, object fields,
inline caches, allocation and strings at a measured bottleneck. For
dispatch, arithmetic and bulk comparisons, start with the actual traces,
including short and exceptional paths. No port adoption or change of
production runtime is part of this trial.

## Revision

[inferred] Run independent storage and instruction trials. For the
second trial validate registers and encodings before enabling scalar
execution. Add vector operations and memory together. Compare a fused
counting consumer alongside materialization. A subsequent direct
full-row write must preserve the full decoder's error behavior.

## Review disposition

[observed] Independent [Astra](reviews/0046-direct46a.astra.md),
[Fable](reviews/0046-direct46a.fable.md) and
[Neon](reviews/0046-direct46a.neon.md) challenged the proposed order.
None found an instruction-level cause for the Ibex gap.

[inferred] Promote .008 to P0. Implement layout and caller storage
first, then measure full rows, a fused consumer and one column. Try
removing the decoder call with private specialization before changing
its ABI. Keep the machine experiment separate and standalone. Its
motivation is Charlie's explicit control goal. It is a test of expressivity
and falsifiability, with no projected Ibex win. Start with source
inspection, scalar validation and offline linked checks. Add the view
after the validator. Keep existing x86_64 templates unchanged. Leave
crossing a certified call graph closed until each machine effect and
the transitive closure can be checked. No new solver or blanket pointer
alias assertions.

## Second review

[observed] [Astra](reviews/0046-direct46b.astra.md),
[Fable](reviews/0046-direct46b.fable.md) and
[Neon](reviews/0046-direct46b.neon.md) reviewed the amended family.
Their remaining questions concern what a failed fill wrote, which
binary ran, whether the checked entry was called and whether the
benchmarks do equivalent work.

[inferred] Primary storage comparisons are the reusable full-row
table and the PC column against matched optimized Rust on each Ibex
application. Count and sizing are separate consumers. Keep walk,
collection and integrated disassembly visible. Use the median of
nine process medians of paired K/Rust time, and the second through
eighth ordered medians as a 96.1% sign interval assuming independent
continuous samples. Report scheduler and shared-host uncertainty.
A failure on either application precludes adoption.

[inferred] The storage trial added a follow-up on [choosing a record
call to inline](0046.010-inline-record.rfc.md) at P0.

[inferred] A measured second call motivated [fixed register blocks](0046.011-register-block.rfc.md) as a P0 revision.

[inferred] Review of the physical guarantees added [private scratch alignment](0046.012-aligned-scratch.rfc.md) to P0.

## Evidence from the implementation

[observed] The [direct examples](../examples/direct/README.md) give
build and query commands. The [Ibex driver](../examples/ibex3/bytecode/README.md)
gives the four comparison commands. All measurements below used this
Apple M5 Ultra, Darwin Arm64. The host was shared. No CPU pinning or
thermal isolation. Review packets are identified by digest in the
individual reviews. Design and code review are advisory.

### Ibex

[observed] I tested both versions of Ibex from LLP 0045. At
`59ad00ab` the two applications supplied 113 functions, 7,180
instructions and 26,451 bytes. At `3b2d0647` they supplied 113
functions, 6,941 instructions and 25,862 bytes. The Rust decoder
and unchanged disassembler on each revision were the independent
oracle. The table control shares generated data with K. Its two reader
specializations were also checked on every batch. Coverage includes
all 256 leads, 148 assigned, 80 payloads at two PCs, 444 interior
cuts, empty and undersized destinations, malformed inputs, written
prefixes, untouched suffixes and reusing scratch. The two new passes
make no claims about arbitrary future opcodes with operand-dependent
validation. The full decoder must remain the oracle.

[observed] Timings use `59ad00ab`. Rust 1.99.1, LLVM 23.1.1,
optimization level 3, fat LTO for Rust, one codegen unit, panic abort.
K release C through Clang 22.1.8 at O3. The C archive does not take
part in Rust LTO. Both readers receive reusable, initialized buffers
on the full table and PC tests. The matched Rust table calls an
explicitly inlined reader. A separate non-inlined Rust reader is a
diagnostic. The original engine decoder runs under this harness profile.
A production-linked engine comparison remains open.

[observed] The control and named K builds took the same experimental
build path. The existing heuristic selected no functions. The named
hint targeted `decode_inst`, including its local test callers. Generated
C hashes matched within each check setting after removing just the
attribute on the two declarations and its compiler support guard.
The independent public symbol was present in every timed binary.
The batch region had one direct row call in each control and zero
in either named build. The probe also refuses indirect calls and
unexpected plain tail branches. This does not prove all copies vanished.
The 588-byte control batch grew to 1,696 bytes with every check
forced, and 1,288 with Lean. Archive sizes were 6,408 to 7,320
and 5,680 to 5,576 bytes respectively.

[observed] Both builds requested Lean. It approved 34 of 64 sites.
The forced runs retained all 45 emitted checks. The ordinary Lean
runs emitted 30 checks and elided 15. The two modes passed the same
reference and ownership tests. Raw samples are in the
[forced](../examples/ibex3/bytecode/direct-forced.csv) and
[Lean](../examples/ibex3/bytecode/direct-lean.csv) tables. Each row
contains twelve Rust and K time pairs in ns per application pass,
with balanced shuffled order. The [summary script](../examples/direct/summarize.py)
reports K divided by Rust using the procedure above. Brackets are the
second and eighth process medians. Smaller is faster. Each row is a
separate comparison. The sign interval does not account for shared-host
correlation, repeated experimentation or simultaneous comparisons.

| Operation and check setting | mini-react-runtime | sloppy-react-dashboard |
| --- | --- | --- |
| Full rows, forced, control | 1.427 [1.411, 1.509] | 1.465 [1.427, 1.478] |
| Full rows, forced, named | 1.152 [1.133, 1.163] | 1.149 [1.132, 1.170] |
| Full rows, Lean, control | 1.449 [1.413, 1.463] | 1.453 [1.421, 1.467] |
| Full rows, Lean, named | 0.959 [0.950, 0.964] | 0.959 [0.955, 0.966] |
| PC column, forced, named | 0.927 [0.914, 0.932] | 0.930 [0.920, 0.942] |
| PC column, Lean, named | 0.907 [0.899, 0.910] | 0.910 [0.908, 0.924] |
| Count then fill, Lean, named | 0.942 [0.938, 0.945] | 0.941 [0.937, 0.947] |
| Original typed walk, Lean, named | 1.163 [1.148, 1.166] | 1.166 [1.160, 1.176] |
| Typed collect, Lean, named | 1.021 [1.005, 1.025] | 0.984 [0.971, 0.997] |
| Disassembly, Lean, named | 1.046 [1.042, 1.060] | 1.047 [1.039, 1.058] |

[observed] With Lean and the named hint, writing the PC column took
9.73 and 7.98 microseconds. Counting then filling took 19.64 and
16.01 microseconds. Each process preallocated the largest reusable
scratch for this test. The extra pass pays for discovering the exact
individual length. For either application the largest function had
525 instructions. At that capacity 40-byte full rows take 21,000
bytes and the PC column takes 2,100. Reserving for one instruction
per code byte instead uses 80,840 and 80,680 bytes for full rows
and 8,084 and 8,068 for PCs. These two savings have different causes.

[observed] [Allocator counters](../examples/ibex3/bytecode/direct-memory.csv)
reported zero timed-region allocations for reuse, sizing and PC filling
in the separate memory build. Typed collection had peaks of 61,440
bytes on Rust and 80,840 or 80,680 on K. The disassemblers both
peaked at 196,791 and 196,792 respectively. This excludes stack,
static data, allocator bookkeeping and retained caller buffers. It
does not establish a bound on process memory.

[inferred] Give the author control over the call edge. The named
request made a larger difference than the initial helper extraction.
Keep that choice opt-in because it grows code, and keep the forced
build as a diagnostic. Replacing full decode by just boundaries is
valid only for a consumer that can discard operands. The 0.33× reuse
result against a flattened original Rust decoder confounds the work
done. Use the close inline table comparison to judge the loop.
The typed walk remains the clearest integration target. Next test
a fused consumer and a direct write after error and capacity checks,
then establish an opcode-table proof for all operand ranges.
Do not adopt the port on these measurements.

### Machine routines

[observed] [Raw call pairs](../examples/direct/calls.csv) and
[linked observations](../examples/direct/artifacts.csv) cover the
separate leaf and register block. Rust 1.100.1, LLVM 23.1.5, O3,
panic abort and Clang 22.1.8. Rust uses a separate unsigned 128-bit
population count at an opaque non-inlined status and output interface.
Each pair counts 256 passes over the same 16 KiB in 16-byte pieces
and observes all results. Both sides make 262,144 calls per time.
Ordinary inlined and batched Rust can do different work. This is a
compiler control experiment without a shipping application analogue.

[observed] Tests visited all 65,536 low words of the byte swap,
16,384 varied full-width tuples including asymmetric live-register
uses, every possible byte in each of 16 lanes, all base residues,
all-ones and lengths 0 through 17. Both selection modes preserve
the output sentinel on short input. The linked checker rejected a
changed instruction and the intact leaf behind a misdirected call.
The differential check caught the deliberately wrong result before
publishing it. Exact words identify the requested region through
return for a leaf and a unique contiguous occurrence in one public
bridge for a block. The block test rejects calls or frame-register
uses in the trusted sample. Static inspection does not prove the
control flow, bindings or instruction semantics. A successful query
alone provides no post-link evidence.

| Population count vs Rust | Median and interval | Inspected bytes |
| --- | --- | --- |
| Portable K reference, leaf source | 30.638 [30.592, 30.708] | Portable |
| Differential leaf | 30.536 [30.405, 30.652] | 20 plus 148 bridge |
| Trusted leaf | 1.65489 [1.65468, 1.65573] | 20 plus 60 bridge |
| Differential block | 30.434 [30.388, 30.614] | 16 within 112 bridge |
| Trusted block | 1.00011 [0.99977, 1.00034] | 16 within 44 bridge |

[inferred] The reference deliberately uses a simple bit loop, which
dominates validation cost. Keep the checked mode for testing. Keep
the leaf when exact entry and return matter. Prefer the block for
this call boundary. The block clears the extra call and nearly all
the measured overhead. A tie with that Rust control falls short of
the parity rule. Neither native mode inherits a portable proof.
The next comparison should put many inputs behind one validation
and call boundary and compare the same inlined or batched Rust.

### Private buffers

[observed] The [scratch example](../examples/direct/scratch.lsrk)
passed Pilot, optimized C and instrumented C. The
[regression tests](../crates/laser-cli/tests/outcomes/direct.rs)
check an independent Rust layout, materialize an edited local in K,
and pass its address and second field to a separate translation unit.
All six combinations of 16, 32 and 64 bytes and O0 and O2 met the
requested base alignment and 64-byte field displacement. Names do
not escape into the ABI. Limits include 4096 bytes after rounding,
a closed K module, ordinary private fixed numeric storage and a
supported native Clang target. This is evidence for placement.
There is no measured claim about speed, total stack or cache misses.

## Assessment

[observed] Independent compiler reviews covered the implementation
in [Astra round one](reviews/0046-code46.astra.md),
[Neon round one](reviews/0046-code46.neon.md),
[Astra round two](reviews/0046-code46b.astra.md) and
[Neon round two](reviews/0046-code46b.neon.md). Review led to an
explicit IR lookup failure, more precise fixed-arity checks, emitted
header checks, a non-inlined register bridge, separate no-clobber
emission, more ABI consumers, every base displacement, equivalence of
both table controls, and a check for unexpected call edges. The view
path already calls `assert_row_layout`. Integer shifts in the existing
C path mask their count. A source inspection originally discarded
use details, with diagnostics carried by the module. The query now
reports those diagnostics. The script bridge reconstructs the ordinary
u32/bool shape after checking the solved K layout. That separate schema
has no physical request of its own. Private fixed buffers cannot cross it.

[inferred] Keep the twelve implementation choices and the measurement
protocol below as experiments. Withdraw the redundant private reader
and in-process text reads. Revise the original claim that source
inspection or word pins could suffice for deployment. Each child has
its own scoped disposition. Keep Rust in production. No change to the
ratification status of this family.

| Sub-RFC | Decision | Evidence that changed the decision |
| --- | --- | --- |
| .000 | Keep | Two-byte tail padding on both old records, matching external C and Rust consumers |
| .001 | Revise and keep | Written and committed lengths needed distinct failure behavior |
| .002 | Revise and keep | Exact entry worked, but an extra call cost 65% on the scalar-sized workload |
| .003 | Keep | Source and linked evidence could be tested independently |
| .004 | Revise and keep | A control built by hand confounded flags, so rerun through the compiler |
| .005 | Keep narrow | Byte position and reduction tests pass, portability remains open |
| .006 | Keep read-only | Short inputs preserve status and output in both selection modes |
| .007 | Keep | Asymmetric calls exercise input and output-pointer register pressure |
| .008 | Keep | The PC consumer needs a tenth of the output bytes per entry |
| .009 | Revise and keep offline | A wrong instruction and a wrong call both failed inspection |
| .010 | Keep opt-in | The call disappeared and the full-row loop improved, at a code-size cost |
| .011 | Keep experimental | The extra call disappeared. No measured advantage over matched Rust |
| .012 | Keep private | Actual addresses met the requested alignment at both optimization levels |

## Fields and conditions

[observed] On 2026-12-16 the [operand driver](../examples/direct/domain.py)
exercised every admitted immediate and flag producer and condition pair
for the two new proposals. Both standalone leaves and blocks ran in both
native modes. Each build matched 2,283 linked sequences to independently
requested LLVM encodings. This includes one deliberately wrong selection.
The [Rust oracle](../examples/direct/domain.rs) compared 149,952 scalar
results and 360 condition results per build, plus the wrong result control.
The driver creates one temporary build at a time and discards it.

[observed] In the [sample driver](../examples/direct/compare.py) the
[Lean model](../lean/LaserCheck/LaserCheck/FixedFields.lean) decodes the
words used for four examples. The driver compares the lists returned
by that same Lean invocation to the query, then matches those words in
the linked executable. For a separate leaf the driver checks the terminal
return outside the model. Each sample passed in both modes at O0, O2 and
release settings on Darwin Arm64. The proof covers arithmetic for those
words under the model. It assumes the stated inputs, ISA semantics and
portable mathematical specification. It leaves K elaboration, selection,
the bridge, execution of the linked path and the ABI trusted.

[observed] The original proofs used `bv_decide`. Checking their
axioms exposed a dependency on native evaluation in Lean 4.36.
Replacing it with bit extensionality and arithmetic proofs left
only `propext`, `Classical.choice` and `Quot.sound` in the four
`#print axioms` reports. Reversing the condition in the word list
caused the model comparison to reject it before execution.

| Sample | Requested block bytes | Entire trusted release bridge including block | Separate leaf including return | Bridge calling that leaf |
| --- | ---: | ---: | ---: | ---: |
| Descriptor shape | 4 | 16 | 8 | 40 |
| Rotate and clear high bits | 12 | 24 | 16 | 40 |
| Unsigned minimum | 8 | 20 | 12 | 40 |
| Add if it fits | 8 | 24 | 12 | 40 |

[observed] Independent code reviews by [Astra](reviews/0046-fieldscode46.astra.md)
and [Neon](reviews/0046-fieldscode46.neon.md) led to checking every linked
case, using distinct registers for extraction, testing aliases for selection,
overwriting flags before use, matching specific diagnostics and modeling
undefined registers. The model rejects writes outside x0 through x15 and
reads of undefined inputs. It tracks carry and zero. The existing population
timings address a different operation.

[observed] On the same development machine the release compiler grew
from 4,983,904 to 4,984,432 bytes. In 60 alternating pairs of fresh
processes after warmup, median elapsed time for `check` on the
[Ibex decoder](../examples/ibex3/bytecode/decode.lsrk) was 9.16 ms
before and 9.09 ms after. The median paired ratio was 0.993 with a 95%
bootstrap interval of 0.971 to 1.010. For `query machine` on the
unchanged population example at 8471621e the corresponding times
were 5.21 and 5.33 ms and the ratio 1.004 (0.988 to 1.029). Both
intervals used 10,000 paired resamples. Neither establishes a speed
change. Full clean builds and disk growth across many edits remain open.

[observed] Both pinned [Ibex revisions](0045-ibex3-port.research.md#instruction-contract)
passed the typed Rust and disassembly comparisons with named inlining,
both with Lean and with all checks forced. Across the two apps the older revision exercised
7,180 instructions and the newer one exercised 6,941.
The decoder continues to use ordinary K. This is a regression check.

[inferred] Keep .013 and the revised .014 as explicit controls.
Do not insert a per-descriptor call or claim runtime parity. To decide
whether these controls help Ibex, measure them inside a loop with the
same checked inputs, production compiler settings and real consumer.
A multiple-result ABI and a proof from actual portable IR to selected
machine semantics remain separate open problems.

[observed] The complete workspace passed 572 tests and ignored seven
after the two additions. The release compiler and ordinary K checker
have no dependency on the offline model or operand generator.

## Register placement in Ibex

[observed] The [register map](0046.015-block-registers.rfc.md)
and [private inline block](0046.016-inline-blocks.rfc.md) can be used
independently. The [K examples](../examples/direct/placement.lsrk)
exercise displaced byte views, tied and distinct outputs, six live
arguments and caller flags. The default convention still works.
A declaration in ordinary K keeps its interface, ownership and
portable meaning. Native selection is explicit and cannot transfer
a portable certificate to the selected instructions.

[observed] In the [Ibex experiment](../examples/ibex3/bytecode/placement.py)
the only selected operation is `ubfx x10, x9, #0, #4`. It extracts the
instruction width from the descriptor. The linked count and fill loops
each contained the requested `0xd3400d2a` once. The trusted loop used
the result as the width. The differential loop checked equality and
continued with the portable value. The check follows the continuing
path from PC to byte to descriptor to next PC. It requires each side
exit to leave the loop and the back edge to reach the PC copy. It does
not check all surrounding code or prove dynamic reachability.

| K form | Count bytes | Fill bytes | Calls in each loop |
| --- | ---: | ---: | ---: |
| Original expression | 268 | 388 | 0 |
| Widened portable helper | 268 | 388 | 0 |
| Separate block | 316 | 476 | 1 |
| Inline block | 268 | 388 | 0 |
| Inline with comparison | 280 | 400 | 0 |

[observed] Sizes cover the complete linked functions. The separate
helper adds another 16 bytes. No stack references appeared in the
inline loops. The [measurement recipe](../examples/ibex3/bytecode/README.md#physical-registers-in-the-pc-walk)
and [process estimates](../examples/ibex3/bytecode/placement.csv)
cover both apps on both revisions. All timings are from one Apple M5
Ultra, Darwin Arm64, LLVM 22.1.8 and Rust 1.99.1 with fat LTO.
We compared the source snapshots with the pinned Ibex commits.
The count and PC outputs agree with the shipping typed decoder on
the app corpus and synthetic cases including failures and quotas.
Rust has no shipping API with just these outputs.

[observed] Across eight cells (count and fill for two apps and two
revisions) the median paired inline/separate-block time ratios ran
from 0.618 to 0.632. The 95% intervals all lay between 0.611 and
0.638. Against the original K expression the range was 0.995 to 1.006
and all eight intervals included 1. The widened portable helper
comparison had effects in both directions. For the newer mini runtime
the inline fill relative to the widened portable helper was 1.011
(1.005 to 1.025). Pinning this instruction has no consistent advantage.

[observed] The original K walk relative to inlined Rust took 0.896 to
0.928 of the time, and 0.906 to 0.931 against separately called Rust.
All corresponding upper interval limits were below 0.955. Rust used
a safe walk over the same 512-byte table with the same validation and
quota. Each side consumed the full boundary and any PCs. This matches
call granularity for the separate case. ABI, optimizer and runtime
checks still differ. Rust can narrow its load or remove a bounds check.
K kept all runtime checks. No result establishes a win on the full
decoder or disassembler.

[observed] Each implementation reused 2,100 bytes for the older
revision's PC column and 2,216 for the newer one. The second executable
recorded zero Rust allocator events and zero additional peak bytes
during the walks. It cannot observe every native allocation. All four
temporary alternatives omit certification declarations. Ordinary K
retains the four original `certify no_alloc` declarations. On these
runs the inline archive occupied 6,920 bytes. Its build took 240 and
241 ms, including process launch. The portable helper archive occupied
6,488 bytes and took 75 and 103 ms. Cache paths differ. These are
observations of this workflow, including the cost of native selection.

[observed] Relative to 57bba19b the release compiler grew from 4,984,432
to 4,985,328 bytes. For 60 alternating warm pairs of fresh processes,
median `check` on the decoder changed from 10.89 to 10.71 ms. Median
paired ratio was 0.980 (95% interval 0.956 to 0.996). For `query machine`
on the unchanged population example, 7.03 became 7.24 ms, ratio 1.017
(0.982 to 1.083). Both intervals use 10,000 paired bootstrap resamples.
These small samples leave longer builds and the query cost open. Offline
inspection, timing and Rust builds run only on request. Temporary
build directories are scoped to a run.

[observed] The workspace passed 573 tests and ignored seven. The existing
fixed and block comparisons passed in both native modes at three
optimization levels. The instruction generator checked 2,283 linked
sequences per configuration against LLVM assembly. The placement
fixture also checks caller-visible results and failure behavior.

[inferred] Keep the optional map and private inline request. Withdraw
the per-descriptor specialization from consideration for Ibex. Keep
the simpler original K as the baseline and shipping Rust in production.
The important gain here is removing an avoidable call when an exact
sequence is necessary. An ordinary expression already gives the compiler
freedom to find a comparable implementation of this operation.

## The next batch size

[observed] Removing the call for each descriptor put an exact block
level with an ordinary expression. The byte-view rule still authorizes
just one 16-byte load, even when an existing consumer already batches
more bytes to amortize each check. In Ibex3 at 3b2d0647 the default
`ibex-vm` feature `laser-vm-simd` selects Rust `is_ascii_swar` below
32 bytes and a generated Laser v2 implementation for longer inputs,
with a Rust fallback on error. See `crates/ibex-vm/src/simd.rs` and
the existing [v128 implementation](../targets/target_a4_vm_simd/laser/vm_simd.lsr).
It combines four unsigned vectors by OR, tests the high bits and
uses a shorter loop and an overlapping final read. This is a stronger
baseline than a scalar Rust loop. JSON and string operations call
the scanner on real data.

[inferred] Test the freedom to choose a batch's exact instructions
on one borrowed range. Start with up to four 16-byte loads at constant
offsets in any chosen order, explicit byte-vector OR and unsigned
maximum reduction. The key invariant is that the machine reads exactly
the prefix authorized by the ordinary K function. An existing short
input error must precede the native access and leave the result
unpublished. Do not weaken read or clobber rules to win the benchmark.
A precise read-only operand is a separate hypothesis that requires an
alias test with adjacent writes. Keep the whole memory clobber here.

[inferred] Compare ordinary scalar K, portable vector K where available,
a mapped inline block, efficient Rust and the real hybrid kernel. Test
long, short, early failure, last-byte failure and the actual distribution
of Ibex string sizes. Separate the physical decision from the
application decision. Use this fixture to test a compiler feature,
without changing the engine. Keep the current implementation for
production until an integrated comparison including ownership,
verification and storage justifies replacing it.

[observed] The two tested Ibex revisions each contain 444 one-byte
entries in the mini runtime's string table and 392 in the dashboard's.
Of these, 798 are shorter than 16 bytes, 32 are 16 to 31, three are
32 to 63 and three are 64 or longer. All are ASCII. The four two-byte
entries are excluded. This measures stored literals, not dynamic calls.
The existing short-input path deserves its own comparison.

## ASCII results

[observed] The newer default scanner is a Rust wrapper over a generated
Laser v2 kernel for long inputs. At 59ad00ab the Arm64 implementation
in `crates/ibex-vm/src/simd.rs` uses handwritten Rust NEON above a
short scalar path. [The driver](../examples/ibex3/bytecode/scan.py)
links the matching engine for each revision. It exercises each
implementation on the stored strings and on synthetic lengths, high
bytes, alignments and tails. The [Rust comparisons](../examples/ibex3/bytecode/scan.rs)
include the default implementation, the newer raw kernel, a safe chunk
fold, `is_ascii` and explicit Arm64 intrinsics. The new K paths do
not alter either engine.

[observed] [Portable K](../examples/direct/ascii.lsrk) uses the existing
`v128` operations. An initial loop using subtraction in the guard
discharged 10 of 11 checks with Lean. With two invariants, explicit
limits and small-input branches the first complete version discharged
20 of 20. After adding examples for 64 bytes and an overlapping tail,
the release build at afff0772 discharged 22 of 22 obligations. The
compiler removed 18 checks and retained zero in the portable build.
The linked function was 344 bytes, with exactly the same instruction
words as the newer generated kernel in both measured binaries. This
is static evidence about the body on this target. Dispatch, call sites,
alignment and surrounding program behavior can still differ.

[observed] [The exact scanner](../examples/direct/windows.lsrk)
uses an inline 64-byte block followed by a 16-byte block and a possible
overlapping tail. LLVM assembly matched the requested sequences in
the linked scanner. The complete entry occupied 536 bytes, contained
no calls and retained runtime checks. The compiler reported 15 emitted
checks in this build. The differential entry occupied 668 bytes and
the 16-byte-only control 412. Replacing a source of the final OR
with the other source made the differential scanner fail at byte 63
and separately at byte 127. Both possible initial output values survived
the failure. The assembly modes have no certification claim.

[observed] Median paired time relative to the corresponding default
Ibex scanner on the same M5 Ultra. Each bracket gives the 95% interval.
The [method](../examples/ibex3/bytecode/README.md#ascii-scanners)
uses 9 processes, 12 balanced pairs per process and 120 traversals per
side per pair. The [measurements](../examples/ibex3/bytecode/scan.csv)
include the process estimates and timed executable digests.

| Revision | Input | Portable K / default | Exact K / default |
| --- | --- | ---: | ---: |
| 59ad00ab | Mini runtime strings | 1.314 [1.253, 1.389] | 1.625 [1.590, 1.691] |
| 59ad00ab | Dashboard strings | 1.339 [1.270, 1.360] | 1.698 [1.657, 1.784] |
| 59ad00ab | 16 KiB ASCII | 1.056 [1.016, 1.067] | 1.612 [1.595, 1.764] |
| 3b2d0647 | Mini runtime strings | 1.210 [1.102, 1.297] | 1.584 [1.537, 1.632] |
| 3b2d0647 | Dashboard strings | 1.148 [1.124, 1.202] | 1.563 [1.464, 1.620] |
| 3b2d0647 | 16 KiB ASCII | 0.936 [0.926, 0.938] | 1.553 [1.547, 1.653] |

[observed] The 64-byte exact version took 0.343 and 0.352 times the
16-byte version on the long ASCII buffer. Against portable K it took
1.521 and 1.667 times as long. Time on the 16 to 127 byte batch relative
to the newer default was 0.975 [0.941, 1.023]. For the first-byte
rejection the initial measurement rounded some averages down to zero.
We discarded it and repeated both complete runs using batches of 256
early exits. These are hot, reused inputs. The harness counts elapsed
time for the work requested. It does not measure bytes fetched or VM
call frequencies. Intervals describe process variation on one busy
machine, with no cross-machine estimate.

[observed] Scanning borrows the input and returns one boolean. No
result buffer is retained. Rust allocator events and extra peak bytes
were zero during every measured walk in the separate memory run.
This cannot establish a native allocation bound. With warm portable
builds the archive was 1,216 bytes and builds took 53 to 58 ms. The
explicit native builds took 180 to 204 ms for a 2,304-byte archive.
They use different cache paths. The offline tests generate sources,
listings and binaries in temporary storage and keep only summaries.

[observed] Relative to 5d87f468 the release compiler changed from
4,985,328 to 4,985,264 bytes. Median check time on the Ibex decoder
was 8.10 ms in each version. In 60 alternating pairs the median paired
ratio was 0.999 [0.985, 1.022]. The population query changed from
4.72 to 4.66 ms, ratio 0.993 [0.975, 1.019]. Intervals use 10,000
paired bootstrap resamples. These do not establish a cost change. The
workspace passed 574 tests with seven ignored. Both PC-placement
and ordinary forced-check decoder comparisons still passed on 3b2d0647.

[inferred] Keep .017 and .018 as checked, opt-in compiler features.
Keep the portable K scanner as a verified reference. Withdraw the
hand-written specialization as an adoption candidate. Keep the
shipping implementation in place. Measure the cost of short calls
from a K caller, a checked inline wrapper and batches of strings with
real dynamic frequencies before drawing conclusions about the VM.
An exact implementation needs its own equivalence evidence. Imposing
a call per short string can dominate the work inside it.

## Relating selected words to current K

[observed] The [four scalar proofs](../lean/LaserCheck/LaserCheck/FixedFields.lean)
compare word lists with handwritten mathematics. Their inputs do
not depend on the current K expression. The incorrect OR in the
[scanner trial](../examples/ibex3/bytecode/scan.py) passed instruction
and footprint validation. Differential execution caught it only with
a distinguishing input. In trusted mode that instruction is the
author's choice.

[inferred] An engineer needs an optional proof that follows edits to
either implementation. Derive a closed computation from the actual
typed K body and independently decode the words under the requested
register map. Quantify over all input words of a valid call. Require
successful execution and equality. Keep the ISA model, portable
translation, linked bytes, ABI and actual execution distinct. The
[proof proposal](0046.019-machine-equivalence.rfc.md) starts at a
single selected routine. A useful first result would reject changes
to either the high-bit mask or the final vector OR without needing a
test case. No broadening of certification follows from a model proof.

## Proof results

[observed] On 2026-12-16 the [offline checks](../examples/direct/proof_cases.py)
proved result equality for seven fixed leaves, six mapped or inline
blocks and both scanner blocks. A new base register and a reordered
load pair still proved. A leaf containing only a return also proved.
Changing the K mask, swapping the first two input registers, reversing
the unsigned condition, or dropping one input of the last vector OR
each prevented a proof. Lean established distinct results for a
specific input in each case. For the last case that input was 63 zero
bytes followed by 0x80. Changing the internal comparison to always
succeed, to compare a result with itself, or to accept failed
executions broke its required equivalence with the public statement.

[observed] [The Ibex driver](../examples/ibex3/bytecode/scan.py)
with `--prove` checked two fresh links on Darwin Arm64, Rust at
59ad00ab and the hybrid at 3b2d0647. The 64-byte computation matched
at byte offset 96 of `_direct_scan` and 192 of `_replay_scan`.
The 16-byte computation matched twice in each, at 248 and 496,
and at 392 and 480 respectively. Both images also contained the
incorrect sequence at 192 in the deliberate negative control.
Both passed the Rust comparisons on application strings, alignment,
length, byte position, and failure behavior. This verifies neither
the enclosing loop nor control reaching those sites. The
[previous timing results](#ascii-results) still govern adoption.
These changes add no runtime code to the scanner.

[observed] A single proof invocation on `high16` and `high64` took
3.62 s. The 14,548 bytes of Lean replayed in 3.34 s with Lean 4.36.0.
Darwin time reported 861,470,720 bytes maximum resident and 183,082,664
bytes peak footprint for Lean. Both transitive axiom reports contained
only `propext`, `Classical.choice` and `Quot.sound`. The driver uses
standard input and writes no proof cache. Ordinary builds never run it.

[observed] Relative to e9556102 the release CLI grew 17,424 bytes
to 5,002,688. For 60 alternating fresh-process pairs, median new/old
time ratios for checking the Ibex decoder and querying population
were 1.054 [0.987, 1.089] and 0.963 [0.924, 1.007]. A further 240
pairs gave 1.005 [0.966, 1.031] and 0.995 [0.970, 1.015].
The second run's check medians were 13.55 and 13.45 ms and query
medians were 6.90 and 6.76 ms. Brackets give the central 95% of
10,000 paired bootstrap resamples. No clear latency change emerged.
The workspace passed 575 tests with seven ignored.

[inferred] Keep [0046.019](0046.019-machine-equivalence.rfc.md)
for explicit evidence about the selected computation. A well-typed
program can still return a wrong answer. Keep the independent Rust
oracle and the separate observation of linked words. For the next
Ibex section, measure the walk together with the first consumer of
decoded operands. Check every result and error before interpreting
the cost of materializing intermediate rows.

## Returning several values

[observed] [The decoder](../examples/ibex3/bytecode/decode.lsrk)
reads a 16-bit descriptor. It needs a width before checking the
payload length, and a shape and canonical opcode afterwards.
The [existing experiment](#register-placement-in-ibex) selected only
the width and did no better than ordinary K. The current
[block convention](0046.015-block-registers.rfc.md) names one result,
so an author cannot specify all three operations together and consume
the results as distinct K fields.

[inferred] Try returning a small record directly. A record also
describes a quotient and remainder or several independent lanes.
Making a caller unpack a chosen word would duplicate the original
problem. An implicit multi-register calling convention would change
unrelated calls. Keep the new choice inside an existing explicit
block, with the public data layout and calling convention intact.
Measure the cost of earlier computation, more live registers, and
the record boundary in the typed decoder. See
[the register results proposal](0046.020-register-results.rfc.md).

## Register result measurements

[observed] The [experiment](../examples/ibex3/bytecode/results.py)
selects either three outputs on reading the descriptor or two outputs
after checking the width. We tested the complete typed decoder and
the unchanged disassembler against shipping Rust on Ibex3 at 59ad00ab
and 3b2d0647. Both exact variants also passed with a comparison on
every block. This includes 256 lead bytes, 444 interior cuts, 80
payloads per wire at two PCs, overlapping windows in the standalone
test, and the two app modules. The selected words matched in both
linked decoders at byte offset 76 for early extraction or 244 for late.
A match in a caller does not prove its data flow.

[observed] [Measured ratios](../examples/ibex3/bytecode/results.csv)
use 3b2d0647, all runtime checks retained, the existing release
profile, Darwin Arm64 and Rust 1.99.1. Each cell is K time divided by
Rust time, using nine process medians of twelve pairs. Brackets
give the second and eighth ordered estimates. Builds are separate
per row. Ratios across rows are indirect comparisons. The shipping
typed walk and integrated disassembly have independent Rust references.

| K variant | Mini walk | Dashboard walk | Mini disassembly | Dashboard disassembly |
| --- | ---: | ---: | ---: | ---: |
| Original | 1.147 [1.136,1.155] | 1.153 [1.150,1.160] | 1.047 [1.032,1.053] | 1.058 [1.050,1.065] |
| Early portable | 1.154 [1.146,1.195] | 1.159 [1.151,1.177] | 1.050 [1.034,1.088] | 1.043 [1.027,1.068] |
| Early exact | 1.144 [1.139,1.153] | 1.147 [1.139,1.155] | 1.051 [1.043,1.055] | 1.035 [1.028,1.044] |
| Late portable | 1.152 [1.146,1.186] | 1.151 [1.129,1.168] | 1.047 [1.033,1.055] | 1.043 [1.016,1.064] |
| Late exact | 1.148 [1.127,1.155] | 1.164 [1.148,1.183] | 1.046 [1.041,1.068] | 1.048 [1.045,1.061] |

[observed] A batch of rejected single-byte inputs took 2.234 times
shipping Rust on the original, 2.224 for early exact and 2.231 for
late exact. Whole rows against optimized Rust sharing the table
took 1.395 to 1.481 times the inlined Rust reader for the two exact
variants. Against a separately called Rust reader these ratios fell
to 0.881 through 0.921. Table sharing and a different call boundary
limit that comparison. No equal-cost Rust instruction variant was
established. The [method](../examples/ibex3/bytecode/README.md#register-results-in-the-full-decoder)
keeps each original typed value or error observable.

[observed] The linked entries grew from 1,156 to 1,228 bytes with
early extraction and from 1,148 to 1,240 with late extraction relative
to their portable helpers. All four had zero calls and one observed
stack reference. The Rust allocator recorded zero events for both
walks. Disassembly on both sides recorded 346 allocations with
196,791 peak additional bytes for the mini runtime, and 251 with
196,792 for the dashboard. The table pass reused 85,040 and 84,880
bytes per side. The allocator cannot observe every native allocation.
The four `no_alloc` declarations remain in the original. Tests on
temporary alternatives omit them. A single build trial took 320
and 321 ms for the two exact archives, 6,448 and 6,456 bytes.
Cache state and proof work differ across modes.

[observed] Relative to 2e81bf43 the release compiler grew 3,056 bytes
to 5,005,744. Across 240 alternating process pairs the median check
changed from 13.94 to 14.32 ms, paired ratio 1.018 [0.991,1.036].
The population query changed from 7.57 to 7.83 ms, ratio 1.004
[0.977,1.030]. Intervals use 10,000 paired bootstrap resamples.
The proof driver for five blocks took 8.01 s once and 1.17 to
1.23 s on three repeats, with identical output. The 17,473 bytes of
Lean replayed in 1.38 s, peak footprint 190,356,872 bytes. A separate
six-result block with sixty dependent additions exhausted the default
recursion limit. With a local depth of 4,096 it proved in 1.53 s,
peak footprint 232,037,792 bytes. Proofs run offline with a Lean
memory limit and a wall timeout. The workspace passed 576 tests
and ignored seven.

[inferred] Keep [the control](0046.020-register-results.rfc.md)
and keep the simpler decoder. The main unanswered question is how
to consume typed instructions without a separate call and temporary
record for each one. Test that boundary in the next experiment.
Do not select the exact helpers or replace the Rust implementation.

## Keeping an exact block inside a larger loop

[observed] At 352a4058, asking for `--inline-record decode_inst` with
`--check-asm` on [the descriptor trial](../examples/ibex3/bytecode/results.py)
produces `unsupported option --check-asm for --inline-record`. Using
the named portable path alone removes the local call. The assembly
path alone pins the words inside the called decoder. An author
cannot ask for both. The [timing gap](#register-result-measurements)
between a separate and an inlined Rust reader makes this worth testing.

[inferred] Keep two decisions independent. One selects instructions
on a particular target. The other requests placement of the ordinary
K computation containing them. Sharing the existing emitter and
validation can preserve their individual checks. A linked witness
should identify the block in the larger loop and the public entry.
A caller consuming only a few fields tests whether the record has
to survive across a call. Compare the emitted code with full-row
materialization, and compare the consumer with an equally specialized
Rust implementation. See [the proposal](0046.021-inline-with-registers.rfc.md)
and [the Ibex experiment](0045.001-cache-use.research.md).

[observed] [The assessment](0046.021-inline-with-registers.rfc.md#code-review-and-assessment)
found the requested words in the larger loop and caught a mismatch
in an unused result. Placement reduced time by about one fifth
versus a separate call. The hand-chosen instructions offered no
reliable advantage over portable extraction. Inlining with the Lean
check mask preserved was substantially faster on both apps.

[inferred] Keep the control experimental. Prioritize preserving
proofs across real module boundaries. Making the low-level choice
available is valuable even when a particular choice loses.

## Removing a record call between modules

[observed] The [Ibex consumer](0045.001-cache-use.research.md#measurements)
took about 1.7 times matched Rust time with two modules. A combined
portable variant with named inlining and the Lean mask was close to
Rust. At d52eb117, `--inline-record decode_inst` on the importing
file is rejected. In a local test, the two C units from that verified
build were kept separate. Marking the provider declaration and body
`always_inline`, compiling each to unoptimized bitcode with release
flags, running `llvm-link` and compiling that bitcode at O3 produced
a 6,856-byte native object on Apple Arm64. Both entry points survived.
The consumer's only call relocation was a stack check failure path.

[inferred] Give the K author the same choice without copying
definitions between modules. Reuse the verifier at its existing
boundary. Direct control includes deciding whether a record must
cross a call at all. Measure how much work the larger optimization
unit adds. Compare against the same pipeline without a hint where
possible. See [the experiment](0046.022-inline-imported-records.rfc.md).

[observed] After [two panel rounds and a code review](0046.022-inline-imported-records.rfc.md#code-review),
the compiler emits a private copy from the verified provider IR
for explicitly selected callers. With the same K modules and checks,
the Ibex consumer took 55–57% of its previous time on the two apps.
The linked call disappeared. Unhinted bitcode combination retained
the call. [inferred] Keep explicit placement, including the ordinary
public provider, and withdraw the bitcode dependency. Recompiling the
specialized consumer adds to warm builds. Any future reuse must
identify the actual code, data and check decisions behind the public
interface. The [measurements](0046.022-inline-imported-records.rfc.md#assessment)
also rule out generalizing the application result to repeat streams.

## Keeping source checks when selecting instructions

[observed] At e51da3c2 the [property walk](0046.021-inline-with-registers.rfc.md#code-review-and-assessment)
needed its certificates removed to use a three-instruction helper.
The assembly path forced all 51 runtime checks, while the equivalent
portable build eliminated 15. The ordinary [two-module control](0046.022-inline-imported-records.rfc.md#assessment)
took about 0.96 times equivalent Rust on both apps. A separate
[Lean proof](0046.019-machine-equivalence.rfc.md) already covers
all three selected results under the word model. It has no bearing
on what a later build selects. A Clang 22 probe on Apple Arm64
using `.inst 0xd3400d2a` in a register block produced the expected
`ubfx x10, x9, #0, #4` word.

[inferred] Tie both checks to the same build and emit the numeric
words that the model consumed. This can separate the costs of the
instruction choice and verification policy. The author should be
able to keep ordinary checks and portable bodies throughout the
experiment. Direct control still needs an honest distinction between
checking a model, observing a linked caller and proving its behavior.
See [checking selected words](0046.023-check-selected-words.rfc.md).

[observed] The [checked build](0046.023-check-selected-words.rfc.md#cost-and-disposition)
now proves the selected computation against portable K under the
Arm64 model and carries ordinary check decisions into its caller.
In both Ibex app sets the selected property walk took 19–20% less
time with those decisions than with every runtime check forced.
With the same decisions the selected walk still took 17–18% longer
than the portable helper. The ASCII result also depended on input
length. The opt-in proof added about 0.8 seconds to the property
build. The two ordinary CLI timing intervals included parity.

[inferred] Keep the checked build as a tool for experiments. Withdraw
both replacements as general performance recommendations. The next
test should make the hot caller's actual outputs explicit and measure
how much work can disappear when some results are unused.

## What the caller knows about a register

[observed] In the [checked experiment](0046.023-check-selected-words.rfc.md#workloads)
the private block extracted three bounded fields. The property walk
uses the width and opcode. Yet it cannot discard the shape entirely.
Even after inlining, the shape selects decoding paths with residual
bounds checks. The emitted C also treats the outputs as unrestricted
64-bit values. The Arm64 caller at e883921e narrowed the width twice
and checked its nonzero value again after conversion to a byte.

[observed] A local Clang 22 probe on the checked archive source
added unsigned masks 15, 15 and 255 to the saved outputs. The property
function shrank from 776 to 708 bytes. The three chosen instruction
words stayed contiguous. This added work after the block too, including
a mask on the path from width to the next program counter. Telling
Clang to assume these bounds yielded 704 bytes. An incorrect assumption
could invalidate the surrounding program. Neither size predicts speed.

[inferred] Let an author expose the range of a register result with
independent evidence, preserving the exact instructions and checks.
Compare that choice against writing the same masks in ordinary K
and keeping extraction portable. Time the complete consumer. Avoid
assuming all the lost time is from register allocation or dead fields.
See [result widths](0046.024-register-result-widths.rfc.md).

[observed] The panel opposed a second spelling of facts already
expressed in K. [Ordinary masks](0046.024-register-result-widths.rfc.md#assessment)
recovered a small part of the time. Computing width independently
saved more. [Selecting functions](0046.025-select-exact-functions.rfc.md#workloads)
on a single file isolated the cost. Fixing only width added about
14% on the apps. Fixing just shape and opcode after validation
added about 2%. The all-portable control took 0.95–0.96 times
matched Rust on the two application walks and 1.72–1.95 times
as long on repeat inputs. Neither app exercises the repeat case.

[inferred] **Keep** explicit per-function selection with a portable
control. **Withdraw** register width syntax. Use K for values on the
path to the next byte until a better instruction sequence earns its
cost. Next test whether verified properties of an immutable descriptor
table can eliminate the shape checks and whether a validation-only
loop after a duplicate closes the repeat gap.

## Loops as specifications

[observed] At 222cbfbc1, [bits](../examples/direct/bits.lsrk)
can choose seven of nine fixed Arm64 leaves for a proved build.
The two omissions express byte reversal as eight successive
shifts and population count as 64 paired additions. The fixed
validator already enforces constant trip counts, no invariants,
total scalar updates and unconditional bounded loads. The proof
extractor rejects both loops. The separate Lean decoder has no
semantics for `rev`, `cnt` or `addv`.

[observed] In Ibex3 3b2d0647, `crates/ibex-aot/src/analyze.rs`
defines `RegSet::len` as the sum of the population counts of four
64-bit words. A set can contain 256 registers. A single byte sum
across both halves could report zero for a full set. A 128-bit
reduction can count at most 128. The existing split version zero-extends
each byte with `umov` before the scalar addition. Summing the
lanes first requires a wider final reduction.

[inferred] This is a test of whether K can keep an obvious scalar
loop as its contract when an author chooses the vector registers
and instructions. Unrolling generates hundreds of intermediate
results and can make replay cost depend on the trip count. A popcount
intrinsic alone would leave verification of the loop unresolved.
Prefer [one typed iteration](0046.026-loop-specifications.rfc.md)
and explicit machine semantics. Require the theorem to survive
a register change and fail on a wrong step, byte order or trip
count. Distinguish a failed proof from a counterexample. Compare
two halves against actual live register sets. No claim that counting
them dominates AOT time.

[observed] [Loop specifications](0046.026-loop-specifications.rfc.md#cost-and-decision)
now let both original leaves pass together with the other seven.
The replay checks one-step equations before induction. Adding a
temporary and reassociating the additions still worked. The
same seven proofs took 22% longer. The ordinary check rose by
38 microseconds on the live-set example.

[observed] [Widening reduction](0046.027-widening-reductions.rfc.md#results)
gives an all-input result theorem for a 32-byte set and a
concrete counterexample to a byte reduction. Both application
corpora omit the upper half entirely. The full set wraps to zero
if we choose the wrong instruction. Timed borrowed traversal
took about 56% of the existing method's time. Even a word copy
before the call erased that win. Handwritten Rust NEON was faster
than either K choice.

[inferred] Preserve a clear scalar loop as a specification, even
when its execution cost makes it unsuitable for deployment.
Measure the borrow and any representation conversion at the real
caller. Keep proof latency and saved artifact sizes visible in
the same experiment.

## Borrowing words and choosing load pairs

[observed] In [the live-set comparison](0046.027-widening-reductions.rfc.md#results)
a copy erased a win on the original Rust method. The explicit
Rust vector loop still won on identical storage. It used a pair
load. The matched K loop used two single loads. K currently
requires an immutable `Slice[u8]` followed by `read_u64_le`
for each word in a memory-reading fixed implementation. A
regular K function can take a `Slice[u64]` and index it. This
useful distinction in source types disappears precisely where
the author wants control over placement and instructions.

[observed] Ibex3 3b2d0647 exposes `RegSet::words(self) -> [u64; 4]`.
That is a value. A caller can safely borrow a flattened slice of
word arrays it owns. Borrowing an array of the engine's private
records directly would require an additional representation
agreement. `compute_liveness` uses union and difference over four
words. The existing K control block cannot put a pair of loaded
words directly into integer registers for these operations.

[inferred] Explore keeping the caller's unit all the way to the
check and giving the author separate control of the load shape.
Test each decision independently. Hold arithmetic and caller
constant where possible. Use the existing byte implementation,
two separate vector loads, a paired vector load, scalar pair
extraction and a typed Rust view as controls. Measure direct use
of word storage and account separately for its preparation.
A faster traversal of already packed arrays cannot establish
that conversion or an integrated caller is faster. Keep Rust
in place.

### Review of the borrowing experiment

[observed] [Astra](reviews/0046-wordstudy57.astra.md) put
typed storage first. [Neon](reviews/0046-wordstudy57.neon.md)
preferred paired loads. Both emphasized checking the guards.
[Fable](reviews/0046-wordstudy57.fable.md) requested pricing
the instructions with the same surrounding loop before attributing
the NEON advantage to a load or a move.

[observed] I tried all four combinations in a local Arm64 loop
on the M5 Ultra, holding the reduction, pointer increment, sum
and countdown constant. The two single loads with `umov` were
the reference. Place loop heads at 0, 16, 32 and 48 modulo 64,
repeat in reverse function order. Each function traversed
7,616 synthetic 32-byte sets with a known sum. Nine processes
per order, 12 balanced pairs of 160 traversals per process.
Medians of process medians ranged from 0.9987 to 1.0002 for
all alternatives. No useful separation from the repeated
control and placement variation. The isolated experiment rules
out choosing either instruction as a demonstrated speed fix
on this evidence.

[observed] The existing linked K traversal maintains three
induction values, a pointer, an offset and a remaining count.
It checks for a short prefix inside the loop. Ibex3
`crates/ibex-aot/src/emit.rs` uses `RegSet::is_empty` in
actual code generation. Its four-word OR is a consumer of
integer loads independent of the population experiment.
`compute_liveness` itself needs several inputs and two sets
of outputs. A single-view operation cannot replace it.

[inferred] Test [word views](0046.028-word-views.rfc.md) and
[load pairs](0046.029-paired-loads.rfc.md) as separate changes.
The latter enable direct integer results and a four-byte
reduction in code size for a vector pair. Leave the move alone.
Investigate loop shape independently. Preserve the check unless
its precondition follows from checked facts.

### Inspecting the source that will be built

[observed] At ee5c88581, `query machine --proof-input` on
[the live set example](../examples/ibex3/bytecode/live.lsrk)
fails with `certification cannot cover native alternatives`.
The release selection supports `certify no_alloc`. The offline
test had to remove each request before running the query.
The edited input has a different source identity.

[inferred] Support [inspection of the same declaration](0046.030-inspect-certificates.rfc.md).
The user should be able to see the typed prefix, requested words
and portable proof input without editing a certificate or
confusing source inspection with a checked release.

### Integrated comparison for the word experiment

[inferred] Before timing, pin `emit.rs` and change the four
`RegSet::is_empty` calls on `regs`, `entry_live` and `live_after`
in a temporary copy. Pass the four words from the public accessor
to the checked K export, without relying on private layout.
Require identical C from `emit_c_module` on each full application.
Include the full analysis, boundary, text allocation and drop.
Keep a separate untimed counter of actual calls. Compare to
the unmodified Cargo build and a same-flags Rust rebuild. Give
both baselines their normal inlining. Use two module emissions per
side because a full invocation is much larger than a word scan.
Keep the section procedure for pairing, link orders, memory and
intervals. Require an upper elapsed ratio bound at most one in
each order on every primary comparison before adoption. Any
failure, missing comparison or unresolved placement effect
keeps the engine in Rust.

### What crossed the boundary

[observed] [The results](0046.028-word-views.rfc.md#results)
cover 13,882 sets and two complete module emissions per timing
sample. Explicitly loading the original K loop through a word
view worked without copying when the caller already had a word
array. Filling one for the scan erased the speed advantage.
Changing the loop condition cut the linked span from 116 to
92 bytes. [A load pair](0046.029-paired-loads.rfc.md#decision)
removed another four. The vector version still lost to Rust
NEON on the apps. Portable K did better than manually selected
integer pairs on emptiness. Both integrated variants missed
the threshold for replacing Rust.

[observed] [The query](0046.030-inspect-certificates.rfc.md#assessment)
can now report the requested machine body and proof input
without altering the certificate-bearing source. Replaying the
same seven proved functions took 0.941× the previous build
time with the simplified imports and the extended model.

[inferred] Keep explicit selection local to a function and
continue comparing ordinary K in the same caller. The next
useful test for these sets needs to preserve word storage
across several operations. Study the enclosing loop and the
multi-input register interface before concluding that the
kernel needs more instructions.

## Remaining work

[inferred] The performance ceiling is still open. The next string decision
needs a dynamic workload trace. Compare a fused consumer with a
short path inside the K caller. Preserve the same checked ranges
and borrowed storage. For the decoder, preserve the full-row
oracle and fuse the walk or write directly into the destination.
A portable intrinsic needs a scalar specification, target selection,
and a fallback on another target. Writes require exclusive range
checking and separate replay buffers. Control flow needs a graph
of register states, flag effects and termination evidence. Larger
physical layouts need proof that every placement provider meets the
alignment and relocation contract. Unproved features remain open
including custom allocation policies, transitive stack budgets, packed
layouts, arbitrary stores, branches, physical calling conventions,
other fixed architectures and formal equivalence of final code.

## Validation record

[observed] On 2026-12-16 the earlier workspace run passed 570 tests and
ignored seven. An earlier overlapping run failed two tests involving
the build fingerprint and a native timeout. Both passed on the stable
full rerun. The seven direct-control regression tests are in
[the CLI suite](../crates/laser-cli/tests/outcomes/direct.rs).
The [linked comparison](../examples/direct/compare.py) additionally
passed with `--check-levels` for leaves and blocks at O0 and O2,
in both native modes. The first O0 inspection failed closed because
the differential bridge retained the reference call. The added check
requires the exact reference target followed by the requested leaf
in that configuration. The release check still requires the single
direct leaf call. The extra runs reproduced both measured trusted
executable digests. No experimental code was installed in Ibex.

## Several live inputs

[observed] In Ibex3 3b2d0647, `ibex-aot/src/analyze.rs` lines
906–972, `compute_liveness` repeatedly solves two equations.
Each input and output is a distinct 256-bit register set.

```text
after = exceptions | (normal & ~definitions)
live_in = uses | after
```

[observed] The exception path can retain a register clobbered
on the normal path. The actual implementation reads the first
operand of the union from exception successors, subtracts the
definitions only from normal successors and tests both outputs
for a change. The backward pass updates one instruction at a
time. Batching independent rows would change what its predecessors
see. The [last trial](0046.028-word-views.rfc.md#results)
found converting storage just for one call cost more than the
specialization saved.

[observed] At a71e31fb4 K accepts ordinary functions with
several read-only parameters. An exact body takes up to six
u64s or one borrowed prefix. There is one base, one unit, one
mask of covered chunks and at most six named u64 results.
Neither the base nor the result model can express the two
equations as one checked operation. Concatenating four sets
would require a scratch copy of 128 bytes, beyond the current
single 64-byte prefix. The opcode set also lacks bit clear.

[inferred] Give every input its own identity through typed
extraction, register placement, modeled memory and the emitted
bounds checks. Allow arbitrary overlap of immutable inputs.
A proof quantifying over independent words includes assignments
with equal or overlapping contents. Keep write-back out of this
claim. Consider BIC on u64s and an eight-field result so an
author can compute both sets before leaving the instruction
block. Compare with ordinary K, hand-chosen Rust instructions
where helpful, the original optimizer and an unchanged rebuild.
Measure the cost of crossing the call boundary. A faster
inner instruction sequence alone cannot justify adoption.

[inferred] Use disposable copies of the engine. Borrow actual
arrays inside their declaring module. Retain the original
update order, successor and exception logic, and termination
test. Compare all live sets and generated C, plus synthetic
exceptional edges and high registers. We need to know how many
real edges exercise each operand. Reject a design that requires
a private layout assumption, weakens the short-input contract,
permits a missing guard, or turns a modeled result into a
claim about the complete binary.

## Input review and evaluation plan

[observed] [Astra](reviews/0046-viewsstudy58.astra.md)
emphasized the effect of materializing values forced out of
registers. [Neon](reviews/0046-viewsstudy58.neon.md)
suggested a vector implementation and moving the loop into K.
[Fable](reviews/0046-viewsstudy58.fable.md) suggested borrowing
successors directly and checking real exception and register
frequencies before attempting specialization. All challenged
an indirect Rust call as a proxy for the shipping implementation.
The unmodified K compiler already builds the ordinary four-view
version and exports a checked 64-byte record.

[inferred] Try [several inputs](0046.031-several-inputs.rfc.md),
[bit clear](0046.032-bit-clear.rfc.md) and
[eight outputs](0046.033-eight-outputs.rfc.md) together. Test
an explicit vector sequence alongside scalar BIC. Borrow
`&set.0` inside the engine's own module, never reinterpret a
record or successor collection. The whole loop would require
an agreement about graph representation. First price a direct
transfer, then test the proposed borrowing of normal successors
to remove the temporary union where possible. Do not skip
upper words on the basis of register count alone.

[inferred] The primary applications are mini-react-runtime and
sloppy-react-dashboard regenerated with Ibex3 3b2d0647. Require
equality of every live set, generated C and measured memory
behavior. Measure repeated updates from actual traces, all
function analyses and complete emission, including construction
and destruction. Compare safe Rust inside the analyzer, a
matched checked boundary, portable K, selected scalar and
selected vector K. Include the unmodified Cargo build and
a same-source rebuild. Check linked instruction sequences.
Use nine processes per link order and twelve balanced pairs
each, equal work on both sides, a repeated Rust control and
95% bootstrap intervals for the median of process medians.
Require the upper ratio no greater than one on each primary
comparison before adoption. A regression keeps production Rust.
Compare ordinary checking, proof builds, retained and temporary
disk use, before and after. Avoid new persistent files per
selection. No cross-product specialization.

## Four-input assessment

[observed] The [measured transfer](0046.033-eight-outputs.rfc.md#results)
distinguishes exact instruction selection inside the block
from the cost of handing back its result. Reusing the incoming
pointer registers saved four moves. Extracting each lane
still took eight instructions. Integer K beat the checked
Rust row and lost in the real loop. [Proof selection](0046.031-several-inputs.rfc.md#compiler-cost)
cut emitted proof source on old examples. Proof time has
enough uncertainty to warrant continued measurement.

[inferred] Keep independent checked views, [bit clear and D
moves](0046.032-bit-clear.rfc.md#assessment) and the wider result
record. Keep the sequential Rust engine. Next test whether
a typed vector result can remain in its assigned register up
to a compiler-managed store. Preserve the ordinary K record,
disjoint destination, full guard coverage and comparison mode.
Measure that separately from moving a larger loop into K.

[observed] The final workspace run passed 610 tests. A previous
run failed the native timeout case in `arms`. It passed alone
and in the full rerun with three workers. All seven tests
ignored by default passed separately. ThinLTO ran with the
workspace tools. Six bridge and migration tests used the
previously audited 59ad00ab Ibex SDK, tsc 7.0.2 and rustc
1.97.0 for script linking in a disposable build. The transfer
experiment itself used 3b2d0647. The direct driver passed 91
Lean cases and the encoding sweep checked 18,048 load pairs
and 4,864 bit clears and lane moves against LLVM. These are
independent checks on parts of the translation. The result
proof still begins after successful input checks.

## Where the result goes

[observed] The [four-view trial](0046.033-eight-outputs.rfc.md#results)
at 45995ed6a removed four moves by reusing input registers,
yet its pinned vector function still needs eight instructions
to put the eight u64 fields in X registers. Clang then writes
the fields with four STP X pairs. The checked Rust comparator
writes them with two STP Q pairs. The optimized integer K
loop still lost to Rust. Both final code shape and the
frequency of calls matter.

[observed] The [K return](../examples/ibex3/bytecode/transfer.lsrk)
already describes a 64-byte record with every offset specified.
The [emitter](../crates/laser-emit-c/src/machine.rs) only
accepts X result registers. The [model](../lean/LaserCheck/LaserCheck/MachineResult.lean)
can already recover the mathematical value of each D lane
of a loaded, ORed or bit-cleared vector. It propagates
partial results separately and never treats the byte sum
of two vectors as addition of whole words.

[inferred] Investigate two levels of control. First let an
author name the final location of each field, including
`v0.d[1]`. The compiler binds the entire register and
constructs the ordinary record once, preserving comparison
before publication. Second let the author choose exact stores
to a dedicated result base, including order and instruction
words. This would require a different contract. The only
writable object would be the result record. Finish every
input read first. Require complete nonoverlapping coverage
and prove the stored fields by independently decoding the
store instructions. In comparison mode give the block fresh
storage and publish only on agreement.

[inferred] Compare the two approaches at the same ABI and
on the same live sets. Keeping a vector resident gives the
optimizer latitude to choose stores. Exact instructions may
avoid remaining moves, force an unwanted pointer register or
constrain scheduling. Neither removes a call. Measure the
choice against the best previous integer block and against
Rust with the same successor borrow. Also keep a shipping
baseline and distinguish time spent in the row, the loop,
analysis and emission. Count memory, compilation and disk
costs. The desired outcome is precise control with visible
evidence even where the production decision remains Rust.

## Result placement review

[observed] [Astra](reviews/0046-lanestudy59.astra.md) asked
for mixed outputs, one binding per physical vector and an
independent store decoder. [Neon](reviews/0046-lanestudy59.neon.md)
and [Fable](reviews/0046-lanestudy59.fable.md) preferred
letting the bridge choose stores if it can do as well.
Fable suggested a thin-pointer Rust comparison and looking
at the actual final store words. All three challenged a
speed claim based on the row. In a four-word Clang 22.1.8
trial both binding q6 and q7 as 16-byte outputs and assigning
all four lanes and writing the pair explicitly gave the same
load and store words, 0xad401c06 and 0xad001c26.

[inferred] Default to [named lanes](0046.034-vector-results.rfc.md).
Permit arbitrary assignments to u64 fields. A C field assignment
does not rely on adjacency. Require adjacent eight-byte fields
and exact physical layout for [explicit result stores](0046.035-result-stores.rfc.md).
Try both because the control goal includes instruction choice,
even when the default chooses equally well. Test reversed store
order to distinguish a real choice. Separate exact words in a
block from observations of compiler-generated stores. Charge
the reference computation and publication separately. Retain
the ordinary export contract and caller ownership rules.

[inferred] Measure the two applications and both link orders
as in [the transfer study](0046.033-eight-outputs.rfc.md#results).
Use the same successor borrow. Compare the matched Rust row,
the integer K combination, Rust with the same borrow, the
unaltered rebuild and the shipping Cargo build. Add a diagnostic
out-of-line Rust operation over four fixed-size arrays to price
the boundary without dynamic lengths. Use the same count of
processes and balanced pairs. Keep Rust unless the upper
95% ratio is at most one on every primary comparison. Include
the original Rust allocation measures, linked stores, frame
traffic, compilation and temporary and retained disk use.

## Result placement assessment

[observed] [Named vector lanes](0046.034-vector-results.rfc.md)
and [explicit result stores](0046.035-result-stores.rfc.md#measurements)
both removed eight extractions and halved the store count
in the linked Ibex3 transfer. Choosing the result base and
reversing the stores changed the words as requested. The
smaller version still loses time in the full liveness pass.
The portable implementation remains the comparison target.
Lean checks the selected words and relative reads, writes
and values after successful guards. The foreign call, actual
storage and linked binary remain outside that proof.

[observed] The workspace passed 613 tests. The seven optional
cases passed separately, including ThinLTO and the six SDK
tests using the same tools and Ibex revision as in the
[four-input study](#four-input-assessment). The direct tests
covered 136 proof cases and 30,704 result-store encodings
against LLVM. See [compiler cost](0046.035-result-stores.rfc.md#compiler-cost)
for the decoder revision, uncertainty and disk measurements.

[inferred] Keep both controls. Prefer names when the store
sequence is immaterial. Move the next experiment to a loop
that keeps several results in registers between steps and
test the cost of the whole caller. Preserve the current
successful-input proof and add evidence for the traversal
before making claims about it.

## Keeping the reverse traversal in K

[observed] The [result placement trial](0046.035-result-stores.rfc.md#measurements)
removed eight register moves and halved stores. The enclosing
liveness pass still lost 6–8% against unmodified rebuilt Rust.
Even the thin Rust call lost. For most updates there is one
normal successor and no handler. [The census](0046.031-several-inputs.rfc.md#revision)
also recorded hundreds of joins and exception edges on both
applications. The Rust loop touches two 256-bit sets for each
instruction, consumes the newest values available in reverse
order and repeats until neither set changes.

[inferred] Move the entire fixed point into K. Compute the
graph and per-instruction uses and definitions in the engine.
Pass those as flat arrays to one allocation-free function with
two disjoint editable word slices. Keep checked indexing even
on malformed graph input. Preserve duplicate successors,
backward and self edges, the order of updates and removal of
the exception register before union. A definition masks the
normal contribution only. Avoid a separate copy of the graph
or the live sets simply to call K. Charge any representation
change to the integrated experiment.

[inferred] Try ordinary K first, then an inline register block
for the common case. Keep the two new sets and a difference
mask in registers. A five-view block could read the successor,
definitions, uses and both old sets, do BIC and ORR, then
compare with EOR and ORR. A zero OR of XORs means equality,
including differences confined to bit 255. Return the four
new vectors and one difference vector by naming ten D lanes.
This needs vector exclusive OR and more than eight named
fields. Alternatives are two half blocks, a separate comparison
in K, or leaving all comparisons to Clang. Exact-result stores
force materialization. Avoid exposing a new writable pointer
or assuming that read-only views of the same array are disjoint.

[inferred] Compare the original Rust pass, equivalent Rust
over the same data, K on that data and a Rust self-pair.
Check intermediate passes and termination, not just the last
generated C. Separate the cost of graph construction, traversal,
full analysis and emission. Record stack and allocation changes,
compiler time and disk. Keep the word proof local. No induction
for the traversal follows from a proof about one transfer.
Measure before adding branch syntax or a new calling convention.

## Traversal review

[observed] [Astra](reviews/0046-walkstudy60.astra.md),
[Neon](reviews/0046-walkstudy60.neon.md) and
[Fable](reviews/0046-walkstudy60.fable.md) challenged the
ten-field proposal. All wanted a flat Rust comparison.
Astra observed that after visiting a row, incoming equals
uses OR after. On later visits, changes to incoming alone
cannot require another pass. Neon suggested unconditional
writes and a sticky difference. Fable proposed carrying
incoming through a fallthrough in ordinary K. The first
portable prototype compiled with `certify no_alloc` and
5 of 15 checks discharged. Ten checks remained in C.

[inferred] Drop both the ten-field extension and the split
blocks. Try an [EOR](0046.036-vector-exclusive-or.rfc.md)
block with six output fields, using Astra's invariant.
Compare with [ordinary K and a carried row](0046.037-reverse-traversal.rfc.md).
Inspect instructions after linking. Validate graph indices
before mutation. Keep ordinary dynamic checks wherever a
proof is missing. Consider reusable evidence for immutable
index columns if a live guard remains. The earlier census
does not tell us which successors are fallthroughs or the
branch misprediction rate.

## Traversal assessment

[observed] [Vector EOR](0046.036-vector-exclusive-or.rfc.md#assessment)
now has independent decoding and projection evidence. In the
[whole traversal](0046.037-reverse-traversal.rfc.md#measurements)
an exact eight-instruction block made its matched solver
35–38% slower. Carrying the preceding row in ordinary K
saved 25–28% against plain K. Safe Rust gained more from
the same idea. The K result still took 12–13% longer than
the tuned Rust liveness implementation.

[inferred] Keep exact instruction selection available and
leave this loop portable. The next useful degree of control
is the ability to retain a checked vector value across
iterations. Test that alongside reusable bounds on immutable
rows. Measure the complete caller and preserve a checked
fallback for paths outside the proof.

## Bringing values into vector registers

[observed] At cae9942e the [block parser](../crates/laser-syntax/src/compact/machine.rs)
allows each u64 output in X or either D lane of a complete
vector. Inputs still arrive in X or via a view. An author
who has just produced two full vectors cannot feed them
directly to the next block. The [bridge](../crates/laser-emit-c/src/machine.rs)
unpacks lanes into a copy record. The [proof](../lean/LaserCheck/LaserCheck/MachineResult.lean)
starts each vector empty. [Ibex3](0046.037-reverse-traversal.rfc.md#measurements)
has 14,287 fallthrough visits among 17,306. This counts
visits eligible for reuse, not adjacent runs.

[inferred] Try naming both lanes of each input vector with
ordinary u64 parameters. Keep the portable signature. Four
parameters could carry the previous incoming row, two more
could borrow definitions and uses. Bind the next incoming
row to those same vector registers, returning the reduced
row separately. Leaving the difference calculation outside
the block preserves the current result limit. A small
executable loop can isolate this control from graph checks.

[inferred] This would control both ends of an instruction
sequence. Clang can still move values on a loop back edge.
Inspect the linked path. Compare scalar carry, portable
execution of the same helper, checked vector carry and
compact optimized Rust. Separate physical placement, proof
of the arithmetic and observed persistence. Alternatives
include authoring the entire counted loop, using a new
vector type, or leaving register choice to Clang. A useful
trial must expose extra loads, packing, spills and guards.
Keep the lifecycle of any live value inside ordinary K.

## Carry review

[observed] [Astra](reviews/0046-carrystudy61.astra.md)
and [Fable](reviews/0046-carrystudy61.fable.md) asked for
run lengths. Replaying the unchanged 3b2d0647 Rust loop
with counters on consecutive eligible visits gives 974
runs on mini-react-runtime and 710 on sloppy-react-dashboard.
Median lengths were 3 and 4, longest 133 and 130. There
were 6,838 and 5,765 transitions inside runs. A temporary
Clang 22 prototype of an unbranched body with two tied
vector arguments and two output vectors emitted two paired
stores and no moves around its back edge at -O3.

[observed] [Neon](reviews/0046-carrystudy61.neon.md)
and Fable question whether Clang can preserve vector values
given scalar K parameters, a merge and scalar differences.
Astra and Neon identified reuse at handlers and joins and
asked for the compact Rust control. All three distinguish
the arithmetic result from linked placement.

[inferred] Test [paired inputs](0046.038-vector-arguments.rfc.md)
and [carry](0046.039-register-carry.rfc.md). Compare a
continuous typed vector in a small native control. Keep
the interface portable for now. If decomposition loses
persistence, pursue a compiler representation that keeps
both words together and then an authored loop region.
General bounds reuse needs independent evidence tied to
the immutable graph and lengths. No assertion on a hot
path can justify removing a safety check.

## From selected blocks to complete functions

[observed] [The maximum control audit](0046.040-maximum-control.research.md)
compares the current mechanisms with an author-controlled
native implementation from entry through exit. It links the
reviewed proposals by capability and records their dependencies.

[observed] [Indexed reads](0046.043-indexed-reverse.rfc.md)
exposed the boundary left around a wider region. The next
[programmable subset](0046.044-programmable-machine-regions.rfc.md)
and [Alien research](0046.045-alien.research.md) address
typed control flow, loan evidence and verification across
that boundary.
