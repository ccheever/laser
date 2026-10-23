# Change request

You are changing the subscription client in ./ts (src/client.ts, src/harness.ts, test/client.test.ts). The program is in production; keep every existing test passing and add tests for the acceptance examples.

## T1 — feature: observe once

**Request.** Add `observeOnce(client, query, listener)` : like `observe`, but the registration closes itself after its
first delivered update, so the listener is called at most once. It returns
the same subscription type; calling `unsubscribe` on it after the first
delivery is harmless. **Acceptance.** (a) Observe once on `/rows`; deliver
two updates (seq 1, then seq 2) → one print, `listener_count == 0` after the
first; (b) a late response after the self-close is fenced; (c) `observeOnce`
on a closed scope fails with `Closed`; (d) a once-registration and an ordinary
registration on the same query both receive the first update, in registration
order, and only the ordinary one receives the second.

