# Which packet guarantees survive the caller?

[LLP 0049.017.014](../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts),
December 20 development replay. Both compilers and both original
placements stay frozen. The [previous result](through.md) began
at the update procedure with the validator’s facts supplied.

The [mixed replay](projection/mixed.md) extends this scalar result to
the full validator and carries eligible calls through a linked P entry.
Numbers below refer to the initial replay.

## Where execution begins and ends

[observed] [Returned.publicCall](tally/Returned.lean) begins at word
zero of the linked K wrapper and ends at its actual RET to the supplied
link. It covers every packet with at most 63 keys and **every invalid
cut**, including a requested count larger than the available storage.
It needs the [layout](tally/Regions.lean), including disjoint packet,
result and stack regions. It derives the argument setup, two distinct
call destinations, return links, stack contents and the caller’s use
of the result. The success theorem transports the [O2 comparison](through.md)
for the counting work and the mathematical counts for the original
packet. It makes no comparison of complete O2 callers.

* A bad width reads no keys. A bad key reports the first offending
  index. Both errors preserve the packet even when the updater is
  absent. The success case counts duplicates modulo 2³².
* The result is read back from memory. The proof restores SP, X19–22,
  X29 and X30. After either outcome, cells outside the packet, 96-byte
  private stack and eight-byte report are unchanged. This last
  statement concerns final values. It alone says nothing about
  temporary accesses.
* The validator supplies a trace of bounded reads followed by its
  actual status writes. The theorem does not stipulate the exact
  sequence of scalar reads. Observing an invalid width precludes
  every such read. The scalar replay preserves all incoming events.

[observed] [PublicCall.check](tally/PublicCall.lean) separately
checks the caller against a validator **reply**. At 64 or more keys
with a valid width the validator still needs a proof connecting its
fragment certificates to a continuous run. On success the ordinary
updater also requires distinct extrema separated by more than three.
No extrema restriction applies on rejection. An abstract reply can
carry an arbitrary event list. Only a proof of the supplying procedure
can establish the provenance and cost of those events.

## What generalizes

[observed] [Direct](Direct.lean) is independent of packets. It checks
an actual decoded direct call, supplies X30, looks up a provider by
the actual destination and resumes with its returned state only if
the link agrees. The provider can itself execute calls. A missing
destination, failed execution or wrong return cannot resume the
caller. This is an explicit convention. The general rule forwards
the incoming state, including flags. The two K providers discard
flags on return. A portable ABI client should quantify over arbitrary
incoming flags when it cannot rely on them.

[inferred] Keep the direct-call rule and the public memory contract.
Revise how much proof work an author has to repeat. Replaying the
validator still requires naming its specific block boundaries. The
caller charges one step per call, each provider has its own budget,
and a larger validator budget preserves the result. This is no
aggregate instruction bound. The decoder, instruction interpretations,
word extraction, initialization, exclusive loan and host remain trusted.
No architecture-wide ABI or executable equivalence claim follows.
Rust remains in production.

## Replay and review

Run `python3 -B tally/cross.py` from this directory or supply the
[original two images](through.md#evidence) as a directory.
Two fresh runs each checked 148 axiom reports and 55 executable guards.
The live and saved runs took 83.14 and 99.08 seconds with peak RSS
624,918,528 and 617,807,872 bytes respectively under concurrent load.
The proof validates both linked placements and rejects a changed BL
target and a return through X19. Guards cover 0, 1, 9, 63, 64 and 65
keys, invalid first, middle and last keys, exhausted fuel, missing
procedures, changed links, saved values and an unrelated cell. At 65
the validator reads the first two keys and then all 65. An initial
oracle missed the two repeated reads. The revised check matches all
67 reads and the four written cells, and the full execution logs 315
events including one prior event. Mutations affect the interpreter
inputs only.

[observed] [Astra](../../../llp/reviews/0049-call266.astra.md) and
[Neon](../../../llp/reviews/0049-call266.neon.md) requested stronger
rejection coverage, boundary cases and explicit proof limits. After
revision, [Astra](../../../llp/reviews/0049-call266c.astra.md) asked
for zero reads on invalid width and [Neon](../../../llp/reviews/0049-call266c.neon.md)
challenged flag assumptions and missing ambient memory controls.
We exported the stronger read obligation, checked the whole example
validator log, poisoned an exterior cell and kept the limits above.
