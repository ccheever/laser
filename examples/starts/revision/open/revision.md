# One revision: source-linked bitwise islands

Prediction (before edits): a repeatable scalar or SIMD bitwise opcode substitution
will be rejected independently of fresh-build byte identity. Runtime disjoint
subviews of one writable root will become usable without weakening definite
conflict rejection.

Mechanism: preserve source token positions in the AST, emit a labeled single
native instruction for each &, |, ^, ~ and explicit bitwise update, and decode
that instruction against a separate source walk in the linked checker. Require
all sites, fail closed if optimization removes one. This deliberately narrows
checker support for unreachable source operations. Runtime uncertain same-root
loans get an address-interval disjointness guard before the call; known overlaps
remain compilation errors.

Expected cost: extra symbols, inhibited bitwise fusion/constant folding, possibly
extra register moves; no new runtime checker or allocation. Loan guards cost
comparisons only on uncertain loans. Falsifier: an injected consistent AND/OR/XOR
substitution passes linked checking, or an overlapping dynamic loan reaches the
callee, or existing public behavior changes. Mutated images must never execute.


## Actual results and frozen limits

Implemented once, with local tests only; no public/bad source edits, git,
network, agents, external references or hidden workloads. The temporary injected
translator changes every source XOR expression into OR. Two builds of that
faulty translator produced byte-identical objects, including matching identity.
The linked checker rejected the image with `source bitwise meaning mismatch`.
That image was never executed. Correct code passed 13 focused scalar/SIMD and
explicit-update sites, including native value tests across 1,024 operand pairs.
Runtime separated slices and nested-parent slices reached their helper; dynamic
overlaps returned UINT64_MAX with neither helper write performed. Invalid bounds
also returned UINT64_MAX. Existing definite conflict rejection is preserved.

Full existing suite passed: 3,000 carry/unfold/compose cases, 4,000 solve cases,
generality tests and all compiler/linked-byte negatives. Public checking decoded
31 distinct source sites (all optimizer duplicates are checked too). Public
instruction bytes: 1,800 versus 1,728 previously recorded; object 3,944 bytes and
linked public-only image 35,784 bytes. Four test builds took 0.442 s in the first
run; focused linked checking took 0.118 s including fresh compilation. These are
single local samples, not speed guarantees. More symbols add disk costs; separated
NOT/AND instructions inhibit fusion. Old RESULTS.md timings describe the prior
revision and cannot establish performance for this one. No runtime memory or
stack allocation is introduced by the checker; loan guards use existing views.

Limits: the independent part is opcode selection, not whole-program semantics.
The source parser, marker association, operand routing, register allocation,
control flow, bounds lowering, arithmetic/shifts/comparisons and builtin-internal
bit operations remain trusted. A correct opcode on wrong operands, or decoy
instructions carrying dishonest labels, can pass. Unreachable bitwise sites
removed by optimization cause a conservative check failure. This deliberately
restricted checker accepts only its exact native instruction subset. The usual
Mach-O/host promises and post-check file mutation limitations still apply.

Public instructions: keep using `python3 -B build.py source.src /absolute/out.o`
and `python3 -B check.py source.src /absolute/linked`. `python3 -B test.py` now
includes the focused tests; `python3 -B test_revision.py` runs them separately.
Unknown same-root alias questions now get a guard, whose failure returns
UINT64_MAX from the caller before the callee begins, retaining previous effects.
Literal overlaps and repeated full writable loans remain static errors. No
claims of Rust parity or universal semantic verification. Freeze after this
single revision.
