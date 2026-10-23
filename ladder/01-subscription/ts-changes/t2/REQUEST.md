# Change request

You are changing the subscription client in ./ts (src/client.ts, src/harness.ts, test/client.test.ts). The program is in production; keep every existing test passing and add tests for the acceptance examples.

## T2 — bug fix

**Request.** Users report that when the server resends an update with the
same `seq` as the previous one (a benign duplicate), listeners are called
again. The specification says a response whose `seq` is not greater than the
last delivered `seq` is discarded. Find and fix the defect; add a regression.
**Acceptance.** Deliver (gen g, seq 5) then (gen g, seq 5) again → one print;
deliver (gen g, seq 4) → still one print; deliver (gen g, seq 6) → two prints.

