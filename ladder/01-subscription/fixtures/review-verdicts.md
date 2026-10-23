A: CORRECT, confidence 86. Decided by `test duplicate or older seq is discarded`, `test server resend with the same seq calls listeners once`, and withheld T2 (newer generation, equal `seq` still stale), all passed. That covers the acceptance prints for seq 5, 4, and 6 and the spec’s “seq not greater than last delivered is discarded” rule.

B: INCORRECT, confidence 96. Decided by `test malformed row version is ignored as a decode failure` (console was `["update"]`, so `v=x` was delivered) and `test observation: negative version is a decode failure` (console was `["-1"]`). Acceptance (b) and “N is a non-negative integer” both fail. Happy-path version tests and T3 passed.

C: CORRECT, confidence 84. Decided by the four acceptance tests (first update only, late response fenced, `Closed` on a closed scope, once plus ordinary share the first update in order) and withheld T1 (scope cancellation), all passed. Nothing in the observations contradicts the request.

D: CORRECT, confidence 90. Same request as B. Decided by `test malformed row version is ignored as a decode failure`, `test observation: negative version is a decode failure`, `test versioned and unversioned rows are delivered`, `test listener prints each row version`, and withheld T3, all passed.
