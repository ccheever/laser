# One loop proof rule for K and O2

[LLP 0049.017.014](../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
A development replay of [frozen packet images](tally/README.md).
The authors of the earlier entries did not participate in this replay.
The [ordinary update](bulk.md) extends the scalar result below.

## Where the executions agree

[observed] We extracted the linked words from both packet placements.
K compares at the bottom of a loop with an X9 cursor. O2 compares at
the top, uses W10 and increments it with a 32-bit instruction. A single
[proof plan](tally/Walking.lean) covers the two loops, including their
actual back edges, with an unchanged interpreter. The two routines
can start with different register files and flags. They need to share
only the four arguments and the initial memory and event history.

| Linked region | Work checked | End | Interpreter budget |
| --- | --- | --- | --- |
| K update from word 87 | Last `m = n % 8` keys, including setup and skip | Before word 100 | 3 if m is zero, otherwise 9m + 5 |
| O2 add_counts from word 0 | All n keys including cursor setup | Return to X30 | 8n + 5 |

Here `n` is the low 32 bits of the length. Each proof requires
[Rights](tally/Frame.lean), including disjoint nonwrapping storage
in the expected order and valid keys. It returns the exact ordered
events, the new memory and reusable rights. The two schedules use
the same mathematical update. [Scatter.Result](tally/Scatter.lean)
counts all occurrences of each original target, including duplicates,
independently of the final cursor and branch path. The frame preserves
registers outside X8–X11. The proofs retain prior events.

[observed] `Agrees` compares the actual interpreter observations.
For zero through seven keys the regions do the same work. They return
the same memory and event sequence and reach their respective exits.
For eight keys K skips this loop entirely and O2 processes eight.
The [earlier group proof](tally/Groups.lean) uses separate fragments.
The [subsequent proof](bulk.md) connects the bulk phase to this
loop in one execution. It allows K to change X12 as well and only
requires matching W1 and W3 for the scalar arguments. The caller
still has to establish the entry conditions. Total memory maps an address to a whole word.
Byte aliases, physical alignment, faults, CPU fidelity and speculative
accesses are outside the result. Interpreter fuel gives no native speed
comparison. Rust remains in production.

## Why a second rule

[observed] Direct simplification of the unbroken loop with a variable
remaining budget exhausted Lean’s simplification steps. An [ordinary
pause](internal.md) yields an upper bound. That suffices when the
next region accepts all larger budgets. It loses information when
comparing distinct paths that join at the same PC.

[Pause.sound](Pause.lean) now also proves that a successful probe
will reach the identical state on every larger probe budget.
[Cycle.measured](Cycle.lean) asks the author to prove a hit at `k+1`
and a miss at `k`. A shorter prefix would contradict that miss. For
positive `k` the original execution is observationally equal to its
continuation after charging exactly `k` interpreter steps. This use
of the earlier failed probe is valid because we have a successful
probe for the same state and policy. Failure alone proves no arrival.

The author supplies an invariant, budget and postcondition at each
point. Each transition must discharge the local equation, preserve
the next invariant and transport the next result back to this one.
The local cost can differ per edge. The remaining budget decreases strictly on every
recursive edge. `Cycle.run` proves a successful result satisfying
the postcondition at every sufficient budget and failure at precisely
one tick below the bound. It makes no claim about all smaller budgets.
A bare `Edge` equation could hold for two always failing runs. Those
runs cannot satisfy `Solves`.

[observed] This took 84 lines of generic cycle support plus the
change to probe stability. The 530 lines of client code including
controls remain the larger cost. Indexing, register frames and the
effect of the loads still require explicit arguments. Each image's
local equations reduce against its actual words. The compiler, decoder
and operation definitions are unchanged. No new trusted rule, public
machine syntax or build selection capability was installed.

## Evidence

Run `python3 -B tally/cross.py` here with Python 3 and Lean 4.36.0.
To compare live words with the archived fixtures on Darwin, append
the original directory containing A and B. The runner also checks
the earlier [first update](internal.md). It builds fresh proof
dependencies in a temporary directory and checks named axiom lists.
The negative axiom probe must fail. Guards are executable tests.

[observed] Before the [extension](bulk.md), each replay passed
38 axiom audits and 23 guards over
both layouts. Live extraction and checks took 19.90 seconds with
520,962,048 peak resident bytes. Fixture replay took 26.98 seconds
with 521,338,880. The existing Ibex3 callers also passed fresh
live extraction for the two original and ten staged images after
the stability change. In the interpreter, removing the K or O2 back edge
can produce success after only one of two updates. Changing the K
comparison diverts writes to bin zero without changing the number
of events. Lean proves that each of these changes violates its local
certificate. No altered executable is built. Additional controls
swap two triples of events while retaining final memory, cross
32-bit wrap, alternate destinations in a length-12 suffix and
distinguish exactly adjacent spans from a one-byte overlap.
An invalid key gives different effects in the two models. The
precondition matters.

[observed] An edit changed only initial scratch and link values
(77 and 99 to 87 and 89) in the negative proof witnesses. We alternated the original
and edited generated single-layout input three times per placement
with dependencies already built. The twelve fresh Lean processes,
including startup, guards, audits printed and `.olean` output, took
1.16–1.97 seconds with median 1.255 seconds. Peak resident bytes
ranged from 498,499,584 to 511,164,416. Output module sizes were
305,312 bytes for Cycle, 1,591,464 for Walking and 490,008 for the
last per-image check. These are module sizes including definitions.
They do not isolate proof terms. Other jobs were active. This small
test cannot establish the 0057 edit target or fresh author effort.

## Decision

[observed] [Astra](../../../llp/reviews/0049-cycle262.astra.md)
pointed out that positive costs make a separate decreasing rank
redundant. We removed it. [Neon](../../../llp/reviews/0049-cycle262.neon.md)
highlighted the storage assumptions and cost of writing new local
equations. The second [Astra](../../../llp/reviews/0049-again262.astra.md)
and [Neon](../../../llp/reviews/0049-again262.neon.md) reviews
requested live and stored checks of both placements and stronger
negative controls. Both 35-audit runs passed. The final replays
above include the extra tests and proof refusals.

[inferred] **Keep** the rule and its independent client obligations.
**Revise** how authors discharge them. The next transfer test should
use a different algorithm with variable costs and several back edges.
Try deriving straight-line probes and common frame facts from existing
semantics in a library. Require unmodified execution and direct
measurement of author work. **Withdraw** the separate rank and any
claim that two implementations of one algorithm demonstrate general
author independence. Performance evidence remains the [original
comparison](../../../llp/0049.017.014-machine-control-across-languages.research.md#frozen-counter-trial).
