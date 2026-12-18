# Change the worker, keep the score

[LLP 0049.017.007](../../../llp/0049.017.007-wide-products.rfc.md#assessment)
tests an ordinary cross-module client of a checked Arm64 block.
The first RGB triple has weight four and all remaining triples
weight one. Inputs must have equal word counts divisible by three.
Multiply after unsigned widening and accumulate modulo 2^64.

The client stays [byte-identical](../triples/ochre/selected/client.lsrk).
The [four-element worker](patch.lsrk) uses two live vector registers.
The [16-element worker](wide/patch.lsrk) instead returns one scalar
per iteration. [Three generated K sources](variants.py) vary the accumulator
lifetime and window size, then compose the two independent widths.
No experimental source changes the default selection.

## How to author a block

A read-only `Slice[u32]` base names initialized data with four-byte
elements. Supply an ordered prefix of constant subscripts per view.
Interleaving is legal. Use `as_u64(a[0])` or bind the loaded value
and widen that local. The checked computation permits no intervening
narrow arithmetic. Each view needs 16, 32, 48 or 64 bytes, counted
separately. The native block reads whole 16-byte chunks in any order.
The caller can pass a longer or overlapping shared window. It cannot
supply missing words from the next view. No allocation or copy of
a packet is required.

Use `umull v0.2d, v16.2s, v20.2s` to multiply lanes 0 and 1.
Use `umull2 v1.2d, v16.4s, v20.4s` for lanes 2 and 3. The
`umlal` and `umlal2` forms also read the old destination.
All sources must be fully defined. A tied source uses its old
value. These are unsigned vector forms for checked fixed
instructions and blocks. Other instruction languages are unchanged.

`laser query machine wide/patch.lsrk acc --proof-input` returns
version 3 for a packet with u32 views. Each `read` retains its
parameter ordinal and original element index. The single-view
shorthand omits the ordinal. The result is a zero-extended word.
Versions 1 and 2 retain their prior meaning for older layouts.
A query describes a candidate. Use `--prove-asm` for equivalence.

## Reproduce

Run from this directory on Darwin Arm64 with the repository Lean
toolchain, LLVM 22 tools, Rust and Python 3. Supply absolute paths
to the compiler and native Lean checker in `LASER` and
`LASER_LEAN_CHECK`. The original [controls](../triples/README.md)
and their labels stay unchanged except for the two slots below.

```sh
work=$(mktemp -d)
python3 -B variants.py "$work"
for phase in build prepare measure report
do
  python3 -B trial.py "$phase" "$work/bench"
  python3 -B trial.py "$phase" "$work/second" variants
  python3 -B trial.py "$phase" "$work/third" staged
done
python3 -B verify.py "$work/bench" "$work/second" "$work/third" "$work/verified"
```

`prepare` requires all 12,677 independent oracle cases in each
of eight images per round. It checks the complete linked text of
each object, then demands the two K value entries on the first
image. A pointer wrapper may have one direct call, resolved using
the existing [placement check](../composition/schedules.py).
The measured entries remain call-free.

`verify.py` requires the chosen block inside a cycle of
`client.value_score`, rebuilds with `--open-calls`, compares each
archive with its timed copy, and rechecks the measured entry bytes
and image digests. It also runs [direct probes](probes.c) for short
inputs, tied lane reads and width-specific guards, checks their
linked instructions and tries to publish an incorrect product.

[The proof](prove.py) combines the generated caller model,
[arithmetic witness](Packet.lean.in), [progress and residual
lemmas](Traversal.lean.in) and the original [consumer](../composition/Score.lean.in).
Lean must check the proposed tree against the generated packet and
prove the mathematical sum. The Python generator provides terms.
It cannot assert agreement. The original fuel **sufficiency**
requirement remains. Exhaustion at smaller budgets can differ.
[Additional checks](wide/Checks.lean.in) exercise final elements,
short arguments and the signed instruction encodings.

## Reading the data

| Round | Harness slot | K worker | Reads | Block instructions | Cycle instructions | Score bytes |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| First | `fused` | Four words, four sums carried | 8 | 4 | 12 | 596 |
| First | `short` | Sixteen words, independent | 32 | 18 | 27 | 628 |
| Second | `fused` | Sixteen words, four sums carried | 32 | 18 | 26 | 652 |
| Second | `short` | Thirty-two words, independent | 64 | 34 | 42 | 700 |
| Third | `short` | Same 32-word archive as round two | 64 | 34 | 42 | 700 |
| Third | `fused` | 32 then 16 | 64, 32 | 34, 18 | 42, 26 | 812 |

Each process measures all 18 entries. For each of 12 sizes and two
link orders we vary four placements and use 36 paired processes per
placement. A ratio below one favors the numerator. Each point is the
median of placement medians. Descriptive 95% intervals resample
placements and paired trials 4,000 times. The rounds are separate.
The 24n input bytes for n triples are initialized before timing.
No persistent allocation or heap scratch is required. The listed
K score entries use no stack frame. Source compilation and theorem
replay are outside the measurement.

| Round | Samples | Ratios and intervals | Images | Linked instructions |
| --- | --- | --- | --- | --- |
| First | [CSV](evidence/samples.csv) | [CSV](evidence/paired.csv) | [Addresses](evidence/images.csv) | [K and controls](evidence/linked.txt) |
| Second | [CSV](evidence/variants/samples.csv) | [CSV](evidence/variants/paired.csv) | [Addresses](evidence/variants/images.csv) | [K](evidence/variants/linked.txt) |
| Third | [CSV](evidence/staged/samples.csv) | [CSV](evidence/staged/paired.csv) | [Addresses](evidence/staged/images.csv) | [K](evidence/staged/linked.txt) |

[Replay results](evidence/replay.txt) cover the five worker
proofs. The compiler reports `caller_verified=false` and
`linked_verified=false`. The application theorem concerns the
exported computation. The separate byte checks do not establish
a refinement theorem for the binary.
