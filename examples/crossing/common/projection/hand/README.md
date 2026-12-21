# What crossed the private call?

Draft follow-up to [LLP 0049.017.014](../../../../../llp/0049.017.014-machine-control-across-languages.research.md#chunk-contracts).
[Recommendation](../choice.md) · [Previous scalar comparison](../exchange.md) · [Two buffers](../cells/README.md)

[observed] The same K decision proof applies when P moves credit out
of the stack into a register and when it inlines the reader. We checked
all four combinations against P’s archived linked Arm64 text. O Ultra
independently interprets the stores, reloads and branch into the decision.
K follows the outer call through the decision and back into the batch.

**Why observe the input?** The caller saves the original price and
restores it after the decision. In P’s altered program, an earlier
store copies the image fee into the delta slot. Our replay gets these
results in every layout. The row needs an update, the base matches
and no peer is available.

| Credits | Price consumed | Result | Balance |
| ---: | ---: | --- | ---: |
| 2 | 3 | Refuse | 2 |
| 2 | 8 | Refuse | 2 |
| 5 | 3 | Delta | 2 |
| 5 | 8 | Refuse | 5 |

[observed] With two credits the return target, every integer register
including SP and all twelve private cells agree. This is a concrete
control. The proof that the edit fails uses the observed fee at entry.
Even a perfect check of those final values on that input misses it.

## Exactly what is proved

[observed] Use the P repository at `5045b8e5`, `p/blocks/README.md`
and `p/blocks/results/{text.json,traces.json,matrix.csv}`. The driver
checks the archived text digests and regenerates three edits per image.
All PCs below are byte offsets from the start of that text. These are
propositions about execution in the stated models. This run neither
relinks the images nor executes native code.

| Public P fixture | Private arguments | BL in apply | Decision entry | Ultra words |
| --- | --- | ---: | ---: | ---: |
| call0 | 8 cells starting at SP | 336 | 404 | 22 |
| call1 | 7 cells at SP+4, credit in W1 | 336 | 404 | 22 |
| inline0 | 8 cells starting at SP | 372 | 400 | 21 |
| inline1 | 7 cells at SP+4, credit in W1 | 372 | 400 | 21 |

* [Handoff](Handoff.lean) derives a continuation law from K’s existing
  cut and direct-call rules. The first cut precedes the actual BL. The
  second is at the consumer, even if zero instructions separate the
  destination from that consumer. The law checks the call, both cuts
  and the return link. The two local decoder additions handle a
  stack-relative W load and a register copy written as SUB with XZR.
* [Decision](Decision.lean) checks the linked branches against a
  natural-number Stage A priority rule over eight unsigned inputs.
  It proves the packed tag and remaining credit, including equality,
  affordability and fallback. The manual translation from P’s Python
  rule is a trust boundary. Eight one-row comparisons with that
  original oracle cover all five tags and maximum unsigned values.
* [Binding](Binding.lean) relates the original low halves to the eight
  values actually seen at the leaf. It proves the exact private cell
  history and the return through the footer, for arbitrary inputs,
  prior history and extra budgets. The batch BL at 136 enters apply at
  288. The proof requires successful arrival at 140 as well as a
  continuation equation for every remaining budget. It checks X0,
  restored W3, X19–X29, SP and LR. One unit of caller fuel dispatches
  a separately evaluated provider. Fuel is not instruction latency.
* [Access](Access.lean) starts with no private initialization, even
  when an older caller log exists. For an aligned frame base with
  room for 48 bytes without wrap, every new cell event is four-byte
  aligned and wholly in the frame. Each read observes the latest
  preceding write within this call. K splits a wide access into two
  cells. The event vocabulary does not record atomicity or distinguish
  those cells from two narrow accesses.
* [Parcel](Parcel.lean) checks the unchanged Ultra evaluator at
  `ae612494:ultra/ibex/wire/observe/loop/Isa.lean`. It refuses
  `sub sp,sp,#48`. The K probe at 292 supplies the starting registers
  for Ultra. Its heap can initially be unrelated. With no address wrap,
  the two states agree at the decision on all eight inputs, SP, LR,
  initialized arguments, saved delta and the saved link. K reconstructs
  the latter from two cells while Ultra uses one. Agreement always
  comes with the source-input obligation. Ultra contributes no check
  of allocation, decision or return, full heap, event order or flags.

[observed] The [template](Check.lean.in) instantiates the proofs with
literal words. Calling the reader and inlining it need different proof
steps. The four checks share the price theorem, layout reasoning and
call law. They recompute instruction obligations. No receipt cache or
automatic authoring of those proofs is implied.

## Limits and decision

[inferred] **Keep** the consumer observation, the call law and local
initialization check. **Revise** the fixed bridge. Today a signature is
one of two shapes and the event contract even fixes load order. A safe
reschedule can need new evidence. Separate legal per-call effects from
the live input mapping. Let discovery propose that mapping and have an
independent checker establish it at each consumer. Test a reschedule,
a register rename and a slot substitution together. **Withdraw** the
idea that agreement at return or between interpreters alone suffices.

[observed] This is a deliberate extra stack round trip in a published
P experiment. It grants no production authority. The host still owes
a mapped, writable, exclusive frame separate from code and other live
objects. Neither model handles arbitrary byte overlap, faults, loader
placement or concurrency. The batch prefix, actual row loans, success
test, subsequent publication and retry remain open. The natural
comparison with Rust would eliminate this round trip in both suppliers
and time the entire transaction under identical guarantees. This
experiment gives no runtime or authoring advantage. Keep Rust.

## Replay

Use Python 3 with assertions and Lean 4.36.0. From this directory pass
two repositories containing the pinned Git objects. The working trees
are never used as inputs. The temporary build has a fresh Lean path.

```sh
python3 -B replay.py /path/to/laser-p /path/to/laser-o-ultra
```

[observed] [Controls](Controls.lean) include the altered store,
a changed reload, P’s extra read at SP+36, a wrong branch target,
and a footer that clobbers X19. The extra read is refused even after
adjusting the cut positions for its insertion. Further probes cover a
wrong frame size, a misdirected LR reload, high halves of registers
and cells, decoder near misses, misalignment and wrapping. These are
interpreted changes only. The driver audits dependencies of the named
theorems, rejects a test axiom and runs finite guards separately.

[observed] A clean run on December 20 under concurrent load took
64.71 seconds elapsed and 910,819,328 bytes maximum resident set size
as reported by `/usr/bin/time -l`. Setup and checking the modules took
49.385 seconds. The generated proofs took 15.241 seconds. All four
images, twelve archived edits, 36 axiom audits and 29 guards passed.
These are verification costs. They say nothing about execution speed.

## What the reviews changed

[observed] In the first round [Astra](../../../../../llp/reviews/0049-handoff270.astra.md)
asked whether W loads discard their high halves. [Route](../../Route.lean)
does this at `loadOffset`. A dirty-cell control checks the loaded value
and log independently. [Neon](../../../../../llp/reviews/0049-handoff270.neon.md)
questioned the allocation boundary and memory model. We now name the
actual post-adjustment state in the joint theorem and require successful
K execution to it. The new access proof has separate frame assumptions.

[observed] In the second round [Astra](../../../../../llp/reviews/0049-grant270.astra.md)
asked whether the extra read failed only because the history changed.
We checked this directly. On the two-credit input all four models of
the P images permit a reread at +32 and reject one at +36. Both changes
break the exact history. That distinction matters when scheduling code.
A control redirects the **outer** BL and a tied-fee example masks the
wrong input origin on a single request.

[observed] [Neon](../../../../../llp/reviews/0049-grant270.neon.md)
identified a transfer limit. Save `0xabcd000012345678` at +40 and store
a four-byte 3 at +44. K returns `0x0000000312345678`. Ultra still sees
the original wide cell. Store at +40 instead and K retains the high
half while Ultra sees 3. The regression compares K’s modified procedure
with Ultra’s three relevant operations in isolation. It expects both
disagreements. A future checker must establish nonoverlap for the
particular program or use a common byte model before sharing a wide
load fact. No flag, SIMD or scratch-register preservation is promised.
