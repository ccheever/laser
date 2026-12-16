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
