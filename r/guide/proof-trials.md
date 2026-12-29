# Bounded progress and byte-write trials

These experiments implement the tests in [LLP 0068.031.001](../../llp/0068.031.001-proof-only-progress.rfc.md#trial)
and [LLP 0068.031.003](../../llp/0068.031.003-heap-writes.rfc.md#trial).
Run `python3 -B r/tests/proof_trials.py` from the repository root with CBMC
installed. The test uses a private temporary proof cache. Add `--ibex PATH`
to compare old and new questions on the independently supplied Ibex S source
entry point. No consumer checkout is modified.

[observed] The progress proof tries individual word orders and lexicographic
pairs among the first eight changed words. A pair has a fixed priority and
fixed directions. Either the first word progresses strictly, or it stays
identical and the second progresses strictly. Both priorities are tried.
there are at most 224 pair candidates, independent of loop size. Every
candidate is a separate assertion across all continuing paths. Combining
the candidates with an OR would incorrectly accept a cycle that changes
its priority between turns.

[observed] The snapshots precede the modeled turn. `continue` joins its
proof tail; `break`, `return`, and a false next condition leave it. The
usual checked `keep` facts still have to hold initially and after a turn.
The finite signed or unsigned word domains make a strict fixed order
well founded. Wrapping is allowed only when the complete rank still
progresses. No runtime guard or proof annotation is added. The regression
test uses the ordinary solver classification with both ranking generators.
The [frozen compiler comparison](../../llp/0068.031.001-proof-only-progress.rfc.md#wider-comparison)
records identical ARM64 objects for the public walk example.

[observed] The resetting traversal, reversed-priority signed counter and
early-exit traversal, plus the public walk, close only with the new pairs. Stuttering, alternating
(0,1)/(1,0) through `continue`, a branch without progress and a wrapping
counter pair remain open. The test also retains ordinary single-counter
and product-order successes. These examples establish a bounded capability,
not an Ibex speedup or a proof of wrapped dictionary search.

[observed] `tests/heap_writes.lsrr` implements an executable little-endian
32-bit store/load library in ordinary S over a 64-byte record. This is
already an abstract array to `stops`, rather than a collection of 64 concrete
solver cells. The pure store returns an updated value, so the existing
verifier sees its body. Five laws prove read-after-write, an arbitrary
non-overlapping four-byte read, two adjacent unaligned fields, first/last
valid positions and widened interval endpoints. The first four laws run
with arbitrary bytes and stored words. Changing the stored byte or removing
the non-overlap premise breaks a law in actual execution. Unknown editing
calls and overlapping aliases retain open proof obligations.

[observed] The interval endpoint helper widens operands before addition:
`end32(0xffff_fffe, 4)` is `0x1_0000_0002`. This arithmetic fact is separate
from the 64-byte storage model. An actual `u8[0x100000000]` heap with a
cast-based store at its last four bytes still cannot prove preservation of
byte zero. The existing proof deliberately forgets that relationship.
There is no bridge from this bounded value model to Ibex's mutable heap,
no trusted heap axiom, and no claim about arbitrary word casts. Copying a
64-byte value is also not a replacement for in-place writes to gigabytes.

[inferred] Keep the bounded rank improvement if the paired consumer controls
show no lost proofs and acceptable cost. Keep the byte-library laws as
executable evidence, and revise any proposal that claims they solve the
large mutable heap. A more useful large-heap representation remains open.

[observed] The [paired observations](../tests/proof_trials.evidence.json)
cover seven unchanged Ibex questions, three old/new pairs each. All open
obligation sets stayed identical. The median of their median time ratios was
0.987. Per-function ratios ranged from 0.963 to 1.078. These shared-machine
wall observations are a cost control, not evidence of a speedup. The
allocation question retained nine open checks and the wrapped dictionary
probes retained theirs. No new proof of an actual Ibex function was obtained.
The focused suite took 10.62 seconds and macOS reported a maximum resident
set of 59,965,440 bytes. This excludes the combined cost of simultaneous provers.
