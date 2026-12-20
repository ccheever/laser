# The ordinary packet update across two machine schedules

Development replay for [LLP 0049.017.014](../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts)
and the [frozen challenge](tally/README.md). This extends the
[scalar comparison](cycles.md) without changing the interpreter,
compiler, entries or production selection. The [next replay](through.md)
extends this result from the first K instruction through return.

## What changes at eight keys

[observed] K processes eight keys at a time, then up to seven more
in a separate loop. O2 counts one at a time. The old scalar comparison
at eight keys compared no K updates to eight O2 updates. The new
[theorem](tally/Bulk.lean) starts before K chooses its path and
carries all eight writes into the remainder. At nine keys a repeated
destination must see its eighth increment before the ninth.

| Region checked in each linked placement | First word | Last observation |
| --- | --- | --- |
| K ordinary update | 1, after the frame save | Before 100, the result store |
| O2 add_counts | 0, procedure entry | Return to X30 |

[observed] `Bulk.matchUpdates` proves that both runs agree on every
memory word and on the entire ordered event history, including
earlier events. Each key contributes two reads and a write.
[Scatter.Result](tally/Scatter.lean) counts occurrences of each
original destination, including repeats, with 32-bit wrap on update.
The original destinations and [storage conditions](tally/Frame.lean)
remain usable. `Bulk.complete` preserves K registers outside X8–X12.
The scalar loop alone has a smaller scratch set.

The two executions share initial memory and history, X0 and X2
(addresses), W1 (length) and W3 (bin count). Unused upper halves,
scratch registers, flags and links can differ. `Rights` requires
nonwrapping spans with keys ending at or before bins and each key
in range. It establishes storage validity and separation. It does
not confer exclusive ownership.

[observed] `Bulk.below` includes every such input of length below
64. At 64 or above, `Bulk.classified` identifies the exact ordinary
dispatch routes from the linked words. This includes reversed or
out-of-range extrema that fall back to ordinary counting. For valid
ordered extrema, equal endpoints take word 7 and unequal endpoints
up to three apart take word 22. These specialized paths are excluded.
We do not assume the supplied extrema describe the actual keys.

## What a proof author can reuse

[observed] The two rules in [Span.lean](Span.lean) have no packet,
instruction or register constants. They work over [Route](Route.lean).

* `Cycle.span` joins any positive number of equal-cost transitions
  under an indexed invariant. First use it to join eight cells at distinct
  program counters. Then use it for all groups, revisiting the same
  guard. The remaining fold in `Pending` says that finishing from
  the actual new memory and log produces the original target. It
  composes both kinds of repetition with the scalar loop.
* `Cycle.resume` takes a bounded dispatch probe and a proved
  continuation. It retains the actual prefix cost existentially,
  including a zero-cost cut. It preserves success at all sufficient
  budgets and failure one unit short. A cut alone cannot prove
  progress. The [cycle rule](Cycle.lean) still requires positive edges.

[observed] For length n, let m be n modulo 8. From word 30 the
interpreter needs three setup steps, 54 per group and the scalar
budget (3 for zero remainder, otherwise 9m + 5). The small path
starting at 87 owes just the scalar budget. A zero-bin exit owes
one observation. `complete` adds the actual dispatch cost, at most
nine, to the applicable amount. `Matches` uses the sufficient upper
bound. O2 uses 8n + 5. None of these are processor timings.

## Reproduce and challenge

Run `python3 -B tally/cross.py` here with Lean 4.36.0. Append the
directory with the original A and B executables to compare extracted
words with the records on Darwin. The checker compiles dependencies
in a fresh directory. The two images must have distinct identities
and both functions must have distinct addresses across placements.
A failed check of a deliberately unproved axiom is required.

[observed] Both layouts passed a 16-length grid through 257 keys,
including 7/8/9, 15/16/17 and 63/64/65, checked against an independent
alternating-key calculation. A 257-key witness satisfies the premises.
Additional cases cover zero bins, reversed extrema, high halves,
boundary repeats, previous history and wrap. In memory only, reversing
the group branch ends a 16-key update after eight. Shifting a load
updates the wrong bin. Exchanging equal-valued loads preserves the
two observed counts and event length but reads keys out of order.
Lean rejects each altered block certificate and a changed dispatch.
The unchanged binaries were only read for extraction.

[observed] Before the [return extension](through.md), both live
and fixture runs passed 65 named axiom audits
and 35 guards each on 20 December. The live run took 24.72 seconds
and peaked at 565,755,904 resident bytes. Fixture replay took 26.30
seconds and peaked at 558,940,160 bytes. These are individual
`/usr/bin/time -l` runs under concurrent load. Peak sizes are
per process. The original and sensitivity `bind.py` replays also
passed all 29 statements and refusal tests for each layout. The
`producer.py` replay passed 58 statements and 114 controls per
image across the original and sensitivity layouts.

[observed] With dependencies built we repeated the [scalar edit
test](cycles.md#evidence), alternating the generated proof and
a change to scratch and link values in negative witnesses three
times per placement. Twelve fresh Lean processes compiling one
placement, including controls and module output, took 2.61–6.73
seconds with median 3.10. Peak resident sizes ranged from 530,759,680
to 551,993,344 bytes. The Span, Bulk and final image modules were
164,576, 1,316,056 and 558,184 bytes, including definitions.
The [older](cycles.md#evidence) median was 1.255 seconds. This
larger check has more proof and test work. This is a development measurement. Concurrency changed,
the timing includes startup and controls, and the edits do not
measure discovery or fresh algorithm authoring. This small trial
does not qualify for the [paired overhead comparison](directions.md).

## Reviews and decision

[observed] [Astra](../../../llp/reviews/0049-bulk264.astra.md) asked
for a converse to dispatch, negative replay controls and explicit
image comparisons. [Neon](../../../llp/reviews/0049-bulk264.neon.md)
challenged the entry fuel. We added `classified`, `resume` and
`complete`. Both dispatch probes remain because the original exits
differ. The initial concern about Python optimization was resolved
by running the original checker. Its imports already refuse `-O`.
We also made both image comparisons explicit. A mismatched peer
record failed on each placement. Duplicating either image identity,
either procedure position or the placement label failed separately.

[observed] On recheck [Astra](../../../llp/reviews/0049-joined264.astra.md)
requested the kernel rejection of swapped loads and distinct placement
checks. [Neon](../../../llp/reviews/0049-joined264.neon.md) requested
a width-aware interface. We implemented both and exercised different
upper halves on both scalar arguments. In the final
[Astra](../../../llp/reviews/0049-width264.astra.md) and
[Neon](../../../llp/reviews/0049-width264.neon.md) round neither
found a semantic blocker. We added two controls. The exchange must
match every event after swapping exactly two key reads, and a
one-sided duplication must differ from it. Changing just the upper
half of either address breaks the argument relation.

[inferred] **Keep** both generic rules and the width-aware contract.
**Revise** the authoring cost. The shared addition is 48 lines.
The packet proof and controls occupy 456 more, before image binding.
A new schedule still needs local register, pointer and progress facts.
A good next test is to reuse a region proof when a caller admits
additional operations for its own frame, with no new instruction
knowledge in the verifier. **Withdraw** full-width scalar equality
as a requirement of the ordinary comparison.

This proves a statement about extracted words under the specified
decoder and word memory. It does not connect the caller, K result
store or epilogue, or establish byte aliasing, faults, CPU fidelity,
source lowering, fresh authorship or native parity. The [Rust timings](../../../llp/0049.017.014-machine-control-across-languages.research.md#frozen-counter-trial)
are unchanged. Rust remains in production.
