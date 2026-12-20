# Can Ultra check part of K’s linked P supplier?

[LLP 0049.017.014](../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts) ·
[Mixed validator](mixed.md) · [Cross-language assessment](choice.md)

[observed] **Yes for two adjacent scalar blocks, with a precise stopping
point.** On December 20 we replayed ten instructions from the validator
in the actual P plus K image through K and O Ultra. We used the
published `ultra/ibex/wire/observe/loop/Isa.lean` from
`laser-o-ultra` at `ae6124943888394a1a94c450483e6fc707277e0f`
unchanged. No participant's checkout, compiler or native image changed.
The integration follows the independent work.

## Where the two models agree

[observed] [UltraTrial](UltraTrial.lean) imports the same generated
`Delivery` module used to prove P's return. Both models start at word
70 of its validator. The six instructions through word 75 advance
the group counter and three offsets. On equality they branch to word
30. Otherwise both consume that updated state at word 76, compute the
next end index with 32-bit arithmetic and branch to word 2 if that index
exceeds the key count, or word 80 when it fits. The comparisons
use wrapped values. No assumption about the incoming counter, pointer
values, flags or absence of arithmetic wrap is needed for this local
agreement. Reachability from a well-formed client is a separate claim.

[observed] [Exchange](Exchange.lean) pairs a K continuation equation
with Ultra's `Arm.Reaches`. Its composition rule passes on the whole
K state and the independently computed Ultra state. Concrete step
proofs check both literal cut results. The arithmetic proof identifies
all K scalar register values with Ultra naturals by unsigned conversion.
The comparison starts with fresh flags in Ultra at each cut. Both heaps
are arbitrary and unchanged. This is useful because the blocks never
access data memory. It establishes no memory mapping. The vector bank
and prior events are carried on the K side only.

[observed] Both models admit swapping the independent X11 and X14
updates at 71 and 72. They check the operands again and reuse a
commutation lemma for writes to distinct registers. Both sets of
local proofs feed the same path theorem. The K continuation equations
refer to their respective images and have separate step bounds.
They do not establish equivalence after a future re-entry into the
changed block.

| Model control | Result |
| --- | --- |
| Compare before advancing W12 | Both models take word 76 on a state where the original selects 30. |
| Swap the shift and addition on W16 | At 255 keys both models incorrectly allow the next group. |
| Change unsigned HI to HS | At 256 keys both wrongly reject the exact fit. |
| 32-bit increment wraps, high bits set, 64-bit pointer wraps and subtraction underflows | Both models produce the specified four register values and word 30 in both schedules. |
| Replay a 257-key success through P with the K interpreter | Original and independent reorder return 0 with bin one at 256. Moving the comparison returns 1 with the bin at 1. |

All altered sequences were interpreter inputs only. Agreement on the
wrong destination illustrates the need for a separate behavioral
requirement. The [packet law](README.md#what-crossed-the-boundary)
supplies that requirement. The edited packet results above are concrete
checks. Only the original image has the mixed P theorem.

## Limit and next decision

[observed] Ultra's interpreter refuses the word at 80 (add a register
shifted left by two) and, in isolation, word 81 (load a pair of Q
registers) for **every** incoming Ultra state. The models share two
local transfers. Ultra has no check here for the SIMD region, caller
ownership, memory effects or final return. We did not run Ultra's
whole Ibex3 proof on K or reuse its application-specific lemmas.

[inferred] **Keep** the independent literal replay and the composition
rule. **Revise** the interface before expanding it. The site numbers
and register assignments still live in the concrete evidence. Hand
translation took 335 lines of Lean including tests for ten instructions.
Try deriving transfers for common instructions once and exposing a
live-register relation at each cut. Require an explicit view of cells,
lanes and effects before handing off a load. **Withdraw** any assumption
that either existing checker can replace the other unchanged. P remains
a promising home for the client's observation. This result supplies
no evidence for a faster runtime, compiler ranking or automatic proof
discovery. The earlier matched Rust comparison still applies. Keep Rust
in production.

## Replay and review

Use the [same setup](README.md#reproduce) through the frozen K build.
Point `ULTRA_REPO` to a local repository containing that Ultra commit.

```sh
python3 -B run.py "$scratch/p" "$scratch/k" --ultra "$ULTRA_REPO"
```

[observed] One clean run on the same Apple M5 Ultra took 88.30 seconds
under concurrent load, with reported peak RSS 1,133,510,656 bytes.
P and K module checks took 66.115 seconds and the linked proof with
module export took 14.400 seconds. Checking the pinned Ultra source,
the arithmetic bridge and both schedules took a further 3.792 seconds.
The linked checks passed 70 axiom audits and 46 guards. The optional
step passed three more audits and eight guards. All seven native
entries matched the oracle on 9,477 packets each. There was also a
separate clean pass without the optional step.

[observed] [Astra](../../../../llp/reviews/0049-exchange269.astra.md)
questioned clean dependency loading and the equality branch.
[Neon](../../../../llp/reviews/0049-exchange269.neon.md) called out
the unrelated heaps, hardcoded sites and missing dependent-swap test.
The first clean run searched for toolchain `Std` among local modules.
We compiled the pinned file directly with Lean and added the controls
above after review. A separate scratch check replacing the installed
theorem by an assumption failed the axiom audit as intended. The driver
checks dependencies of the exported claims. It does not audit unused
declarations.

[observed] A [second caller](hand/README.md) compares the two heaps at
newly written argument cells and exposes a limit on mixed-width accesses.
