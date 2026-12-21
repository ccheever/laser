# Which machine changes cost a new proof?

December 20, 2026. Draft evidence for [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
[Decision](../choice.md#can-a-register-contract-follow-a-changed-call) · [Original trial](../inplace/README.md) · [Replay](../inplace/replay.py)

[observed] **The schedule changed without a new instruction proof.
A new calling convention still needed a proof of what its arguments
mean.** This builds on `337bea466`. No compiler changed. One author
wrote all variants after reading the original. This is a reuse test.

## What changed in the executable

[observed] These are actual K procedures in a single linked Arm64
image. Sizes include the tail branch and exclude alignment gaps.
Offsets are relative to that branch. Three different bodies enter
the exact same 14-word reader. The first enters a 13-word reader.

| Caller | Words | Target | Displacement | Change |
| --- | ---: | --- | ---: | --- |
| [indexed](../inplace/fetch.lsrm) | 8 | indexed peek | +4 | Subtract into w8, select on low |
| [unfolded](../inplace/extra.lsrm) | 8 | unfolded peek | −92 | Same prefix, declare x9 for the helper |
| [swap](../inplace/swap.lsrm) | 8 | unfolded peek | +4 | Subtract into w9, reverse conditions and sources, reorder moves |
| [forked](../inplace/branch.lsrm) | 12 | unfolded peek | −140 | Split and join control flow, leave the first length in place |
| [relay](../inplace/relay.lsrm) | 7 | forked | −72 | Exchange two slice arguments, reuse x8 for two different widths |

[observed] The first four use [one specification](../inplace/fetch.lsrk)
with distinct export names as needed. The [second specification](../inplace/relay.lsrk)
takes the slices in reverse order. Only `peek` is a leaf. K resolves
the entire `relay → forked → peek` graph. Giving one symbol several
aliases failed K's image check during development. Distinct entry names
let us keep one actual helper. The driver rechecks each graph and
the exact target in the linked file. It compares the middle procedure
in both graphs, checks text independently and passes those actual
words and sites to Lean. K still marks these procedures unproved
and unavailable for ordinary builds.

## What the checker proves

1. [WireValues](WireValues.lean) represents incoming registers,
   low words, differences, unsigned choices and incoming carry.
   [WireOps](WireOps.lean) proves each register operation against
   the independent Arm64 step. It covers X and W moves, W subtraction
   with flags including compare, and X and W conditional selects on
   carry set or clear. Register 31 cannot masquerade as an ordinary
   source or destination.
2. [WireFlow](WireFlow.lean) admits those operations, direct jumps
   and both carry branches. Every proposed node must match the
   decoded instruction at its position. Every explored continuation
   must reach the designated cut. Both arms are required, even when a
   stronger proof could rule one out. Memory and stack stay unchanged.
   Flags guide the computation. No flag preservation is promised.
3. [WireCheck](WireCheck.lean) compares all demanded registers.
   Each can require all 64 bits, only the low 32, or nothing. The
   projection theorem justifies discarding high halves. Without it,
   the first branching version spent an extra instruction clearing
   the upper half of x1. The callee only reads w1. Kernel reduction
   checks each concrete route. A successful proposal yields a path
   for every initial register state under the code mapping.
4. [SplitTail](../inplace/SplitTail.lean) states the common demand.
   Every unmodified register is constrained except declared scratch.
   [The layout](../inplace/InPlaceLayout.lean) discharges each
   schedule with the same one-line tactic. The existing reader and
   [list law](../inplace/SplitRead.lean) handle memory effects.
   [SharedPages](../inplace/SharedPages.lean) applies the common
   ownership history to all four callers.
5. [InPlaceRelay](../inplace/InPlaceRelay.lean) gives the second
   demand and transports the loan. Its `through` theorem composes a
   checked register convention with any continuation satisfying the
   reader's reply and preservation contract. One path covers the entry,
   both tail transfers, the read or refusal, reply write, and return
   through the original link register. No host reset occurs inside
   that path. The retired-name theorem derives refusal from absence
   in the table. A separate `stale` theorem proves refusal on a zero
   or mismatched live identifier even with both payloads unmapped.
   It requires the installed bodies and a writable reply.
   [InPlaceSteps](../inplace/InPlaceSteps.lean) also
   checks recovery after a refused top-level read. The host supplies
   fresh arguments between top-level calls and keeps the entire
   previous memory.

[observed] The register checker is 443 lines of Lean including
comments. The second ABI took 171 more in `InPlaceRelay.lean`,
including the general transfer lemmas, refusal and retained examples.
The proof of [the ownership policy](../inplace/InPlacePolicy.lean)
and [the loan](../inplace/InPlaceLoan.lean) stayed unchanged. No
proof discovery engine generated the demands. They are hand-written
and their correspondence to the caller is proved in these files.

## Where the evidence stops

[observed] The broad [two-slice law](../inplace/SplitRead.lean)
allows unequal lengths. The relay ownership theorem has the narrower
grant of two equal-size regions belonging to one snapshot. Its
closed example uses the original one-row worker result. The host
must establish that the regions are the allocation for this grant.
Content equality cannot establish allocation identity. The result
slot must be disjoint from those regions. Other allocations sharing
the slot are outside the model.

[observed] The [native harness](../inplace/split.rs) includes
unequal lengths, empty and reversed slices, separate allocations,
stale requests, synchronized replacements and closed slots. Host
code supplies lifetimes, disjointness, fresh names and synchronization.
A composite name for two separately pinned allocations is a test
control. The proof does not establish this composite ownership case.
The worker proof uses a separate image. The settlement leaf uses
Ultra's semantics. O2 with the external Arm64 model checks K's callers
and readers. Host code connects them. The proofs assume correct image
extraction and the models. They omit the Rust host, the compiled
portable specification and the optimized producer in this executable.

## Controls and cost

[observed] [The probes](../inplace/SplitProbes.lean) interpret edited
words only. A changed subtraction and matching select still return
the expected value but write x19. The demand rejects the change.
Relax only x19 and it passes. A truncated pointer works at the low
fixture addresses yet fails the full-width demand. Relaxing just
the pointer to a word admits it. With readable words at 24576 and
2³² + 24576, the truncated caller returns `0x11111111` instead of
`0x33333333`. It has read the other slice. A different low half
fails even the relaxed demand.
The indexed branch by four bytes also gives a control with every register already
correct. Extending the cut through the branch succeeds. Redirecting
it past that cut or to itself fails. Tests also change just one arm,
the argument order, a length and the link register.

[observed] The first combined two-convention replay ran 36 named
audits and 28 guard groups in 196.26 seconds overall. The
two-region proof and probe phase took 19.106 seconds. The native
harness matched the archived answers for all 113 functions and
444,224 result bytes across Mini and Dashboard using both Ultra
and matched Rust producers. The shared executable digest was
`a899d60a991339019d4a49213edb152bfa99ad3ae6e5c415ccdc203199f12582`.
The replay compares file contents before and after execution.

[observed] A second clean replay added coverage of refused calls,
recovery, full-width pointers and branch destinations. It passed
38 named audits, 32 guard groups, all native checks and the image
identity checks. It took 195.66 seconds including 19.809 seconds
in the two-region phase. Darwin `time -l` reported 1,162,788,864
bytes maximum resident set size. Its executable digest was
`cb2ae9c050b999d4553f4fa57de6117141dcbc0cf011310883f9c948c7646be7`.
Whole executable files differed between builds. The logged caller
addresses and words agreed. Each proof used its own executable.

[observed] **The final combined replay passed 40 named audits
and 37 guard groups for the two-region callers.** The general
continuation proof, refusal without a payload grant and the high
address test are included. All native checks passed on both modules
and both producers. Executable contents matched before and after
execution. The five linked caller addresses and instruction lists
agreed across all three builds. The final image had SHA-256
`1ada24420c64668dd58a07bc22bd55abf9856a06038927c1a20b49b2fadc671b`. The run took 175.56
seconds including 13.548 seconds for this proof and probe phase.
Darwin `time -l` reported 1,160,380,416 bytes maximum resident set
size. This includes build tools. It measures neither aggregate
memory across processes nor the memory needed by the readers alone.

[observed] With dependencies already built, three separate
`lean -j2 -M1600 -s 32768 -DwarningAsError=true -o` rebuilds of each
complete file took 2.51, 1.92, 1.94 seconds for `InPlaceLayout`
and 1.12, 1.03, 0.97 for the final `InPlaceRelay`. The files
alternated in that order during other builds. These include process
startup, loading and writing the module. A single interactive edit
could have different costs.

## Assessment

[inferred] **Keep the checked register transformer and shared entry
proof. Revise the boundary description.** A programmer can change
the schedule, move a procedure and split control flow here. The
second ABI remains expensive. Try deriving the observed bits and
preserved registers from typed inputs, effects and clobbers. Check
that proposal against the actual continuation. Keep the proof of
what a registered name permits separate from the register check.

[inferred] This register fragment needs a different search strategy
for larger programs. It explores both continuations at every fork,
including common suffixes, with a depth limit of the prefix length
plus one. Cost can grow exponentially. Reuse established facts at
joins before increasing the instruction set. Cycles, general memory
operations and returning calls need separate proofs. A rejection
can be a limitation of structural comparison. It does not show
the program is wrong.

[observed] [Astra](../../../../../llp/reviews/0049-routing276.astra.md)
and [Neon](../../../../../llp/reviews/0049-routing276.neon.md) challenged
preservation, width and coverage. Those objections led to the x19
control, word projection, new calling convention and checks on all
four callers. The [second Astra](../../../../../llp/reviews/0049-adapter276.astra.md)
and [Neon](../../../../../llp/reviews/0049-adapter276.neon.md) reviews
led to the independent branch and pointer controls, refusal theorem
and recovery after a previous call. [Astra](../../../../../llp/reviews/0049-relay276.astra.md)
and [Neon](../../../../../llp/reviews/0049-relay276.neon.md) reviewed
those revisions. Their comments prompted the weak pointer demand,
high-address example, reusable continuation rule and refusal with
both inputs absent. The [last Astra](../../../../../llp/reviews/0049-return276.astra.md)
and [Neon](../../../../../llp/reviews/0049-return276.neon.md) checks
requested a combined replay. We corrected the description of the
other slice and paired the unmapped test with an ordinary valid
request that faults and a zero live identifier that refuses.

[inferred] There is no reader timing comparison here. Measure an
inlined reader, callable K and Rust with the same checks and grants,
plus tuned and shipping Rust. Include the cost of ownership and
refusal, paired uncertainty and memory through release. Keep Rust
in production.

Use the [original fixture and replay instructions](../inplace/README.md#assessment-and-reproduction).
The replay rebuilds the proofs and the native executable from scratch.
