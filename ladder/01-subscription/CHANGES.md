# Rung 1 — change tasks (applied to both arms by fresh authors)

Each task is given to an author as the request text and the acceptance
examples only, together with the arm's existing program and tests. Withheld
acceptance tests are run afterwards. The seeded-bug task plants the defect
in the base program before the author sees it; the planted edit is recorded
in `fixtures/seeded.md` (not shown to authors).

## T1 — feature: observe once

**Request.** Add `observe_once(client, query, listener)` (TypeScript:
`observeOnce`): like `observe`, but the registration closes itself after its
first delivered update, so the listener is called at most once. It returns
the same subscription type; calling `unsubscribe` on it after the first
delivery is harmless. **Acceptance.** (a) Observe once on `/rows`; deliver
two updates (seq 1, then seq 2) → one print, `listener_count == 0` after the
first; (b) a late response after the self-close is fenced; (c) `observe_once`
on a closed scope fails with `Closed`; (d) a once-registration and an ordinary
registration on the same query both receive the first update, in registration
order, and only the ordinary one receives the second.

## T2 — bug fix (seeded)

**Request.** Users report that when the server resends an update with the
same `seq` as the previous one (a benign duplicate), listeners are called
again. The specification says a response whose `seq` is not greater than the
last delivered `seq` is discarded. Find and fix the defect; add a regression.
**Acceptance.** Deliver (gen g, seq 5) then (gen g, seq 5) again → one print;
deliver (gen g, seq 4) → still one print; deliver (gen g, seq 6) → two prints.

## T3 — schema evolution: row versions

**Request.** Rows gain an optional version. The protocol line becomes
`row=KEY` or `row=KEY;v=N` (N a non-negative integer). A row carries
`version: Option<i53>` (TypeScript: `version?: number`), `None`/absent for the
old form. A line `row=KEY;v=` or `row=KEY;v=x` is a decode failure. All
existing tests must keep passing unchanged. **Acceptance.** (a)
`"seq=1\nrow=a;v=3\nrow=b\n"` delivers rows `[(a, Some 3), (b, None)]`; (b)
`"seq=1\nrow=a;v=x\n"` is ignored as a decode failure; (c) a listener that
prints each row's version prints `3` then `-` for the rows in (a).

Withheld acceptance (not shown): T1: a once-registration closed by scope
cancellation before any delivery leaves `listener_count == 0` and no print.
T2: (gen g+1, seq 5) after (gen g, seq 5) is discarded as stale generation
(unchanged rule). T3: `row=a;v=007` parses as version 7; `row=a;;v=3` is a
decode failure; a key containing `;` is not supported and is a decode failure.
