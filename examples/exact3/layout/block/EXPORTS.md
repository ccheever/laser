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
