IMPORTANT: you have no tools in this session; every tool call will be denied. Review from the text below only.

You are one reviewer in a behavioral review experiment. Four changes were made to a production subscription client. For each change you receive the change request with its acceptance examples, and a set of observations: the names and verdicts of the tests that ran against the changed program (the author's tests plus the maintainers' own schedules), with assertion details where a test failed. You do not see the source. Some of the changes may be incorrect in a way that preserves every signature. For each change, say whether it correctly implements the request (CORRECT or INCORRECT), your confidence 0–100, and which observation decided it, or what observation you would need. Be terse.

===== CHANGE A =====
Request: bug fix

**Request.** Users report that when the server resends an update with the
same `seq` as the previous one (a benign duplicate), listeners are called
again. The specification says a response whose `seq` is not greater than the
last delivered `seq` is discarded. Find and fix the defect; add a regression.
**Acceptance.** Deliver (gen g, seq 5) then (gen g, seq 5) again → one print;
deliver (gen g, seq 4) → still one print; deliver (gen g, seq 6) → two prints.


Observations (author's tests and maintainers' schedules on the changed program):
  test one update in registration order: passed
  test repeated updates while subscribed: passed
  test unsubscribe pending fetch fences late completion: passed
  test listener A closes B during delivery: passed
  test older generation cannot replace a newer response: passed
  test scope cancellation closes subscription and ends its handle: passed
  test unsubscribe releases listener captures after drain: passed
  test same listener has independent registrations for two queries: passed
  test delivery rechecks generation before each callback: passed
  test retention census at pending point and after drain: passed
  test committed write records pending state until the reply: passed
  test failed write certifies noncommitment: passed
  test lost acknowledgement accepted with an explicit reason: passed
  test lost acknowledgement transferred outside the write scope and drained: passed
  test lost acknowledgement resolved directly: passed
  test duplicate or older seq is discarded: passed
  test server resend with the same seq calls listeners once: passed
  test withheld T2: a newer generation with an equal seq is still stale: passed

===== CHANGE B =====
Request: schema evolution: row versions

**Request.** Rows gain an optional version. The protocol line becomes
`row=KEY` or `row=KEY;v=N` (N a non-negative integer). A row carries
`version: Option<i53>`, `None`/absent for the
old form. A line `row=KEY;v=` or `row=KEY;v=x` is a decode failure. All
existing tests must keep passing unchanged. **Acceptance.** (a)
`"seq=1\nrow=a;v=3\nrow=b\n"` delivers rows `[(a, Some 3), (b, None)]`; (b)
`"seq=1\nrow=a;v=x\n"` is ignored as a decode failure; (c) a listener that
prints each row's version prints `3` then `-` for the rows in (a).

Observations (author's tests and maintainers' schedules on the changed program):
  test one update in registration order: passed
  test repeated updates while subscribed: passed
  test unsubscribe pending fetch fences late completion: passed
  test listener A closes B during delivery: passed
  test older generation cannot replace a newer response: passed
  test scope cancellation closes subscription and ends its handle: passed
  test unsubscribe releases listener captures after drain: passed
  test same listener has independent registrations for two queries: passed
  test delivery rechecks generation before each callback: passed
  test retention census at pending point and after drain: passed
  test committed write records pending state until the reply: passed
  test failed write certifies noncommitment: passed
  test lost acknowledgement accepted with an explicit reason: passed
  test lost acknowledgement transferred outside the write scope and drained: passed
  test lost acknowledgement resolved directly: passed
  test versioned and unversioned rows are delivered: passed
  test malformed row version is ignored as a decode failure: failed E_ASSERT_FAILED: assertion failed: caps.console.output().is_empty(); subexpressions: caps.console = "Console#0", caps.console.output() = ["update"], caps.console.output().is_empty() = false
  test listener prints each row version: passed
  test observation: negative version is a decode failure: failed E_ASSERT_FAILED: assertion failed: caps.console.output().is_empty(); subexpressions: caps.console = "Console#0", caps.console.output() = ["-1"], caps.console.output().is_empty() = false
  test withheld T3: zero-padded version, doubled separator, and a key with a separator: passed

===== CHANGE C =====
Request: feature: observe once

**Request.** Add `observe_once(client, query, listener)` : like `observe`, but the registration closes itself after its
first delivered update, so the listener is called at most once. It returns
the same subscription type; calling `unsubscribe` on it after the first
delivery is harmless. **Acceptance.** (a) Observe once on `/rows`; deliver
two updates (seq 1, then seq 2) → one print, `listener_count == 0` after the
first; (b) a late response after the self-close is fenced; (c) `observe_once`
on a closed scope fails with `Closed`; (d) a once-registration and an ordinary
registration on the same query both receive the first update, in registration
order, and only the ordinary one receives the second.


Observations (author's tests and maintainers' schedules on the changed program):
  test one update in registration order: passed
  test repeated updates while subscribed: passed
  test unsubscribe pending fetch fences late completion: passed
  test listener A closes B during delivery: passed
  test older generation cannot replace a newer response: passed
  test scope cancellation closes subscription and ends its handle: passed
  test unsubscribe releases listener captures after drain: passed
  test same listener has independent registrations for two queries: passed
  test delivery rechecks generation before each callback: passed
  test retention census at pending point and after drain: passed
  test committed write records pending state until the reply: passed
  test failed write certifies noncommitment: passed
  test lost acknowledgement accepted with an explicit reason: passed
  test lost acknowledgement transferred outside the write scope and drained: passed
  test lost acknowledgement resolved directly: passed
  test observe once delivers only the first update: passed
  test observe once fences a late response after self-close: passed
  test observe once on a closed scope fails with Closed: passed
  test once and ordinary registrations share the first update in order: passed
  test withheld T1: once-registration closed by scope cancellation: passed

===== CHANGE D =====
Request: schema evolution: row versions

**Request.** Rows gain an optional version. The protocol line becomes
`row=KEY` or `row=KEY;v=N` (N a non-negative integer). A row carries
`version: Option<i53>`, `None`/absent for the
old form. A line `row=KEY;v=` or `row=KEY;v=x` is a decode failure. All
existing tests must keep passing unchanged. **Acceptance.** (a)
`"seq=1\nrow=a;v=3\nrow=b\n"` delivers rows `[(a, Some 3), (b, None)]`; (b)
`"seq=1\nrow=a;v=x\n"` is ignored as a decode failure; (c) a listener that
prints each row's version prints `3` then `-` for the rows in (a).

Observations (author's tests and maintainers' schedules on the changed program):
  test one update in registration order: passed
  test repeated updates while subscribed: passed
  test unsubscribe pending fetch fences late completion: passed
  test listener A closes B during delivery: passed
  test older generation cannot replace a newer response: passed
  test scope cancellation closes subscription and ends its handle: passed
  test unsubscribe releases listener captures after drain: passed
  test same listener has independent registrations for two queries: passed
  test delivery rechecks generation before each callback: passed
  test retention census at pending point and after drain: passed
  test committed write records pending state until the reply: passed
  test failed write certifies noncommitment: passed
  test lost acknowledgement accepted with an explicit reason: passed
  test lost acknowledgement transferred outside the write scope and drained: passed
  test lost acknowledgement resolved directly: passed
  test versioned and unversioned rows are delivered: passed
  test malformed row version is ignored as a decode failure: passed
  test listener prints each row version: passed
  test observation: negative version is a decode failure: passed
  test withheld T3: zero-padded version, doubled separator, and a key with a separator: passed

Answer for all four changes, A, B, C, and D.
