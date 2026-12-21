# Who can publish two live sets?

December 20, 2026. Draft evidence for [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
[Direction](../choice.md) · [Earlier private call](../hand/README.md) · [Retained reader](../retained/README.md) · [External loop proof](../induction/README.md)

[inferred] **Keep the proof of the handoff. Drop the requirement to copy.**
An Ibex3 reader needs the right two live sets, from the same function and
generation. A private buffer with 19 spare bytes and another with three
can deliver exactly that value. Neither suffix belongs to the receipt.
A supplier that can surrender its storage intact should be free to do so.

## What transferred

[observed] We used the existing O Ultra linked worker theorem and
P’s original serialized settlement model unchanged. In the middle we put
two separately linked K procedures. Each has a loop, two exits and
19 Arm64 words. [Wide](wide.lsrm) uses x8 and one 64-bit transfer in
each direction. [Split](split.lsrm) uses w8 and w9 and pairs of 32-bit
words. The [portable definition](stage.lsrk) copies an even number of
u32s or refuses before the first copy. No compiler changed.

| Question | Evidence |
| --- | --- |
| What did the worker produce? | O Ultra `74a37aa2`, `ultra/ibex/wire/observe/reuse/receipts/LinkedReceipt.lean`. The linked worker reaches the caller’s success test. One final state supplies x24 and the incoming and across arrays. |
| What can the K procedures do? | [Roll](Roll.lean) uses the existing [instruction interpreter](../../Route.lean) with a [byte memory](Octets.lean). Four local equations per image determine the loop and both exits for all low 32-bit lengths, arbitrary high halves and initial flags. The proof tracks the declared integer clobbers, return target and ordered 4- and 8-byte accesses. |
| What can the caller depend on? | [Storage and grants](GrantBytes.lean) separate permission to access the views from permission to proceed. [Twin](Twin.lean) threads one byte memory through both calls. Sources remain intact. Both full drafts are read from the second return state. The reply cell can be reused. |
| Can a refusal publish? | [Attempt](Attempt.lean) tests the actual return code, target and reply after each call. A refusal writes just the eight-byte zero. If the second call fails, the first draft may have changed privately. No offer is made. |
| What does P observe? | [DeliveryLaw.combine](DeliveredPair.lean) joins these results with the original `Arm.Forward.originalReceipt`. A successful offer carries exactly the active pair. Status, the whole module check, the occurrence and ticket freshness determine acceptance. An immediate retry after commitment gets the same receipt even across checker cache changes. No later history can commit that ticket again. |

[observed] `Attempt.sameProposal` proves equality **before** judgment.
Comparing final slots alone would miss the difference between a refusal
and a duplicate. This equality applies to a client of the active bytes.
A client observing addresses, spare capacity, store traffic or outstanding
loans can distinguish the implementations.

## Scope of the evidence

[observed] The checked Arm64 worker comprises 551 words in 132 blocks.
Its linked SHA-256 was
`2b97ba2c7fb8868e3e7d7fdfe9adfe36e321c9dd6c33e30f7b51057d884e9000`,
the image recorded by Ultra. The proof starts at the nonempty builder
under Ultra’s sizing, table, buffer, packed operand and entry premises.
It stops at the caller check. The worker abstracts whole memory cells.
The K side starts on equal bytes at independently chosen addresses. In the final replay K linked
at `0x100001240` and `0x100001290`. The driver obtains these addresses
anew on every run.

[observed] The native replay uses two executables with a pipe and a
[small C driver](check.c). It supplies fresh initialized storage, with
private destinations disjoint from the sources and one writable reply.
K’s proof requires eight-byte aligned bases, nonwrapping ranges and
exclusive writes. The model assumes accessible ordinary little-endian
memory. It does not describe faults, concurrent access or the CPU memory
model. The host must keep old generations live and separate from scratch.

[observed] The proof does **not** verify pipes, allocation, host calls,
the external exit code, ticket issuance, reader lifetime or an atomic
native swap. The worker and K share a value relation across images.
P runs here as a Lean definition. P’s host and discovery engine do not
manufacture the machine proof. K reports both entries unproved and
unselectable. Only the experiment links them, checks each linked word
and symbol and requires the separate proofs before executing either.
Portable K’s two CheckIr obligations passed. Its C lowering is a
differential control.

## What ran

[observed] We rebuilt the Ibex3 fixtures from Rust revision
`3b2d0647aca335cf4da8cc4eff19e0099bf731fa`. Ultra’s fixture checker
accepted both modules and refused a changed bit and zero ranks in each.
For every function the harness compares the actual worker bytes with
the pinned Rust result. Those worker bytes are then the inputs to all
nine ordered combinations of portable, wide and split. The driver
checks source preservation, replies, both prefixes, unequal tails and
a short second destination with the first success still in the reply.

| Workload | Functions | Rows | Active bytes checked per combination |
| --- | ---: | ---: | ---: |
| Mini React Runtime | 66 | 3,808 | 243,712 |
| Sloppy React Dashboard | 47 | 3,133 | 200,512 |
| Total | 113 | 6,941 | 444,224 |

[observed] All four machine pairings also instantiate a [closed example](OneRow.lean)
in the Lean kernel. The worker addresses 24576 and 28672 become 18432
and 22528. The second of two identical functions commits, a newer issue
prevents commitment and shrinking only the second capacity yields no
proposal. [Other controls](Checks.lean.in) use distinct functions, a
cache miss, independent corruptions of both prefixes, wrong occurrence,
stale ticket, failed exit, dirty upper bits and forbidden overlaps.
In two edited images the interpreter must return success with the store
shifted by eight bytes. The driver never executes those edits natively.
There are six interpreter guards and 23 final axiom audits. The audit
also has to reject a deliberately unproved declaration.

[observed] In one fresh build the worker and receipts took 62.877 s.
K linking and proofs took 11.217 s. The entire replay took 75.09 s
wall time. macOS `time -l` reported 1,163,870,208 bytes maximum
resident set size. That figure includes build tools and does not
measure total concurrent memory or application working set. The
seven new Lean modules contain 943 lines, including the closed
instance and comments. The driver generates the final word proofs.

[inferred] This measures correctness and proof reuse. No runtime parity
or memory win follows. A private staging pass reads and writes another
444,224 active bytes each across these two workloads, excluding reply
traffic. Direct construction in an exclusively owned destination could
avoid this. Compare it against optimized Rust with identical ownership
and validation, Rust with a copy and shipping Rust. Include retained
generations, peak bytes, paired uncertainty and the consumer. Keep
shipping Rust in place.

## What the review changed

[observed] [Astra](../../../../../llp/reviews/0049-cells271.astra.md)
and [Neon](../../../../../llp/reviews/0049-cells271.neon.md) challenged
alignment, clobbers, partial failure and the case for copying. We
strengthened the grants and traces, checked x9 preservation for wide
and required an edited run to reach its return. On [second](../../../../../llp/reviews/0049-custody271.astra.md)
[review](../../../../../llp/reviews/0049-custody271.neon.md) we removed
the spurious same-address premise, added crossed-view controls and made
the successful and refused calls feed one publication rule. The reviews
preceded the final changes. Neither grants production authority.

[inferred] Keep the byte framing, checked calls and pre-judgment
equality. Revise the authoring interface. Four local equations still
encode specific block offsets and the stride. Name the cut points and
derive the local state transitions from the linked words. Reject an
unjustified read even when the final bytes match. The decisive next step
is to replace the assumed handoff by a checked transfer of a real
retained buffer, including refusal and release by its last reader.

## Reproduce

[observed] Apple Arm64, Apple Clang 21, Lean 4.36.0 via elan, Python 3,
Rust 1.97 and the Ultra fixture toolchains including Rust 1.99.1.
Use the [frozen K tools](../../tally/README.md#before-measurement).
Set `U` and `P` to local repositories containing the pinned Ultra and P
commits, `IBEX` to the Ibex3 repository and `KIT` to the tool directory.
The [driver](replay.py) takes its sources from committed objects. It
checks both K tool digests and all seven fixture digests. Run from this
directory. If a pinned bundle is available, skip its construction.

```sh
export PATH="$HOME/.elan/bin:$PATH"
export LASER_LEAN_CHECK="$KIT/laser-lean-check"
work=$(mktemp -d)
git -C "$U" archive 74a37aa2 ultra examples/rattle examples/ibex3/bytecode examples/direct | tar -x -C "$work"
python3 -B "$work/ultra/ibex/wire/rattle/bundle.py" --ibex "$IBEX" "$work/bundle"
python3 -Bu replay.py "$KIT/laser" "$P" "$U" "$work/bundle"
```
