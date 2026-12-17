# LLP 0047 — Where should the compiler find a fast implementation?

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Ibex3
**Author:** Codex
**Date:** 2026-12-16
**Related:** [Maximum control](0046.040-maximum-control.research.md), [Machine regions](0046.044-programmable-machine-regions.rfc.md), [Whole solver](0046.044.000-whole-solver.rfc.md), [Validated indices](0046.044.001-validated-indices.rfc.md)

## Question

[confirmed] Charlie Cheever, 2026-12-16, asks for ten competing
approaches to rethinking Laser K's compiler. Can an agent control a
whole subsystem down to the instructions without forcing a K author
to maintain two programs or learn an optimizer? Keep the ordinary
language readable and preserve ownership, verification, fast builds
and an executable specification. Prefer evidence from actual programs.

[inferred] Separate three choices. Who discovers the implementation?
Where do the facts that justify it come from? What must the compiler
check before a caller can use it? The answers may differ by function.
A useful alternative can change one answer dramatically. Count only
ideas with distinct, independently testable predictions.

## Evidence that changes the question

[observed] In [Ibex3 liveness](0046.044.000-whole-solver.rfc.md#assessment)
one fixed Arm64 solver saves 20–23% against unsplit K. A safe Rust
implementation of the schedule comes within 0.3–4% on the solver.
Two intervals include a tie. With preparation and conversion the hand
version saves 24–25% over the original Rust rebuild, yet costs 2–4%
more than compact Rust and 4–5% more than prepared Rust. A fast leaf
can hide wasted work on both sides of a call. This is evidence about
these implementations on this machine. It establishes no language ceiling.

[observed] [K](../examples/ibex3/bytecode/carry.lsrk) already states
checks on the graph. The [179-word implementation](../examples/ibex3/bytecode/solver.lsrm)
checks it again. [Bound discovery](0046.044.001-validated-indices.rfc.md)
can describe conditional spans for 17 solver accesses and 11 in three
other routines. It leaves semantics, native selection and proof open.
A solver query now costs about 12 ms against 9 ms before discovery.

[observed] Moving the decrement between the index comparison and its
branch, preserving carry and branching on the new count, changes just
three words. LLVM agrees on both encodings. Both schedules match all
521 replay results. Before the [field experiment](0047.001-checked-edits.rfc.md#field-results)
the second lost the inferred bound at byte 588.
Setting flags on the moved decrement instead changes the result on
the third input. The legal and illegal edits are almost identical.
Sampling alone cannot distinguish every such pair.

[inferred] Treat the source of evidence as a design variable.
For example, carry a fact about a completed traversal along a stable
immutable loan, through a transformation and down to a particular
load. Alternatively let an agent replace any region and establish its
behavior directly against a few explicit entry and exit conditions.
A third option is to change the algorithm, representation or boundary
enough that the expensive fact is never needed. Test simpler
alternatives too, including retaining the existing compiler.

## Common trial

[inferred] Start with the small scheduling counterexample, then try
the costliest repeated work in integrated liveness. Include all paths
through validation, fixed-point iteration and result conversion.
Distinguish a public call on arbitrary storage from a private call
after successful construction. Preserve malformed input, exception and
self edges, exhaustion, partial output, edit order, failure before
writes and scratch initialization. Check the first and subsequent
iterations separately. Never infer a universal premise from traces.

[inferred] Compare the strongest alternatives at equal boundaries.
Use the two pinned applications, the independent small bit oracle,
replay, linked code where available and interventions that must fail.
Record work, storage, native end-to-end time, checking cost and the
cost to change one's mind. Test one transfer outside the motivating
routine. Give optimized equivalent Rust the same improvements.
Keep shipping Rust and prepared Rust visible. Separate a diagnostic
ceiling experiment from an implementation with equal guarantees.

[inferred] Prefer approaches which let programmers choose a new
algorithm without adding a compiler case. Penalize extra trusted code,
forgotten failure behavior, proof rebuilds and duplicate sources.
Track an idea's feasibility separately from the speed of its first
schedule. No production change without ownership and correctness
checks and parity on each primary workload with uncertainty and
memory recorded. Ordinary builds must remain possible without
agent search. Keep Rust in place throughout these trials.

## Which computation must survive?

[observed] In a [first discussion with Astra](reviews/0046-architecture69.astra.md)
and [Fable](reviews/0046-architecture69.fable.md) both advocated
retaining the correspondence to K as the implementation changes.
[Neon](reviews/0046-architecture69.neon.md) preferred independent
implementation and proof. All three identified the opportunity to
move checks and storage decisions across the caller boundary.
The timings above do not isolate the cause of the remaining gap.

[inferred] Change the starting question. Which computation must
survive, which facts justify removing the rest, and who checks
that the resulting program still has K's meaning? A faster version
of a redundant traversal is a poor benchmark for this question.
Give algorithmic simplification the same chance as precise control
of the instructions that remain. Safe Rust can also use private
construction and a better algorithm. Neither a Rust limitation nor
a K advantage follows from the current measurements.

[inferred] Keep ordinary K and the existing C path. Explore a
second artifact that states an agent's decisions on work, storage
and instructions. The portable definition determines the result,
observable edits and failure behavior. An agent can derive a
schedule through edits or replace a region independently. In both
cases the obligation belongs to the same source boundary and to
the actual implementation. A proposed optimization can be useful
before the toolchain can establish all these connections. Record
the gaps. The trusted part should eventually be small enough to
check the result without repeating the search.

## Ten experiments

[observed] [Astra](reviews/0047-directions70.astra.md),
[Fable](reviews/0047-directions70.fable.md) and
[Neon](reviews/0047-directions70.neon.md) each proposed seven
experiments independently. Both Astra and Fable prioritized
skipping a confirming sweep. Neon prioritized construction
and vector lowering. All challenged the Rust baseline.

[inferred] Start with saved work, then test whether a local
proof survives rescheduling. Separate construction from a
change in the stopping rule. Compare specialization of data,
control, storage and cost. Test two alternatives to a large
trusted backend. Keep a dispatch portfolio for later if we find
several winners. Defer more automatic discovery until we
know what a checked implementation actually needs.

- [0047.000 — Omit a sweep whose effect is known](0047.000-stable-pass.rfc.md)
- [0047.001 — Check a replacement locally](0047.001-checked-edits.rfc.md)
- [0047.002 — Let construction discharge validation](0047.002-constructed-inputs.rfc.md)
- [0047.003 — Compute only the stopping predicate](0047.003-predicate.rfc.md)
- [0047.004 — Specialize to the bits the program can create](0047.004-effective-width.rfc.md)
- [0047.005 — Compile a plan per immutable input](0047.005-staged-runs.rfc.md)
- [0047.006 — Choose storage backwards from the consumer](0047.006-destination.rfc.md)
- [0047.007 — Precompute a pass budget](0047.007-static-cost.rfc.md)
- [0047.008 — Verify one bit and lift the result](0047.008-bit-lifting.rfc.md)
- [0047.009 — Give Clang the vector operations and retain the K contract](0047.009-vector-backend.rfc.md)

## Review resolution

[observed] [Astra](reviews/0047-review70.astra.md),
[Fable](reviews/0047-review70.fable.md) and
[Neon](reviews/0047-review70.neon.md) reviewed every proposal.
Astra prioritized schedule checking and pass elimination.
Neon wanted a boundary audit before changing algorithms.
Fable prioritized eliminating passes and measuring conversion.
The individual revisions record changes prompted by these reviews.

[inferred] Run the snapshot and local schedule tests first. Keep
the source trials separate from the compiler trials. Test the
disputed ideas with small controls first. A speedup available in
both languages is evidence for changing the algorithm. A proof
that survives a different schedule is evidence for changing the
relationship between author, optimizer and compiler. Keep unsafe
unchecked indexing outside these trials. The Rust controls retain
bounds checks. This leaves the ceiling from removing them open.

## What was built

[observed] [Reproduction and comparison key](../examples/ibex3/bytecode/README.md#comparing-compiler-architectures).
The [experiment](../examples/ibex3/bytecode/alternatives.py)
uses the existing frontend, ownership checks, Lean checker and
C backend. It derives twelve K sources from one [file](../examples/ibex3/bytecode/carry.lsrk)
by checked text substitutions for this experiment. The compiler
does not yet understand the substitutions as transformations.
It can still compile and check each resulting K program.
The ordinary solver uses the scalar expansion of the portable
row step and four change accumulators. Release compilation
produces no native fuel debit. Pilot calls and loop iterations
do consume fuel.

[observed] The [Rust comparison](../examples/ibex3/bytecode/alternatives.rs)
rebuilds liveness in a temporary copy of Ibex3 `3b2d0647`.
The shipping algorithm, compact implementation, previously
prepared Rust, uniform checked schedule and newly specialized
safe Rust are different controls. Rust builds use `broad`,
fat LTO and one codegen unit. No timed build captures traces.
Both the generated C and explicit vector C cross a native call
boundary. Rust can inline within the Rust program. Memory
measurements use a separate counting allocator. Its default
reallocation can count two live buffers. Row timing includes
reset unless explicitly marked. Its memory figures exclude
the already allocated state. All integrated measurements include
construction, initialized scratch, conversion and destruction.

[observed] For the private combined trial both sides construct
the same graph. At construction they accumulate three facts.
All normal reads are strictly forward and there are no handlers,
a use needs more than 64 bits, and some use is present.
These are three Booleans, each independently true or false.
The caller creates two fresh zeroed columns. It immediately
calls the private solver and consumes the columns on success.
It checks pass count, output arrays and PC map outside timing.
The comparison retains bounds checks in both languages.

[observed] [Astra](reviews/0047-trialcode70.astra.md) and
[Neon](reviews/0047-trialcode70.neon.md) found an extra traversal
in the initial Rust control, inadequate high-word mutations,
misleading side labels on allocations and gaps in the scheduling
check. The final trial classifies during validation, uses a
dedicated one-word loop and derives wide Rust from the scheduled
control. It exercises the remaining checks of partially specialized
entries, populates the handler's actual high word and rejects
a missing mask. It records left and right roles, prices reset
and moves the Rust functions as well as the K archives. The
local schedule experiment checks entries to the interior and
rejects an observable change on the invalid exit.

[observed] The [Lean model](../examples/ibex3/bytecode/Alternatives.lean)
checks projected transitions for both original and changed
instruction sequences. It proves a sufficient condition for
a sweep to leave both columns unchanged. It also proves
projection and zero closure for an arbitrary word width.
These proofs have different premises. Neither the mapping
of the entire K solver to the graph nor the caller's provision
of the three facts has been mechanically verified. The private
experiments demonstrate what an author can express when
trusted to supply those facts. No machine region is selectable.

## Measurements

[observed] Apple M5 Ultra. The [raw pairs](../examples/ibex3/bytecode/alternatives.csv)
cover the Mini React runtime and Sloppy React Dashboard.
A second link reverses the native archives and reorders hot
Rust functions with an order file. The driver checks that
addresses change for both integrated consumers, preparation
and the ordinary and specialized K implementations. Use 15
fresh processes per placement, alternating placements first.
Within a process each comparison uses 12 paired batches with
six of each order, shuffled from the process number. Each
batch repeats the solver 12 times or integrated liveness twice.
Time is ns per repetition. Report the median of the process
medians of paired right/left ratios. The intervals are 95%
percentile bootstrap intervals from 10,000 resamples of
processes with seed 47. They do not sample different machines
or account for selecting among many candidates.

[observed] The [allocation run](../examples/ibex3/bytecode/alternatives.memory)
tracks allocator requests and peak live heap bytes over the
starting level, excluding the input functions. It does not
measure resident memory or stack. Both fused variants used
98,400 peak bytes with 982 allocation events on Mini React
and 765 on Dashboard. The rebuilt original used 120,560 peak
bytes with 1,175 and 904 events respectively. The fact word
uses one u32 and no separate heap object.

[observed] The first exploratory matched control visited
the graph twice in Rust and passed through a generic staged
loop. Preliminary K leads against that control are superseded.
After the review changes, the first comparison with a tuned
private Rust loop took 1.1–1.7% longer in K across four cells.
The repeat below includes an additional specialized traversal
for strictly forward graphs with one active word. That traversal
can use the constructor's nonempty-use flag to predict whether
the logical result is one pass or two. It must still fill both
columns on a one-pass limit with nonzero uses.

[observed] Integrated liveness time with the same two applications.
Each cell gives a ratio and interval. The right side is private K
with construction facts except for the identical-K noise control.
A value under one favors the right side.

| Left side | Mini React | Mini React reordered | Dashboard | Dashboard reordered |
| --- | --- | --- | --- | --- |
| Ordinary K | 0.886 [0.868, 0.891] | 0.891 [0.879, 0.896] | 0.890 [0.876, 0.900] | 0.892 [0.884, 0.896] |
| Rust with identical facts | 1.023 [1.019, 1.024] | 1.022 [1.020, 1.023] | 1.023 [1.022, 1.024] | 1.024 [1.023, 1.026] |
| Previous prepared Rust | 0.984 [0.975, 0.997] | 0.984 [0.975, 0.990] | 0.989 [0.967, 0.997] | 0.990 [0.977, 1.001] |
| Compact Rust | 0.965 [0.953, 0.974] | 0.967 [0.958, 0.974] | 0.975 [0.956, 0.980] | 0.969 [0.951, 0.975] |
| Original Rust rebuild | 0.708 [0.701, 0.717] | 0.719 [0.714, 0.720] | 0.722 [0.713, 0.724] | 0.719 [0.711, 0.725] |
| K against itself | 1.000 [0.997, 1.003] | 0.999 [0.998, 1.002] | 1.001 [0.997, 1.006] | 1.001 [0.999, 1.002] |

[observed] The final combined solver used 10.8–11.4% less
integrated time than ordinary K. Against the strongest matched
Rust control K took 2.2–2.4% longer. The change in magnitude
between builds exceeds the uncertainty estimated within some
single builds. The direction persisted. A separate one-sweep
specialization changed K time by −0.5% to +0.3%. It still took
1.7–2.2% longer than the corresponding Rust specialization.

[observed] In this warm run the release CLI reported 62.84 ms
for ordinary K, 67.48 ms for both public optimizations and
65.65 ms for the private specialization. It reported 61, 77 and
73 checks elided and 27, 34 and 35 emitted respectively.
Corresponding archive sizes were 2,328, 2,768 and 2,376 bytes.
These are single observations with local caches. The extra
one-sweep version measured 194.97 ms and 2,544 bytes on first
build. No cold or incremental compiler speed comparison follows.

## Decision

[inferred] **Keep** the static pass shortcut, effective width
specialization, local schedule checks and projection lemmas as
experiments. **Revise** the construction interface. **Withdraw**
the standalone first-pass reduction, per-call run plan, new
destination mechanism for this conversion, native fuel shortcut
and separate vector backend for this recurrence. Retain the
negative controls in the reproducible experiment. Production
continues to use Rust.

[inferred] The most useful compiler change would let the author
state the computation once and an agent separately describe
how to do less work. Start from K's typed operations. Retain
the identity of a particular immutable input, its checked
properties, the version of each edited destination and the
conditions under which a value becomes observable. Derive a
private schedule from those facts. Check the correspondence
at each replacement. Preserve a direct route for an agent to
supply a different implementation and discharge the same
obligations at shared entries and exits. Independent range
discovery can audit the result. It need not reconstruct every
property from the final instruction order.

[inferred] The next discriminating implementation proposed here was one
constructor-to-use connection. Let a checked traversal establish
a property of an immutable view. Instantiate it at a later
reload in two legal schedules. Require a stale edit or a wrong
view to invalidate the evidence. Check the same rule on swaps
or chain without adding solver knowledge. Keep ordinary builds
independent of the search. Only after this works compare guard
removal and the linked implementation with the same integrated
Rust controls. An unchecked Rust ceiling, whole-solver machine
proof, matched instrumentation, full application timings and
a second architecture remain open.

## Follow-up on the constructor-to-use connection

[observed] [The first connection](0047.001-checked-edits.rfc.md#field-results)
now survives both instruction orders. The independent swaps
example needs no new compiler case. A branch can retain its
flags after losing the value that was compared. Tracking
these separately allowed useful rescheduling. Stronger
checking exposed ambiguities that replay of correct results
alone could miss, including a change in which lane produced
a still-valid address.

[inferred] Keep this route open for authors. One missing link
in the solver is now quite specific. The row traversal must
supply the aligned position of each edge reload. Prove that
invariant across the first entry and the back edge before
attempting to remove any check. A linked implementation must
still discharge the other premises and be measured end to end.

[observed] [The interval experiment](0047.001-checked-edits.rfc.md#interval-results)
now derives the position from the row walk in the projected
execution, including repeated visits and empty ranges.
The same checker works for a forward reduction. Checking
a particular access and checking coverage to the last item
have different witnesses. Neither establishes whole-program
equivalence. This step changed no benchmarked code.

## From the experiments to a complete loop

[observed] The [nested loop trial](0046.044.003-loop-induction.rfc.md#results)
now tests an unchanged 193-word Arm64 solver against the portable
function and the safe Rust control's captured answers. A caller
written in K uses a property of the graph to tighten the allowed
number of passes. This brings all 521 calls within the default
static budget. It changes neither the guarded instruction count
nor the timing comparison above. The test runs the caller and
the authored body separately.

[inferred] This separates two uses of a fact established while
building an input. It can remove work, as in the measured source
specialization, or justify the amount of work an implementation
might do. A useful compiler interface would allow both to share
the same evidence about the same immutable graph. The proof still
has to follow that evidence from construction to the linked code.

## Composing the two approaches

[observed] The [caller experiment](0046.044.004-machine-callers.rfc.md#measurements)
connects K and the unchanged solver in one test. Removing a
scan for 109 of the 113 functions reduced integrated liveness
time by 3.3–3.6% relative to scanning every graph. Even with
that change the specialized Rust control took less time.

[inferred] The next useful comparison combines instruction
control with what the constructor knows. Keep the source
specialization as a control and vary the handoff and the
available facts separately. Differences across independent
builds do not rank the two K approaches reliably.

## Which calls actually share the work?

[observed] [Checking a graph once in K](0046.040.002.000-validated-calls.rfc.md#decision)
saved about 3% integrated against checking it twice. Moving
the check out of the machine solver cost almost 2% against
the earlier version that already checked it once. A
[borrowed Rust view](0046.040.002.001-borrowed-host-views.rfc.md#decision)
can now carry the result across portable K calls.
Replaying the Rust solver's pass prefixes saved 12.4–13.6%
against revalidating for each call. The ordinary application
uses the graph once. Its saving was 0.3–0.5%. An explicit
inlining request saved more there. Even together they left
a 4.0–4.3% gap to a similarly validating Rust implementation.

[inferred] Follow the graph back to its producer. Can the
same code that fills the final row show that its edge
intervals cover the buffer? The compiler needs to preserve
that fact when the writer gives up its edit and a reader
takes the exact slice. Compare the cost of constructing and
consuming the result once. Keep the repeated benchmark as a
separate test of a real second use.

[observed] The [writer experiment](0046.040.002.002-checked-construction.rfc.md#decision)
now carries this property from the producer to the consumer
without scanning finished storage. It saves 1.4–3.2%
integrated relative to scanning. With both solvers consuming
the same producer's results, K takes 3.3–3.7% more time.
The writer's scalar state also handles sorted intervals.
Compiled use of the invariant at individual machine accesses
remains a separate obligation.

[observed] [Named tail proofs](0046.040.002.003-tail-extents.rfc.md#decision)
let ordinary K consume more of the existing row evidence.
On unchanged source with the same explicit placement request,
the solver took 1.8–4.5% less time and integrated liveness
0.4–1.5% less. K still took 2.1–2.4% longer than Rust with
the same checked writer. Adding [two explicit preconditions](0046.010.000-inline-preconditions.rfc.md#decision)
proved more accesses but led to a larger linked solver and a
6.3–8.2% increase in solver time relative to inference alone.

[inferred] Count facts, removed work and elapsed time separately.
A useful compiler can verify an author's choice without
assuming it is a good schedule. The private specialization
in this research and the checked writer still make different
assumptions. Their relative costs do not measure the price
of verification alone.

[observed] [Optional field loads](0046.044.006-entry-fields.rfc.md#decision)
now use a property of actual rows across register reuse and
sentinel branches in an exact test link. The check still
reads the rows again. Removing eight instructions saved
about 2% of the traced body steps across 749 cases. With
the independent scan included, integrated liveness on the
two applications became 1.7–1.9% slower. The next comparison
needs one validation across both K and the authored loop.

[observed] [Carrying validation to the call](0046.044.007-reuse-fields.rfc.md#decision)
has removed that additional traversal. On the two applications
most of the time penalty disappeared. Relative to the original
single validation, shortening the loop and sharing the walk
still took 0.3–0.4% more integrated time. A test on a long
synthetic dependency took 12.9–13.0% less time than similarly
validating Rust. The three-pass control lost to Rust. The
current mechanism checks one immutable table at a time.
