# LLP 0044 — Performance control with evidence

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Language, Verification, Exact3, Interop, Sunfish
**Author:** Codex
**Date:** 2026-12-15
**Related:** LLP 0000.000, LLP 0034, LLP 0035, LLP 0041, LLP 0043

## Question

[confirmed] On 2026-12-15 Charlie Cheever asked for an engineering
program for readable K with expert control over memory and hot code.
The [performance priorities](0000.000-fire-goals.principles.md#performance-priorities-for-k)
already call for fast ordinary code and control where it matters.

[inferred] Can a developer start with the portable implementation,
see the cost of a function including its callers, change one storage
or instruction choice and establish precisely what still holds?
Keep one source interface, tests and specification for the alternatives.
Measure time to an answer after an edit as well as elapsed execution
time. Treat the examples in the request as hypotheses. The proposed
certificates and inspection output are not existing guarantees.

## Reproduction on 6669d8f

[observed] All paths below are relative to the compiler checkout.
Run the release CLI once per row. For game math use the sources on
port/exact3 at 57ddbe47c.

| Probe | Result | Limit |
| --- | --- | --- |
| query effects examples/fixed_queue.lsrk drain --json | K_NO_ALLOC in portable K. No possible release or unknown provider reported. | The implementation in [effects.rs](../crates/laser-cli/src/effects.rs) follows local calls and imports with an allocation bound. The scanner in [contracts.rs](../crates/laser-verify/src/contracts.rs) distinguishes release and hidden cleanup. An explanatory query is separate from a successful build. |
| Substitute u8 for the queue element and inputs in the same example | The private helper is refused at line 1. | [Fixed storage](../crates/laser-syntax/src/compact/fixed.rs) expands a lexical edit loan into a u32 slice, a private count and checked helpers. A bounded growable arena may still allocate. |
| query layout examples/exact3/game/math/types.lsrk GMV2 --json | Eight bytes aligned to four, x at zero and y at four. | No target or revision appears. Passing --target=wasm32 or native64 to query is refused. |
| Define Shape with one u32 field and a separate function returning missing() | check reports LSR0102. query layout still prints four bytes and exits successfully. | [The layout branch](../crates/laser-cli/src/verify_cmd.rs) checks dependency errors and can still answer from an invalid entry. |
| Inspect the [Wasm emitter](../crates/laser-emit-c/src/wasm.rs) | The configured stack and a frame check constrain compilation. | A frame limit does not bound a chain of calls, recursion or the native stack. Local arrays can be optimized away. |

[observed] The [alternative parser](../crates/laser-syntax/src/compact/assembly.rs)
accepts one to six same-width scalar inputs, u32 or u64 results and
one to twelve instructions. The CLI keeps portable, checked native
and selected native modes distinct. The [builtin list](../crates/laser-ir/src/builtins.rs)
contains vector operations including two mask widths. The
[extent experiment](0034.012-native-evidence.research.md#evidence-from-k)
matched 40 linked Arm64 bytes to ten modeled words.
[Instruction checks](0034.012.001-instruction-checks.rfc.md#what-a-decoder-can-add)
identify a missing store address and return semantics. Byte identity,
finite agreement, and a proof about an abstract machine have distinct
meanings. None proves general equivalence of optimized K.

## Which cost

[observed] In the [packed ring trial](0035-exact3-release-port.research.md#packed-release-ring)
the retained queue backing after drain fell from 524,288 to 2,096
bytes. In 21 paired rounds the ordinary ring took 23.0% less time
on repeated edges and 18.8% more on burst than shipping Rust. The
paged ring took 26.4% more on burst. Both lost to equivalent
contiguous Rust on edges, mixed and burst. The
[follow-up](0035-exact3-release-port.research.md#packed-ring-review-and-limits)
found 135,056 retained bytes with payloads against 134,340 in
shipping Rust and a directory copy of up to 524,288 bytes in a
larger run. In [a later graph](0035-exact3-release-port.research.md#cost-of-owning-the-counts)
the ordinary burst gap reached 35.8%. Keep the graphs separate.

[inferred] A caller choosing a representation needs to know peak
and idle bytes, movement of metadata and payloads, allocation and
release counts including failure, and latency at growth boundaries.
An input scanned in place, a per-frame scratch buffer and a queue
whose entries survive the frame are three different problems. Start
with the real need for placement. Do not infer a custom allocator
interface from the queue results alone.

## Investments to test

[inferred] In order of priority, investigate the following.

1. **Trustworthy answers.** Reuse existing effects, checks, layout
   and source locations. Report the target, compilation stage,
   source revision, assumptions, unavailable facts and one downstream
   reason for a refusal. An invalid graph must not look like success.
   Separate absence of acquisitions from absence of release, including
   cleanup. Compare existing certificates with observed runtime calls.
2. **Storage.** Make caller-owned space useful to another real
   workload. Measure full, empty, refill and refusal. Test an explicit
   fixed buffer before general allocators, relocation policies or
   new layout syntax. Examine holes and alignment against emitted C.
   Distinguish stack frame, transitive stack and scratch usage.
   Never certify a numerical bound from the sum of local sizes.
3. **Inspect generated work.** Connect one hot function to an actual
   compiler product. Distinguish source copies, generated operations
   and surviving traffic. Preserve unknown when counts for spills,
   vectorization, removed checks or effects lack evidence. Measure
   cold and warm cost of answering. Keep inspection opt-in.
4. **Optimize selectively.** Compare a portable routine with one
   existing intrinsic or scalar alternative. Include an independent
   Rust answer and an intentionally wrong variant. Consider additional
   SIMD and target-specific operations only for demonstrated gaps.
   Retain portable fallback, defined failure and visible assumptions.
5. **Longer term.** Test the need for register constraints, exact
   encodings and specialized native lowering only after evidence of
   an unresolved gap and a way to check results. Keep the existing
   C and Clang path. No new general backend or claim of arbitrary
   instruction verification.

## Evidence for a chosen implementation

[inferred] For the [control K aims to give authors](0000.000-fire-goals.principles.md#what-an-exact-request-means),
answer four questions independently. Different checks can disagree.

| Question | Evidence | Example that would disprove the claim |
| --- | --- | --- |
| Can it run here? | Target features, initialized inputs, owned or borrowed ranges and stack or scratch requirements | An aligned load on a displaced view |
| Does it behave the same? | Compare results, errors, first failure and visible writes against portable K and an independent implementation. Record the exact domain of any proof. | The right status with an output modified on failure |
| Did the requested code run? | Check the linked bytes, call site and executed path separately. Include any adapter, copies, spills or calls outside the chosen region in the cost. | Correct bytes in a function the application never calls |
| Is it worth using? | Measure the whole caller, including preparation and cleanup, against the best ordinary alternative. Include author, compilation, proof and disk costs. | A faster loop offset by moving data into a new layout |

[inferred] Keep any unchecked assumptions visible with the result.
A source query describes a request. A linked match establishes bytes.
A mathematical proof establishes its stated proposition under its
model. Report which links between these results still rely on trust.
The [direct-control trials](0046-direct-control.research.md#decision-rule)
exercise these distinctions.

## Decision standard

[inferred] Each experiment needs a workload, an independent check
that catches a wrong answer, the smallest change, a withdrawal
condition and the remaining trusted code. For performance include
strictly equivalent Rust and shipping Rust where they differ, build
flags, call boundaries, memory costs, paired intervals and integrated
behavior. Include first failure, loans and post-success state. Require
a fresh comparison after a changed dependency and on clean builds.
A faster microbenchmark cannot authorize production. Use
[LLP 0043](0043-simple-k-at-scale.research.md) for shared source
semantics and authoring work. Extend the existing [memory](0034.000-memory-regions.rfc.md),
[effects](0034.001-resource-effects.rfc.md), [layout](0034.005-layout-and-storage.rfc.md)
and [optimized implementation](0034.008-validated-optimizations.rfc.md)
experiments where their tests already discriminate.

## Review and revised scope

[observed] [Astra](reviews/0044-controls203.astra.md) asked for
a precise evidence boundary and a measured developer workflow.
[Neon](reviews/0044-controls203.neon.md) challenged attributing
the Rust gap to storage without inspecting the optimized result.
Fable's Anthropic plan reported a limit until December 19, 3 PM
Pacific. That seat stays open for this series without substitution.

[inferred] Focus the first cycle on rejected evidence, caller-owned
bytes and an opt-in view of compiler output. Use grid name validation
and game vector math as non-queue callers. Also exercise full and
refused writes in a bounded queue. Compare caller storage charged on
both sides, including clearing, segmentation and retained bytes.
Do not turn a growable operation into a refusing one for speed.
Compare optimized Rust free to choose its representation as well as
a matching implementation. Preserve cleanup, timing of checks and
return status. Measure one change at a time. Leave register controls,
broad specialization, and alternative backends for separate evidence.
Do not infer disjointness from an effect annotation.

[inferred] Aim for a median under two seconds for warm source
queries on each selected input. Include process startup. Measure
backend work separately, including compilation and any missing
tool. Record cold runs, source and dependency edits, output sizes
and memory. No successful result from an invalid graph or an
unidentified target. Require the upper 95% interval of paired
time ratios at or below one on each primary integrated workload
before proposing replacement, with ownership and correctness
intact. Keep a useful inspection feature independently of whether
the inspected routine wins. Distinguish IR estimates, verified site
decisions, observations from a particular object, and linked behavior
in human and machine-readable output.

## Brainstorm and choice

[observed] [Astra](reviews/0044-controls204.astra.md) and
[Neon](reviews/0044-controls204.neon.md) chose trustworthy queries
first, then observing the optimized product and a byte specialization.
Astra suggested the borrowed scan already identified in LLP 0043.006.
Neon proposed testing optimizer annotations against a manual control.

[inferred] Use the following trials. Keep source and backend reports
separate. Test optimizer ideas in isolation with actual edit and
alias rules. Never infer that failure-free arithmetic, a borrowing
rule or an allocation certificate permits an arbitrary C promise.

- [0044.000 — Trust layout and resource queries](0044.000-targeted-resource-queries.rfc.md)

- [0044.001 — Use a caller-owned byte cursor](0044.001-fixed-byte-storage.rfc.md)

- [0044.002 — Show the optimized compiler product](0044.002-native-object-inspection.rfc.md)

- [0044.003 — Check a local optimization independently](0044.003-local-optimization-controls.rfc.md)

## Sub-RFC review

[observed] [Astra](reviews/0044-controls205.astra.md) identified
provider changes, partial progress, relocations and fallback as
four ways to get plausible but misleading evidence. [Neon](reviews/0044-controls205.neon.md)
challenged the ABI inference, byte loop, role of Lean in object
inspection and cross-language boundaries.

[inferred] Revise all four. Preserve the prior IR layout query
with stronger attribution. Skip padding claims and never describe
it as emitted ABI evidence. A single all-or-nothing push would
change the first refusal, so use a matched prefix control. Include
symbols and relocations in inspection. Require the deliberately
wrong scalar path to be observably selected.

## Second sub-RFC review

[observed] [Astra](reviews/0044-controls206.astra.md) and
[Neon](reviews/0044-controls206.neon.md) supported the revised
query and object inspection trials. Astra identified a missing
initial count in the byte control. Neon requested a bulk comparator
and preferred checking the C boundary to expanding scalar assembly.

[inferred] Use the nonempty rule in 0044.001. Include the concrete
target selector and host platform alongside width. Use a fresh
listing destination. Include the strict rounding case in math.
Test an existing scalar example as a control for evidence labels,
without extending assembly. Compare a scalar and bulk reference
separately. No change to C alias semantics on this evidence.

## Decisions after implementation

[inferred] Keep 0044.000 with its target and graph labels. Rejecting
an invalid entry takes priority over returning a plausible layout.
Keep 0044.001 for caller-owned byte storage. The bulk Rust comparison
leaves a short-input gap. Keep 0044.002 as opt-in inspection of one
native object. Under 0044.003 keep finite comparisons with deliberately
wrong alternatives and withdraw new optimization hints. No claim of
measured parity on integrated Exact3.

[inferred] The next experiment should make ordinary record storage
and cross-module calls cheaper to author and inspect. Preserve one
portable definition, match actual callers, and count allocation,
retained memory, checked status and ownership along with time.
Defer general stack certificates, allocator interfaces, packing,
wider intrinsics, explicit registers and instruction encodings until
each has a concrete workload, a way to falsify a guarantee and a
measured advantage. Rust remains in production.

## Keeping a small checked call cheap across files

[observed] The [byte import experiment](0043.009-bundled-byte-function.rfc.md)
found 22.0 ns for two ASCII folds per byte across an ordinary
compiled module boundary on equal 17-byte names, compared with
13.3 ns locally and 2.7 ns for safe Rust eq_ignore_ascii_case.
Paired calls on a Key prefix hit also slowed. LLVM 22 ThinLTO on
the same emitted C brought both K versions to 13.4 ns for equal
names. This changed target flags and linker too. It left a large
gap against the Rust library. The early test linked ordinary Rust
objects so only K modules participated in link-time optimization.
A separate [numeric record study](0040.001.000-native-record-imports.rfc.md)
also found boundary costs. Laser already supports a
[single-file experiment](0035.002-native-boundary.rfc.md)
using --thin-lto and a fresh bundle. It rejects native graphs.

[inferred] Is it worth extending the existing flag to native K
graphs? Compare ordinary compilation with identical target settings,
a separate Rust caller and cross-language optimization where available.
Look for a design that preserves source visibility, ordinary
certificate gates, cache correctness and dependency identities.
Check retained calls and throughput on linked code. Code size and
build time could lose enough to make this a poor default. A cheaper
alternative might be keeping helpers local until the hot path uses
a better algorithm.

[observed] [Astra](reviews/0044-link211.astra.md) and
[Neon](reviews/0044-link211.neon.md) identified the confounding
linker and target changes. Both requested an integrated comparison
and a second workload. Astra suggested a simpler comparison loop.
Neon suggested compiling the emitted functions together. Fable's
plan limit left that seat open.

[inferred] Test [small module calls](0044.004-small-module-calls.rfc.md)
before spending more compiler complexity or committing to a new
output format for a large program.

## Portable numeric operations in Exact3

[observed] At port revision aa1a78cb3, request 24 reports missing
numeric operations in five lanes. On the aebab20-based compiler
with the byte import patch, the unchanged 24-fmod-wasm32 example
failed release Lean Wasm compilation on an undeclared
laser_f64_fmod. Pilot uses Rust remainder. The C emitter names
a runtime function defined only outside LASER_FREESTANDING.

[observed] canvas-painter/image.lsrk uses that operation twice
per repeated texture tap. canvas/vendor/libm/remainder.lsrk has
a separate bit-based remainder algorithm. It also chooses specific
NaN payloads. canvas/pixels.lsrk truncates by clearing low bits.
canvas-painter/types.lsrk rounds down using a saturating integer
conversion and a correction. That implementation changes negative
zero to positive zero. A helper with different zero behavior cannot
silently replace it. The report also requests unsigned conversion
to f32 and population count. The builtins table already provides
u32_to_f64, f64_to_f32 and fixed-width bit scans.

[inferred] Prioritize making the existing operation work on the
advertised target. Avoid a host math dependency and any loss of
precision from quotient rounding. Separate numerical equivalence,
bit equality and NaN policy. Compare direct intrinsics against
readable K helpers across Pilot, native and freestanding Wasm.
Do not give the proof engine unproved facts about floating point.

[observed] [Astra](reviews/0044-numeric214.astra.md) and
[Neon](reviews/0044-numeric214.neon.md) both prioritized the
freestanding failure and distinguished signed zero, NaN classification
and payloads. Fable remained unavailable.

[inferred] Separate [repairing the existing operation](0044.005-freestanding-remainder.rfc.md)
from [four additional operations](0044.006-portable-scalar-operations.rfc.md).
A direct conversion must earn its name against the existing exact
two-step u32 path. Retain ordinary fallback code when measurement
or semantics rule out a substitution.

## Visible copies in Wasm bit conversions

[observed] In the freestanding texture sample of LLP 0044.005
Clang 22 -S shows a stack frame and calls to memcpy for copying
between a local float and a local integer. The release build uses
-ffreestanding and supplies memory functions for linking. In a
scratch C copy, changing just four f32 and f64 conversion calls to
__builtin_memcpy preserved all 8,192 RGBA samples and reduced the
combined Wasm fixture from 9,697 bytes to 6,842. Width 16 repeat
sampling went from about 188 to 80 ns. These were separate runs.
A timing difference could include other process or toolchain effects.

[inferred] Let the existing compiler see the constant size at this
one boundary. Avoid blanket memory substitutions and preserve the
canonical NaN observation, exact source bits for the other direction,
ordinary host behavior, verification and fuel. Compare against the
existing binary with paired calls and inspect intermediate code.

[observed] [Astra](reviews/0044-bits216.astra.md) asked to test
payloads before canonicalization. [Neon](reviews/0044-bits216.neon.md)
asked for a guard with fallback and separate checks of verification
behavior. Fable remained unavailable.

[inferred] Limit [the trial](0044.007-wasm-float-copies.rfc.md)
to copies between local objects. Treat language changes, raw public
casts and saturation instruction selection as separate questions.

## What costs time on resume

[observed] The [grid trial](0043.014-fixed-record-fields.rfc.md#integrated-grid)
measured roughly 2.4 times Rust's time with one unit of credit
on each job step, against 1.24 times with a full budget. At
24c6f778e I counted job steps, generated Rust binding entries
and bytes requested via the Rust allocator in the split build
of the [same driver](https://github.com/ccheever/laser/blob/3b5476346/examples/exact3/layout/grid/lanes/oracle/joined.rs).
The driver builds 128 sixteen-item trees per run. Give Rust and
the mixed solver the same budget. Checksums and outer step counts
match. These counts use a separate diagnostic build. They exclude
C allocation, allocator rounding, resident memory and deallocation.

| Budget | Steps per tree | Mixed allocation requests | Rust requests | Mixed bytes | Rust bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| One | 357 | 277 | 226 | 656608 | 111736 |
| Maximum | 1 | 155 | 151 | 101884 | 96076 |

[observed] With one credit each tree creates 33 sizing sessions,
16 cell sessions, 16 hold sessions and one waterfall. The actual
one-slot size functions return 9680, 10768, 3248 and 6464 bytes
respectively. Together they request 550160 bytes per solve.
With full credit only a single sizing session remains. The
latter path calls gd_update_step 51 times. These are different
solver paths. Subtracting their times would confound the extra
work with the cost of resuming. Shortening the waterfall
picker alone already gave an inconclusive result in the
[port's trial](https://github.com/ccheever/laser/blob/3b5476346/examples/exact3/layout/grid/research.md#separate-buffer-experiment).

[observed] Each [arena](../crates/laser-emit-c/src/rt_h.rs)
carries its descriptor and 1024 inline bytes. The generated
[host constructor](../crates/laser-emit-c/src/owner.rs)
zero-initializes a temporary per arena, calls laser_arena_init
and assigns the result into an already zero-allocated slot.
The empty descriptor exposes no elements. The state constructor
and ready flag have separate roles. We need to measure which
stores survive optimization. At one credit the sizing adapter
also calls step and request_line 160 times each per solve.

[inferred] First isolate work the compiler can remove without
changing what a program can observe. Preserve exact allocation
refusal points, capacity, element lifetimes, ownership, calls,
all traps, layout and the control flow of the solver. Compare
the two K builds on the same one-credit jobs. Run cold, append,
resize and ordinary solve controls. Consider a different allocation
strategy separately if the current byte volume still dominates.

[observed] [Astra](reviews/0044-resume238.astra.md) and
[Fable](reviews/0044-resume238.fable.md) proposed direct
initialization before reconsidering zeroed allocation. Neon
was unavailable on the first packet and retry. The reviewers
flagged C spills missing from the byte counts, word padding
and the difference between source copies and realized writes.
With -O3, Clang 22.1.8 eliminated the temporary copies but
retained nine calls to bzero in sizing, ten in cells, three
in holds and six in waterfall. Each clears 1040 bytes in
sizing, including the entire 1024-byte inline payload.

[inferred] Test [direct construction](0044.008-owner-arena-construction.rfc.md)
alone. Isolate [session allocation](0044.009-owner-allocation.rfc.md)
as a second experiment. Preserve the Rust binding and its
existing allocator in the first. Rule out reuse of a spill
across lifetimes. It changes capacity and future refusals.
Defer batching across request_line until measuring the actual
queries and replies. An extra externally observable call or
changed refusal would need a separate interface proposal.

## Resume decision

[observed] [Resetting the inline payloads](0044.008-owner-arena-construction.rfc.md#decision)
reduced one-credit time by about 9% on the grid at 49a000de2.
The first implementation regressed repeated reuse by 38% in
isolation. The revision recovered that loss. The current
mixed solver still took about three times as long as Rust.
[Changing allocation](0044.009-owner-allocation.rfc.md#assessment)
helped unused sessions and moved work into creation.

[inferred] Keep the revised constructor and withdraw the
allocator change. Continue measuring calls per resumed step
and work repeated across credits. Preserve refusal points,
zeroed empty payloads and externally visible request order.
Rust remains the production solver.
