# Alternating widths on the frozen compiler

[observed] A fresh Astra 6.3 author received the prompt below followed
immediately by [Lift](../visit/lift.lsrk) and [Mixed](../groups/mixed.lsrm).
The exact combined prompt SHA-256 was
`674dc6f5d57e7c90c1b06fab9f629c46470c365ca0486dd655aebb62d1bf91ee`.
The [submission](alternate.lsrm) is the original code block. Its first
check passed on compiler SHA-256
`e61042b45cfa8e1a884765e99da1b9b7f464c348a4f7281a156581c1be5de51f`.
The same binary produced the two linked checks. No resubmission.

[inferred] This tests whether an author can vary the control flow,
carry placement and helper schedule given a worked example. The
algorithm was supplied. The exercise cannot count as a fresh
subsystem or establish a performance ceiling.

## Brief

```text
Fresh independent K machine author exercise. The compiler is frozen. No tools, other agents, crypto or cyber work. One file, exactly one fenced code block followed by a paragraph on choices and friction. Write a working machine implementation of the supplied portable Lift. Invent a control-flow graph using alternating widths 1 and 2 or 2 and 3. Two DIFFERENT advancing points must reach EACH OTHER, change the physical location of the logical total, and share a scalar tail. One real retained call inside a full group. Make it efficient. Use the examples only for syntax. No personal proof, no duplicate portable source, no compiler changes.
ABI machine arm64 lift abi align 64. Clobber list includes nzcv and all modified GPRs x0..x15 (stack x29 x30 handled implicitly in the exact prologue and epilogue). Observe values and then group declarations, then private proc. Use tabs, labels one tab and instructions two. Prove both views live via exactly the prologue and cmp w3,w1 then b.lo done. Input x0,x2 are u32 bases, w1 count, w4 seed, x5 output. Do not touch x5. Use scaled offsets [x0] [x2,#4] for w loads/stores. Advance each cursor separately via add x0,x0,#BYTES and x2 equivalent, decrement w1 via sub w1,w1,#WIDTH. W data arithmetic add/sub/mov. Physical slots are fresh per point, only bases, output, remaining and declared carries survive. Scalar private proc difference(wA,wB)->wD clobber xD. Name its result and all writes also in main clobbers. Retain exact prologue, epilogue.
Each group LABEL WIDTH remaining w1 [in LOW..] carry total=wN binds the actual label. The interval optional, means requires count ≥ LOW at every arrival. Without it, test count before accessing the views. Width is number of pairs consumed between this point and next, or no access and no advance to a LATER declaration. Test via cmp w1,#k immediately followed by b.lo or b.hs, or cbz/cbnz for zero/nonzero. Can also branch after decrement. Zero-consumption paths must go forward in group DECLARATION order. Every count can arrive at the first test. Normal exit via unchanged store/status/epilogue at zero remaining with no access on exit path from its last group label. Return through same done on length failure. No dead code, no flag carry across labels or calls. All paths must honor the outgoing projections. The example is a same-width self-loop and you need a different graph.

```

## Author's account

The two- and three-pair groups alternate with two conditional branches per five pairs. Arithmetic moves the total between `w4` and `w12` without extra copies on the hot path. The retained call computes the second pair’s difference. The main friction was reconciling the carry locations at the shared scalar tail, which costs one move on the short `triple` exit. I haven’t compiled or benchmarked this implementation, per the no-tools constraint.
