# Block alignment

The stable interface in [shared/alignment.lsrk](shared/alignment.lsrk)
belongs to layout/block. Import every name used by the caller.

```text
from "alignment.lsrk" import LbAlignmentDispatch, lb_alignment_for, lb_alignment_configure, lb_alignment_slot
```

| Name | Contract |
|---|---|
| `LbAlignmentDispatch` | A copyable record with one field `tag: u32`. Zero omits alignment. One installs the block rules. It owns no pointer or arena loan. |
| `lb_alignment_for(factory: u32)` | Return a fresh dispatch record for a factory in 0 through 6. Only factories 5 and 6 install the rules. |
| `lb_alignment_configure(edit rules: LbAlignmentDispatch, factory: u32)` | Replace the registration, including when the next factory omits the rules. Same precondition. |
| `lb_alignment_slot(rules: LbAlignmentDispatch, request: u32)` | Return 1 for block justification, 2 for a positioned child and 3 for an offset. Return zero for an omitted operation and 0xffffffff for an unknown tag or request. |

The record is passed by value or edited in its caller. Changing the
layout will require a new type. [The sibling test](shared/test.lsrk)
exercises all registrations and invalid inputs. The original 34 records
in shared.lsrk keep their published layouts.

## Factories for layout/corpus

Vendor [shared/block_factory.lsrk](shared/block_factory.lsrk),
[shared/alignment.lsrk](shared/alignment.lsrk) and the frozen owner
[shared.lsrk](shared.lsrk) as siblings of layout/api's
[frames.lsrk](vendor/layout/api/shared/frames.lsrk) and
[factories.lsrk](vendor/layout/api/shared/factories.lsrk). The API
snapshot is recorded [here](vendor/layout/api/shared/SNAPSHOT).
Keep only one copy of each type in a graph. The names and field order
of these public records are stable. [The consuming test](shared/block_factory_tests.lsrk)
shows the imports and exercises the registry.

| Rust | K record and operation |
|---|---|
| BlockFrame, MeasuredBlockFrame | `LbBlockFrame` and `LbMeasuredBlockFrame` live in each `LbBlockInstance`. `lb_register_factory` installs a binding in the API registry. `lb_create_frame` answers the active `LaFactoryCall` and pushes a fresh instance into the caller's arena. |
| ButtonFrame | `LbButtonFrame` wraps block, flex or grid. `lb_block_request` creates an `LbBlockRequest`. Set button to 0 for absent, 1 for present without fitting, 2 for present with fitting. `lb_button_measured` consumes a width, restarts the inner frame and selects min-content or a final fixed width in `fitted`. Release the measurement fragment after reading it. |
| ClampFrame | `LbClampFrame` wraps the block inside the button. `lb_corpus_registration` captures the per-job clamp sizes handle, font service, balance, alignment and debug switch in `LbRegistration`. A sizes handle of 0xffffffff disables wrapping. Otherwise every block gets a wrapper, including descendants with zero lines. Intrinsic and fixed block-size offers suppress the local limit. |
| BlockRule | `LbBlockRule` tags follow Rust order, 0 through 19. Tag 15 carries PlaceRule 0 through 20. `lb_rule_code` converts to block kernel codes 1 through 19 or 32 through 52. Zero means invalid or no omission. `lb_block_omit` selects or clears a debug omission and rejects invalid edits. `lb_block_enabled` checks a rule against the copied policy. |

Use operation 1 for the ordinary registry entry. Operations 2 and 3
omit places and inline respectively. Operations 4, 5 and 6 use measured
leaves, adding block alignment at 5 and out-of-flow export at 6.
`lb_block_registration` yields each policy. Operation 7 uses the
configured service index in the registration arena. Apply the no-fit,
no-clamp and no-alignment switches before building its inputs.
The available tags are definite, min-content and max-content in order.
Use the signed definite width in `inline_size`. Row zero is valid.

Begin with `la_factory_begin` and supply the question's space or
intrinsic handle in its frame. A false creation leaves the call and
instances untouched. Read the resulting stage on success. Stage 4
carries a one-based continuation, indexing the instance at token minus
one. Stage 2 after decline selects the ordinary operation. Stage 0
means unlinked. Delegate columns to its own factory and dispatch
non-block button interiors by `input.solver`. Measured leaf questions
belong to the API leaf provider. A measured **block** still uses solver 0.

## Live solver for layout/api

Use the factory files above, [shared/block_step.lsrk](shared/block_step.lsrk)
and the API owner's `layout_job.lsrk`, `layout_walk.lsrk` and `solvers.lsrk`.
For cold inline also vendor [shared/block_cold.lsrk](shared/block_cold.lsrk)
and the owner's `cache.lsrk` and `pages.lsrk`. The
[vendored API files](vendor/layout/api/shared) are byte copies.
This dependency runs from the optional solver to the API. The job
module can still build without the block solver.

1. Keep one pair of `Arena[LbBlockInstance]` and `Arena[LbBlockLease]`
   for the job. Keep the node arena, lowered inputs and fragment arena
   live until the walk finishes. `lb_block_box` constructs an `LbBlockBox`
   for a node key, style handle and span of `LbBlockLink` rows.
   Set its resolved `LbMetrics`, direction and own intrinsic range.
   `lb_block_link` takes a generation-bearing child key and distinct
   normalized layout and intrinsic handles. Supply its resolved logical
   margins and justification. Keep this ordered input immutable across
   polls. Include only visible in-flow children.
2. For an unbound block from `la_layout_poll`, pass the loan, registry
   bindings and block request to `lb_block_open`. Zero refuses the
   operation. Save a positive token for this turn and pass it back in
   `la_layout_reply`. On resume use `offer.call.frame.continuation`.
   `lb_block_current` checks the ticket, session, generation, job, tree,
   arena, depth, question, style and span before either operation.
3. Call `lb_block_step` for the ordinary or measured **inner** block.
   A successful turn produces a `LaSolverReply`. Commit that reply once
   with `la_layout_reply` and the original remaining budget. The job
   charges a unit. On a failed commit retry the same reply. A rejected
   loan produces no reply. Init reserves the parent's edge span, so
   nested subtrees may finish between siblings. The frame asks for a
   child, consumes its result on the next poll and publishes the parent
   after the last child. Intrinsic questions produce a min/max answer
   without constructing a fragment. See the [nested job and intrinsic
   tests](shared/block_step_tests.lsrk).
4. For an eligible nonprovisional plain horizontal block, pass an open
   `LaSolverTurn` in mode 2 to `lb_block_cold`. This also accepts mode 2
   after an inline decline. Lend the API's page slots and words from
   the same session and fragment arena. Each link carries the cache
   slot, epoch and optional version (zero opens a new read). A layout
   cache hit must match solver, normalized space, epoch and child node.
   All children must hit. The operation closes the turn. For Finish
   commit with `turn.left`. For Decline use ordinary step on the same
   ticket. A false return rejects the loan or reports storage failure.
   The [cache consumer](shared/block_cold_tests.lsrk) demonstrates
   replacement, fallback and a hit on fragment zero.

The owner of the lowered inputs still resolves styles, text, floats,
positioned children and wrapper passes before supplying the in-flow
span. The registered wrappers expose their state to that owner. The
API's five-field fragment carries geometry and child edges. It cannot
carry the corpus line, glyph, baseline or scroll records. Keep those
payloads with their own services. The cold operation declines a missing
child cache entry and lets the normal job ask its provider.
