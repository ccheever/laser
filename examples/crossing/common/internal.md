# What survives an internal machine boundary?

[Development assessment for LLP 0049.017.014](../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).

[observed] Two paths into the same packet update can disagree about
X8 and the last comparison. Four instructions later both differences
are dead. Drop the *new* comparison there, though, and execution can
fail. Give it plausible stale flags and execution can succeed while
skipping the write. The same error loses a byte read in the Ibex3
parser. Checking only successful returns would miss both errors.

## The rule

[observed] [Pause](Pause.lean) uses the existing [Route](Route.lean)
interpreter. The proof asks it to pause before an instruction. A
successful pause records the PC, the full modeled state including
flags, and all policy data. The policy can supply memory, permissions,
event history and extra registers. The lemma makes no assumptions about
the meaning of that data.

For any code and policy, suppose this execution reaches a point with
`b+1` units of fuel. [sound](Pause.lean) proves there exists `k ≤ b`
such that, for every `n`, the original run with `k+n` fuel has the
same observation as the original interpreter starting at that point
with `n` fuel. The extra unit pays for observing the temporary stop.
A continuation that works with any budget at least `r` therefore
works on the uninterrupted run with any budget at least `b+r`.
[link](Pause.lean) applies that argument without changing the code
or inserting a call. Fuel measures interpreter steps. A call hook
can encapsulate a separately checked computation.

Old exits remain barriers even when the old policy would continue.
On resumption the old policy decides again. A terminal read observation
or return cannot fabricate a point. A failed pause implies nothing.
A pause at entry can consume zero steps. Neither a termination argument
nor a nonempty trace follows just from linking. The client must require
success in its final postcondition. An observation equation alone does
not identify a unique physical path.

## Two uses

[observed] In [Cross](tally/Cross.lean) the same 242-word linked K
update remains available throughout. We start at word 1, after the
prologue, with arbitrary modeled state and a possibly nonempty log.
Word 30 joins several dispatch paths. `routes` proves that `Takes`
characterizes exactly when this first dispatch reaches that word,
including reversed extrema and a fallback when the high key exceeds
the last bin. It excludes the uniform and narrow paths. Concrete
witnesses exercise four cases with valid, disjoint memory. The unusual
extrema need not be producible by a correct validator.

Two applications of `link` join the dispatch, setup and first update.
`overwrite` permits forgetting the old X8 at the join because both
paths overwrite it. The real comparison from word 33 reaches word 34.
With [Rights](tally/Frame.lean) the resulting theorem at word 41
establishes both address ranges, the read of the key, the read of its
bin and a wrapping 32-bit increment, retaining every earlier event.
The target mapping survives, registers outside X8–X12 are unchanged
and the rights hold for the next update. The bound is 21, including
the final observation. The wide witness fails at 20. The tests change
the guard and bin selection separately in the model and detect wrong
successful executions. This proof excludes the rest of the group,
the back edge and the result store. The older [group proof](tally/Groups.lean)
links separate interpreters for fragments. It does not close that gap.

[observed] In [Passage](Passage.lean) the Ibex3 caller executes four
setup instructions, calls the scanner and compares its returned count.
The pause before the conditional branch must retain the comparison
and the returned read log. The scanner hook starts without a log.
It checks the destination and link and uses [the scanner theorem](RunWide.lean).
The original start equation covers declining hooks as well. A
successful path now has the same result for every caller budget
from 14 upwards. An input with an immediate quote needs 14 and
fails at 13. The scanner footprint excludes the caller’s extra read,
which the caller theorem accounts for separately. The high-byte path
still assumes [a correct Rust suffix search](Bridge.lean). These are
claims about specified linked regions under the interpreter, subject
to its decoder, policies, extraction and memory model.

## Reproduce

Run here with Lean 4.36.0 and Python 3. Each command builds fresh
proof dependencies and checks the printed axiom sets. A test axiom
must fail the audit. The only permitted dependencies are `propext`,
`Classical.choice` and `Quot.sound`. Guards are executable tests.

```sh
python3 -B tally/cross.py
python3 -B schedules.py
python3 -B staged/trial.py
```

Without arguments these commands read the archived evidence. On Darwin
supply each its own original build directory to check the linked inputs.
The [packet](tally/README.md) directory contains A and B. The
[scanner](schedules.md) and [K alternatives](staged/README.md) use
separate VM archives. Both modes check the entire list of inputs.
No altered executable is produced.

| Trial | Linked layouts | Caller sites | Axiom audits | Guards |
| --- | ---: | ---: | ---: | ---: |
| [Packet update through return](through.md) | 2 | — | 96 | 43 |
| Original O5 scanner | 2 | 4 | 33 | 66 |
| Five K schedules | 10 | 20 | 113 + 12 edit checks | 330 |

## Review and assessment

[observed] [Astra](../../../llp/reviews/0049-joins261.astra.md)
questioned an implicit reduction in the short path. Both layouts
checked. We made the reduction explicit and added distinct prior
events, duplicate stops and budget controls. [Neon](../../../llp/reviews/0049-joins261.neon.md)
identified missing predecessors. We added both and restored the general
caller equation for failures. In the second review
[Astra](../../../llp/reviews/0049-again261.astra.md) and
[Neon](../../../llp/reviews/0049-again261.neon.md) found no semantic
blocker. We added the converse in `routes`, two more storage witnesses,
small and empty-bin exits and a kernel proof of linking at a declined
exit. A caller with the wrong call destination exercises refusal.

[observed] All three live extractions passed on 20 December. The
following costs predate the [loop extension](cycles.md). Packet
replay initially checked 16 axiom reports and 13 guards. The table
above includes the later [return checks](through.md). In table
order the fresh processes took 20.89, 125.90 and 197.10 seconds.
`/usr/bin/time -l` reported maximum resident sizes of 503,562,240,
694,730,752 and 647,872,512 bytes. These are single concurrent
development runs. Peak resident sizes do not sum simultaneous workers.
An earlier fixture replay overlapped an interface edit and failed
because the generated constructor lacked a new field. We discarded
that mixed run. Fresh fixture replays passed in 20.64, 102.17 and
170.45 seconds against the same interface as the live extractions.

[inferred] **Keep** the common continuation rule. Both clients used
the original 110-line library with different state, memory and result
types. **Revise** its use on cycles. Test whether a local progress
argument and an invariant suffice for a back edge on an unchanged
image. The proof currently splits over all interpreter operations.
Adding an operation may require repairing that split. **Withdraw**
any inference from these examples to a universal program proof.
Neither compiler changed. No public build gains a selection guarantee.
No executable workload changed, so the [earlier measurements](staged/README.md)
stand with their uncertainty. No speed or parity claim. Keep production Rust.
