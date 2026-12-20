# Reuse a packet proof through the linked return

[LLP 0049.017.014](../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts)
development replay. This extends the [ordinary update](bulk.md).
Both frozen placements of K and O2 and the [interpreter](Route.lean)
are unchanged. The new code lives in the proof library.

The [next experiment](caller.md) derives the interface from the public call.

## Result

[observed] [Framed.compare](tally/Framed.lean) now compares a
single uninterrupted K update from the frame save at word 0
through RET at 103 with O2’s `add_counts` from entry through its
own RET. The model observes the supplied link on each side. It checks
the result store, a stack reload pair and the stack pointer.
The earlier comparison stopped before the store.

The statement uses the caller’s contiguous packet of keys and
counts. On the [ordinary paths](bulk.md#what-changes-at-eight-keys),
assuming the caller supplies the interface below, it establishes

* the mathematical [packet update](tally/PacketView.lean) on the
  original packet, preservation of all keys and agreement with O2
  at every packet cell
* the exact final K word memory, consisting of the O2 memory
  overlaid with the updated private frame. The peer’s whole memory
  follows `Scatter.Result`, which leaves every untargeted cell alone
* the O2 transaction history embedded in K’s log, with the prior
  history, saves, result store and restores accounted for in order
* zero in X0 and in the caller’s temporary slot, and preservation
  of all modeled registers except X0 and X8–X12. This includes
  X19, SP and the low 64-bit D8 and D9 values.

[observed] The input includes the caller’s [layout](tally/Regions.lean),
a valid split length, agreement with the original packet at entry,
[validated arguments](tally/Slot.lean), the callee stack pointer
and temporary slot, the dispatch condition and matching O2 arguments.
A caller must prove those facts. For example, if the input under
validation may already have changed in a packet cell, agreement with
the original packet has to be re-established. The common argument
relation uses X0, W1, X2 and W3. The K stack spans 96 bytes in the
caller layout, of which the update itself reserves 16.

## Why this transfers

[observed] The inner proof ran under a policy with no successful
wide accesses or returns. The wrapper needs both. Replaying all
the loops under each new policy would duplicate the proof work.
[Extension.run](Extend.lean) instead requires a local condition for
each operation. Preserve every successful decode, read, store, call
and extension step including the exact next state. Keep the same
exits and stopping rule. Relate successful observations by a
client-supplied relation. For any code and fuel, a successful result
in the smaller model then implies a related result in the larger one.

A larger model may admit new operations. It may also succeed where
the original failed. In this example the smaller model rejects the
first instruction. Neither rejection nor the smallest sufficient
budget automatically transfers. The result uses the same model of
state and memory. Changing representation needs another argument.

[observed] The old exit is related to a [pause](Pause.lean) in
the larger model. That pause carries actual registers, flags and
memory to the following instructions. An [independent storage
lemma](tally/Framed.lean) moves the private cells through the update
when keys and destinations are disjoint from them. The proof reuses
[the existing layer rules](tally/Layers.lean). No instruction
decoder or compiler change was needed. The general extension took
74 lines. The packet client including tests took 498 more.

## Evidence

Run `python3 -B tally/cross.py` here with Lean 4.36.0, optionally
appending the directory with the original A and B images for live
extraction on Darwin. The runner checks both placements in each mode.
The two concrete theorems take no caller program parameter. Each uses
the recorded wrapper, validator, update and O2 images to instantiate
the interface. Each still supplies example registers and memory directly.

[observed] The first example has nine identical keys. The counter crosses
32-bit wrap and ends at seven. The test compares the full histories
to literal lists with 27 events on the O2 side and 38 on K, counting
an older event and two 32-bit cells per wide access. K succeeds at
80 interpreter steps and fails at 79. A second K execution with
64 alternating keys succeeds at 451 steps and fails at 450. These
checks caught an extra observation step in our initial test budget.

The second concrete theorem instantiates the caller interface with
65 keys at address 100 and five contiguous bins at 360. The
initial view differs from the callee memory at 4024, outside the
packet. The proof
establishes both extrema, 0 and 4, and validity of every key. Eight
groups and one final update give counts 2, 64 and 2 in bins 0, 1 and
4 from initial counts of one. The execution checks also compare 206
K events with 195 in O2 and test budgets 461 and 462 on K.

The kernel rejects swapped saves, swapped restores, a different
result store, a substituted read, a dropped read event and a
truncated wide store. It also rejects a return through X19. A policy can extend a decoder that recognizes
nothing. Removing a successful return decode fails the reverse
obligation. A changed stack adjustment leaves SP at 4024. A changed
return register transfers to 1024 with the original event history.
The mutations are confined to the model. We never execute a changed binary.

[observed] On December 20, both fresh replays passed 96 named
axiom audits and 43 executable guards each. We compared the proof
sources and driver from the isolated fixture replay with the working
tree byte for byte. With `/usr/bin/time -l` the live extraction
and replay took 51.60 seconds with peak resident size 578,633,728
bytes. The fixture run took 55.53 seconds with 592,969,728.

[observed] Twelve single-placement rechecks with dependencies built
used the [same edit](bulk.md#reproduce-and-challenge) as the earlier
comparison. The runs took 4.12–5.19 seconds with median 4.33 and
543,670,272–569,131,008 peak resident bytes. The Extend, Framed
and final single-placement modules were 1,553,184, 1,146,712
and 910,600 bytes. The runs overlapped other work. These timings
include Lean startup, checks and output. The larger proof and
test inventory makes this a poor proxy for a single incremental
edit. It is not a controlled overhead or author effort result.

## Assessment

[observed] [Astra](../../../llp/reviews/0049-frame265.astra.md)
flagged the uninstantiated caller, missing memory equation and
the value of a literal history. The first combined check also
rejected the unused program binder under warnings as errors.
[Neon](../../../llp/reviews/0049-frame265.neon.md) requested
a save refusal, a longer run and successful decode preservation
in place of equality of decoder functions. We incorporated these
changes and strengthened the register frame. On recheck
[Astra](../../../llp/reviews/0049-return265.astra.md) and
[Neon](../../../llp/reviews/0049-return265.neon.md) both requested
a genuine long-path witness. The 64-key execution uses a gap before
the bins and cannot do that job. We added the contiguous 65-key
proof, full peer memory relation and the additional controls above.
[Astra](../../../llp/reviews/0049-caller265.astra.md) and
[Neon](../../../llp/reviews/0049-caller265.neon.md) found no further
semantic blocker. We exposed the exact expected walk, used distinct
original and entry memories for the long example and proved that
changing the return register violates the epilogue obligation.
The first 93-audit runs predate those three final checks.

[inferred] **Keep** successful extension as a library rule. **Revise**
the integration boundary next. Require a caller proof to discharge
the entry conditions on the actual uninterrupted return path.
**Withdraw** any inference that a refusal in the smaller model
survives extension. Use an exact [transport](Transport.lean) when
that stronger condition is required.

This checks linked words under the modeled decoder and word memory.
It does not cover the two specialized dispatches, actual wrapper or
validator execution in this theorem, byte aliasing, CPU faults,
full architectural state, or source-to-machine correctness. The
frame belongs to K and O2 implements a leaf. Interpreter budgets
cannot compare native costs. The [existing Rust measurements](../../../llp/0049.017.014-machine-control-across-languages.research.md#frozen-counter-trial)
stand. Rust stays in production.
