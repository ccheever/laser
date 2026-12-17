# LLP 0048 — What would make Laser K an A+ language?

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Pilot, Ibex3
**Author:** Codex
**Date:** 2026-12-16
**Related:** [Goals](0000.000-fire-goals.principles.md), [Maximum control](0046.040-maximum-control.research.md), [Compiler alternatives](0047-compiler-alternatives.research.md), [Portable survey](0046.047-portable-authoring.research.md)

## Test of the design

[confirmed] Charlie Cheever, 2026-12-16, asks how K can reach A
or A+, putting the language first. In particular, learn from
research on assembly and machine programming. Preserve the
[goals](0000.000-fire-goals.principles.md#laser-k-objectives)
including an author-controlled performance ceiling.

[inferred] My present grade is B+ for the language. This is a
personal assessment with no measured rank. It rewards ordinary code that says
which storage can change, small portable specifications and the
ability to name instructions directly. It penalizes the frequency
with which moving code into a helper changes what can be expressed
or checked. One good function is easier to write than a good
subsystem. An A would mean ordinary abstraction survives across
calls and modules. An A+ would add control over representation,
work and the final instructions wherever the author needs it.

[inferred] Give two authors independent tasks. The first writes
a checked portable subsystem. The second replaces a hot part,
chooses storage and scheduling, and supplies a new implementation.
A third person should be able to tell from the K program and the
checked artifact what they now depend on. Count edits outside the
chosen boundary, lost proofs, introduced copies, retained memory,
build costs, new trusted assumptions, and changes to failures.
Repeat with an unfamiliar algorithm using the frozen compiler.

## Why composition is the test

[observed] [Two implementations of a graph reader](0046.047.003-nominal-positions.rfc.md#assessment)
distinguish words and rows. Fusing validation and consumption
removed 45.1% of the typed reader's time. It remained 14.1%
slower than one-pass Rust in that test. The [integrated solver](0046.047-portable-authoring.research.md#ibex3-checks)
was 4.2–5.9% behind Rust with matched storage and 17.2–18.6%
behind specialized Rust. It beat the original rebuilt control.
Retained-width results still widen before the consumer. A fast
authored loop and a slow subsystem can coexist.

[observed] In the [two-helper reproducer](0046.047.004-record-arguments.rfc.md#evidence)
a guarded range loses all three proofs at 0ff2e803. A prototype
that represents the same parameters as fields in the proof
problem recovered all three. The unchanged typed reader still
loses the facts after its conversion function returns. The new
guarded reader gained three sites only when the code checked
the actual row number against the receiving column. The
translator from K to the proof problem is trusted.

[observed] At 0ff2e803, K's [operation parameters](0043.028.000-forwarding-operations.rfc.md#assessment)
can express private static dispatch with a concrete target. The
[implementation](https://github.com/ccheever/laser/blob/0ff2e80353454e7875c75ab9b08e8aab7ff7b353/crates/laser-ir/src/operations.rs) accepted a
copyable record as an input but required a fixed-width scalar
result for the operation. Reusable loaders that produce two
coordinates must split the interface or move the selection.
The [borrow study](0043.043.000-rooted-results.rfc.md#assessment)
found a helpful diagnostic and a shorter caller, but did not
implement a returned loan. Passing a start and count still leaves
the caller responsible for selecting the right base.

[observed] [Machine review](0046.046-machine-authoring.research.md)
found that authors could request exact instruction order and
test register liveness at labels. The shared writer is still
a private experiment. Separately checked methods do not give
the author an internal calling convention. [Existing strict
selection](0046.040.000-implementation-selection.rfc.md)
does not yet cover arbitrary linked regions. A test replay can
pass when full selection remains unavailable.

## Research reading

[observed] This is a targeted reading of primary papers, with
a proposed K experiment after each finding. The models differ
from K. None supplies a correctness proof for our implementation.

### Calls in authored machine code

[observed] [Stack-Based Typed Assembly Language](https://www.cs.cornell.edu/talc/papers/stal-tic.pdf)
describes code with type requirements on the incoming register
file and an abstract portion of the stack. Stack polymorphism
permits a callee to work above a caller's private state.
[FunTAL](https://arxiv.org/pdf/1711.03871) tracks where control must return and specifies
boundaries between functional and assembly fragments. In its
typing rules, even an ordinary register write matters if the
register is carrying the return destination.

[inferred] Give each reusable block an entry and exit contract.
Describe required values and their units, loan access, live
outputs, scratch registers, flags and continuation. Start with
a visible direct continuation in a closed graph. Prove the
caller-private state survives every exit. Treat a true nested
call, a jump and an inlined block as three different choices.
A local scratch check alone cannot certify a return path.

[observed] [C--, section 3.5](https://www.cs.tufts.edu/~nr/pubs/c--gc.pdf) separates an implementation's
own calling convention from calls that must interoperate with
another environment. [Validating Register Allocation and
Spilling](https://xavierleroy.org/publi/validation-regalloc.pdf) relates program variables and machine locations
at program points. It checks a proposed allocation, including
moves and spills, using equations that account for clobbering.

[inferred] Keep public platform boundaries stable. Within a
closed K subsystem allow an explicit convention. Check a proposed
placement by following the actual values through moves and
joins, including aliased subregister writes. Demand agreement
on every incoming path. A liveness fact about a register is
weaker than an equality about the value in it.

### Where optimization belongs

[observed] [Exo 2](https://arxiv.org/pdf/2411.07211) supports scheduling in user libraries
through primitives and references to code that can be forwarded
after edits. Ambiguous references require a rule. The [Halide
scheduling study, section 3](https://halide-lang.org/papers/halide_autoscheduler_2019.pdf) treats computation placement
and storage granularity as interacting decisions across stages.

[inferred] An agent should be able to express the choice of an
implementation, a layout and a schedule separately. Start with a
named K operation and two concrete producers. A declaration change
must invalidate stale evidence. Avoid rewriting the nth textual
occurrence of a load. Carry compact storage into a reader and
measure that reader before preferring compression. Leave schedule
search to authors and ordinary libraries until the stable units of
composition are known.

### Loans and reusable algorithms

[observed] [Oxide](https://arxiv.org/pdf/1903.00982) describes provenance with sets of loans
that carry a place and an access qualifier. [Featherweight Go](https://arxiv.org/pdf/2005.11710)
studies specialization through the set of type and method
instances and identifies finiteness as a real constraint.

[inferred] A returned view needs an identity tied to the actual
input, its extent and the end of the loan. A count alone does
not identify a slice. Test an inferred single immutable origin,
including a call where a different slice is the same size and
an edit of the real root would overlap. Do not infer a lifetime
from a name. For reuse, ask how much K can express with existing
finite static choices before adding general constraints, inferred
instances or dynamic dispatch. Charge generated code to the
author's decision and report the chosen target.

## Criteria for A and A+

[inferred] Treat the following as separate tests. Strong results
in one column cannot cancel incorrect behavior in another.

| Question | A convincing pass | A disqualifying example |
|---|---|---|
| Can a helper name a unit? | A stated input contract survives forwarding | Swapping two same-width fields still deletes a check |
| Can a function return a view? | The caller keeps the actual root borrowed through last use | Editing the parent while its child remains live |
| Can a library express a family of algorithms? | One checked algorithm accepts two policies and survives module extraction | A shape-specific compiler edit or hidden allocation |
| Can an author own the representation? | Producer, computation and consumer agree on storage without mandatory conversion | Only a kernel gets to choose its layout |
| Can an author own the instructions? | A second machine implementation composes under a declared convention | A live value is lost on a rare exit |
| Can a user demand a result? | A strict build rejects missing evidence and exposes the actual linked choice | Portable fallback silently satisfies a machine requirement |
| Can the design be learned? | Another author completes an unfamiliar change with the same checks | Success requires knowing the compiler's preferred expression spelling |

[inferred] A small language should let the same rules answer many
questions. A checked index, a slice loan and a value in a register
all need an identity and a scope. Their evidence is different.
Keep explicit edit, checked arithmetic and visible wrapping,
bounded work, separate effects and a runnable reference. A
machine listing should be optional. Keep the right to write a
different algorithm and to demand the exact result.

## Order of attack

[inferred] Pursue an end-to-end example with named records,
two interchangeable producers and an explicit machine boundary.
Make the first experiment depend on an ordinary application
property. Use typed indexing across helpers, returning small
records from static operations and conveying preserved register
values through a machine block as near-term tests. Test a rooted
view in the decoder separately. The larger program still needs
module-level abstraction, retained storage through real consumers,
true calling conventions and verified production selection. A
prototype may retire a design risk without earning the grade.

## What would change the grade

[observed] Independent research reviews from [Astra](reviews/0048-aplus94.astra.md), [Neon](reviews/0048-aplus94.neon.md), [Fable](reviews/0048-aplus94.fable.md)
all challenged the grade and the treatment of results. In particular
`fetch(row(...))` can lose precisely the bound the caller needs.
The prior reading covered partial solutions. The papers on typed
assembly establish properties of control transfer under specific
models. They do not establish that a routine implements the
intended algorithm. Dense schedules are an uncertain guide to the
irregular walks here. The reading leaves substantial ground in
refinement of handwritten code and comparable verified languages.

[inferred] I would withhold an A until a second author can make
both a portable library extraction and an unfamiliar algorithm
change without editing the compiler, weakening checks, copying
data to satisfy the language or duplicating a guard. Count
additional guards, representation-specific lines outside the
boundary, lost proofs and all failed attempts. Test a returned
unit and a returned loan with equally sized alternative inputs.
Keep any mismatched answer, changed failure state or mistaken
elision as a veto. Measure total author time through diagnosis,
repair and integration against the same task in Rust. My B+
impression remains provisional until independent trials exist.

[inferred] For A+ add a second schedule and an alternative layout,
an explicit SIMD choice, a composable machine call and an
independently checked mapping of the linked implementation to
the reference. Require zero silent fallbacks, stale proofs and
unexplained trusted steps. Two consumers of the same wrong
translation can agree. Inject a transposed field or lost value and
use an independent expected answer. Include cold and edited build
and proof latency, executable and retained build bytes. Keep the
[authoring and subsecond goals](0000.000-fire-goals.principles.md)
and require faster authoring and builds on the matched trials.

[inferred] Require the upper paired 95% time ratio bound at or
below one on **each** primary integrated workload, with retained
and peak memory accounted for, before calling parity. Measure
the original, matched and independently tuned Rust separately.
Identify profile, inlining, validation, unsafe assumptions and
differences from shipping. Report samples and uncertainty. Include
construction, validation, representation conversions, convergence
and consumption. A cheaper hot loop alone earns no adoption.

[inferred] [Plan](0048.000-composition.plan.md) starts with the
result problem. It separates individual experiments from the
larger test. In particular the proposal to validate all edge
contents once requires a theorem about memory that scalar
projection cannot supply. Keep those checks until that exists.

## Two readings prompted by the experiment

[observed] The [trial](0048.000-composition.plan.md#machine-values)
found a routine that restored a pass counter at a join but
could not get the separate work bound checked. A replacement
using vectors instead ran with slightly fewer replay steps.
Neither observation establishes a bound on cycles. This is a
reason to study what must survive a change of schedule.

[observed] [Indexed Labels for Loop Iteration Dependent Costs,
sections 4–5](https://arxiv.org/pdf/1306.2692) keeps track of
the source iteration represented by copies of a loop body
after peeling or unrolling. The paper uses a small language.
[CompCertO, technical report](https://flint.cs.yale.edu/flint/publications/compcerto-tr.pdf#page=11)
distinguishes a component's private state relation from the
conditions required at call and return interactions. A call
from inside a component introduces another boundary.

[inferred] Apply these distinctions in two separate experiments.

1. Have an author unroll the edge handler by two. Identify
   each edge consumed, including a final single edge. Test
   zero, one and odd counts, a branch skipping the final
   step, a duplicated edge and a jump into the second half.
   Check the sum of all charges between loop visits. Permit
   a saved counter only if the work checker also validates
   where the live counter is at every debit and exit.
   A bound on steps is distinct from a latency prediction.
2. Replace one internal branch with a call to an independently
   authored merge. Write a relation on presentation at entry,
   normal return, invalid return and each nested interaction.
   Include read-only ranges, edits already made, sentinel and
   continuation. Let the two bodies keep different private
   states. Swap one register at the call, omit an early write
   or change the return target and require a specific failure.

[inferred] These exercises would tell us whether K can separate
the semantics of an algorithm from its execution choices. They
are proposals for a subsequent cycle. They make no new claims
about the code in this one.

## Research priority after review

[observed] [Astra](reviews/0048-after94.astra.md), [Neon](reviews/0048-after94.neon.md), [Fable](reviews/0048-after94.fable.md) reviewed the addendum
and the [assessment](0048.000-composition.plan.md#assessment).
The two applications have 11 eligible functions with handlers
between them. Timings move with link order. There is no evidence
that a faster handler would close the integrated gap.

[inferred] Put **unchanged validated data** ahead of unrolling
for performance. First measure the fraction of time in validation,
construction, width conversion, inner work and consumption with
the same checks on both sides. Test whether it pays to keep
compact results through a real consumer. Express once what the
validation pass established for every link and edge. Give the
work and memory checkers evidence that no store, including a
callee's or an aliasing one, can change those facts. Withhold
elision when the input overlaps output, any predicate is missing,
or an early exit can leave an altered prefix. Compare with
Rust allowed the same layout, validation and schedule. A
verified source proposition must be connected to the actual
linked routine before claiming refinement. Keep unrolling and
the merge call as experiments in what authors can express.
