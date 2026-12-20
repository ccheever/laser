# Which guarantees survive a SIMD loop inside a P call?

December 20, 2026. Development replay for
[LLP 0049.017.014](../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
[Recommendation](choice.md) · [Ultra replay](exchange.md) · [Initial experiment and commands](README.md)

[observed] **The validator now runs from its first linked instruction
through return for every width permitted by the layout.** The previous
[scalar proof](../caller.md) stopped at 63 keys on a valid packet.
Neither compiler changed. The P revision, K archive, client interface,
linked bridge and native test corpus are unchanged.

| What we checked | Where the argument ends |
| --- | --- |
| Wrong width | P returns 1. Validation reads no keys. |
| Bad key, including in a second vector group | P returns the first bad index plus two. No packet edits. |
| Success below 64 keys or with two keys at least four apart | P reads the result slot and returns zero. The original keys and exterior are preserved and all bins have the specified modular counts. |
| Other successes at 64 or more keys | K validation returns a zero report and hands a checked key range and extrema to the updater call site. The caller proof stops there. |

The first three rows require the [client layout and permission](Submit.lean)
and [machine assumptions](README.md#what-the-checks-can-distinguish).
The fourth uses the K layout. The theorems concern execution of extracted
words in the model. Machine runs below provide separate evidence.

## What transferred

[observed] [Mixed](../tally/Mixed.lean) lets the existing scalar interpreter
execute paired Q loads, lane operations, reductions and copies on the
same control graph. Each pair contributes eight four-byte reads. The
`stream` rule checks placement, alignment, register operands and the
effect of a sequence on any continuation. Incoming vector contents can
affect a result. The narrower `region` rule reuses a scalar summary
with different incoming vectors only when its reduction masks exclude
all 128 incoming lanes. In both cases the actual vector file continues.
A copy from an incoming lane executes legally but fails that independence
condition.

[observed] [Splice](../tally/Splice.lean) lifts the old fragment
certificates into equalities about a continuous execution with its
prior history. Branches may leave slack in the budget. Each cut proves
the resulting observation for the continuation. It does not specify
every outgoing flag independently. The [site proofs](../tally/network.py)
still name 12 scalar steps, eight exits and the 82-word vector sequence
at words 81–162 of this 184-word validator. Lean checks each against the
linked words. A different schedule can invalidate the site proofs.

[observed] [Network](../tally/Network.lean) composes the initial
probes, arbitrary numbers of complete groups, first-error rescan and
scalar tail. [Supplier](../tally/Supplier.lean) proves bounded reads
and no change outside four written cells, the return link, SP and the
slot that the caller inspects. `preserved` proves all four lanes of
Q8–Q15 survive the validator. The scalar call interface projects away
the returned bank. We have no corresponding whole-stack SIMD guarantee.
The policy refuses the older D pair and D immediate forms until D and Q
share a representation.

[observed] [Delivery.both](run.py) applies the same client proof
to the mixed supplier. It reaches the real P return with the packet
law, publication order, saved scalar registers and allowed memory
effects. `small` supplies a 63-key layout for arbitrary memory.
`twoGroups` supplies a 257-key success with a valid layout, arbitrary
initial vector lanes, two 128-key groups and a scalar tail.
The linked theorem has no trace oracle as an input. It does not promise
a universal read count or order, a common execution budget, or recovery
from interruption. Extraction, loader, memory initialization and ISA
interpretation remain trusted.

## Checks and cost

[observed] Run the [P replay](README.md#reproduce) without the optional
CSV for a correctness run. From the parent directory run
`python3 -B tally/cross.py` and repeat with the
[original placements](../through.md#evidence). Under concurrent load
on the same M5 Ultra, single cold runs gave the following results.

| Replay | Axiom audits | Guards | Wall seconds | Peak RSS bytes |
| --- | ---: | ---: | ---: | ---: |
| Two live K images | 165 | 68 | 70.82 | 1,329,741,824 |
| Two recorded K images | 165 | 68 | 74.52 | 1,331,658,752 |
| P with K, including native tests | 70 | 46 | 70.78 | 1,146,142,720 |

P module checks took 54.473 seconds and linked replay took 11.954
seconds within that run. These are one-off development costs.

[observed] All seven native entries matched the independent oracle
on 9,477 packets each. **9,461** inputs satisfy the mixed caller's
data condition, up from **9,317**. Each of 64, 65, 127, 128, 129,
257, 1,024 and 4,096 keys has two successes outside it, one uniform
and one with spread two. Counting those conditions does not establish
that the physical layout premises held on a particular native call.
[Model controls](../tally/Paths.lean) cover multiple incoming banks,
a flat 257-key packet, spreads three and four, competing bad lanes,
duplicate reads and altered loads and branches. The adapter tests
include a false success from a changed status conversion on bad width.
Only the interpreter sees altered instructions.

[observed] Recreating the seeded workloads and comparing all 504
archived totals puts five of six timing inputs within the data
condition. The 4,096-key one-bin success remains outside. On the
previously excluded 65-key shape the [four runs](README.md#measurements)
ranged from 0.825 to 1.058 times matched Rust behind the same P adapter,
and 2.081 to 2.213 times ordered Rust through its own entry. These
are historical measurements of unchanged code. There is no shipping
counterpart for this synthetic task and no new performance result.

## Review and decision

[observed] [Astra](../../../../llp/reviews/0049-mixed268.astra.md)
and [Neon](../../../../llp/reviews/0049-mixed268.neon.md) asked
for register preservation, real P instantiation and tests of first
failure and the live bank. We also fixed the test generator so a
success marker just beyond the key count cannot overwrite a bin.
On the revised packet [Astra](../../../../llp/reviews/0049-bank268.astra.md)
requested a memory frame and [Neon](../../../../llp/reviews/0049-bank268.neon.md)
asked for a short mixed witness and flagged the lack of whole-call
vector preservation. We added the frame, short theorem, dispatch
boundary and mixed adapter tests. The decoder guards were already
asserted in the K driver, omitted from the review excerpt. The P driver
now asserts them too. Neither review approves the later edits.

[observed] LLP 0057.000 (working blob
`4b240526d69eb6458227b71d21117a305106db9b`) and P LLP 0062 at
`71bde434` report one admission rule over two workloads. Separately
correct replacements met different caller limits. Neither qualified
when both limits applied. The P trial still refuses an instruction
guarantee or total traffic bound. The packet sources are unchanged
between our pin and that revision. The new admission rule was not
part of this replay.

[inferred] **Keep** the procedure and observation split. **Revise**
the update contract. [PublicCall.Success](../tally/PublicCall.lean)
equates its update history with [walk](../tally/Walking.lean), which
performs a read-modify-write per key. [Coalescing](../tally/Choice.lean)
can correctly replace hundreds of identical updates with one write.
Prove the permitted effects and counts for each implementation, compare
their traffic separately and keep the stronger ordered history where
a client demands it. A fused updater would have to show how a late
failure prevents every premature edit. **Withdraw** any inference that
this establishes an automatic P proof, a portable installation checker
or a language winner. Keep Rust in production.
