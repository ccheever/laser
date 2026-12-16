# Stable model K interfaces

Vendor [model_protocol.lsrk](shared/model_protocol.lsrk) from
`examples/exact3/model/shared/` unchanged. It has no dependencies. For a
direct view into a K model session, copy [model_session_view.lsrk](shared/model_session_view.lsrk)
beside it. Import each name from the file that declares it. The names,
field order, widths and tag values below are fixed.

| exact-engine-api reexport | K representation | File to vendor |
|---|---|---|
| CapabilityInfo | `ModelCapabilityInfo`, 40 bytes aligned to 8 | `shared/model_protocol.lsrk` |
| Ticket | `u64`, including zero and the maximum value | `shared/model_protocol.lsrk` |
| Verdict | `u32`, tags 0 through 21 in Rust declaration order | `shared/model_protocol.lsrk` |
| Current model session, generation and last verdict | `ModelTurn`, 24 bytes aligned to 8 | `shared/model_session_view.lsrk` and `shared/model_protocol.lsrk` |

## Using engine metadata

```k
from "model_protocol.lsrk" import ModelCapabilityInfo, model_info_set, model_info_find, model_verdict_accepted, model_verdict_delivered
```

`ModelCapabilityInfo` holds `ticket`, `session`, `generation` and `owner`
as u64 at byte offsets 0, 8, 16 and 24, then `kind` and `recovery` as
u32 at offsets 32 and 36. Copy these fields from the engine's info
result. The caller owns the copy. Keep the engine capability for replies
and cancellation. An Apple ID orders notices only. Never derive a ticket,
owner, session, generation or verdict from it.

- `model_info_set(edit info:, ticket:, session:, generation:, owner:, kind:, recovery:)`
  replaces the whole value. Invalid pairs return false and leave it unchanged.
  OneShot uses (0, 0), Subscription (1, 0), Durable Idempotent (2, 0)
  and Durable Unknown (2, 1). `model_info_durable(info:)` tests the class.
- `model_info_find(rows:, session:, ticket:)` borrows a slice and returns
  the first matching u32 index or `rows.len`. Recheck after editing the list.
- `model_verdict_valid(verdict:)` checks the range. The [tag table](shared/tests/verdicts.tsv)
  lists Rust name, tag and delivered bit. Each name has a zero-argument
  `model_verdict_*` function in snake case. Advance Apple's publication
  sequence only for `model_verdict_accepted()`. The broader
  `model_verdict_delivered(verdict:)` also includes CommitRefused and ReplyRefused.

## Reading a model_session loan

```k
from "model_protocol.lsrk" import ModelTurn
from "model_session_view.lsrk" import model_current_turn, model_issued_info
```

Borrow the live u64 slice maintained by `model_session` between calls.
These readers depend on that private layout. Use the matching model
revision and keep the live slice separate from the outputs. They do
not validate arbitrary input as a session.

- `model_current_turn(live:, edit turn:)` reads the current session and
  generation (u64 at 0 and 8) and the latest recorded verdict (u32 at 16).
  Before the first record, the verdict is 0xffffffff, outside the tag range.
- `model_issued_info(live:, ticket:, edit info:)` reads the issuing session,
  generation and owner for a retained ticket. These can differ from the
  current turn after reload or restore. A missing ticket returns false.
  Both readers leave the destination untouched on failure, including after close.

[The importing client](shared/tests/client.lsrk) exercises both files.
`bash check.sh` stages the three files together, compares live reads
with Rust and runs the client on native, Pilot and Wasm. Publication
covers the same six Apple files (2,796 lines) for all three types.
Apple adoption is tracked separately.
