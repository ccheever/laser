# P43 argument reservations — GPT panel review

**Reviewer family:** GPT
**Provider / runtime:** Codex CLI; gpt-6-astra, xhigh, read-only
**Reported model:** GPT 6 Astra
**Date:** 2026-10-24; started 2026-10-24T14:38:43Z, finished 2026-10-24T14:41:45Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen decision packet; repository at 1157bdce9bc5b46b46273f7baf91afe85e055d99
**Input SHA-256:** `96e5b0b4c9f8142619bdb5e9dc527966e4eb896aa8117a8c2dcb18d055a1c2cc`
**Response SHA-256:** `6b0ac8e78e7920891d3c3c9c001b3db24b2974f06f64aabf3621e1998720ea8e`

[observed] Independent review of the [decision packet](0007-p43-argument-reservations.panel-input.md). The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

1. **Choose B with A for remaining statically decidable conflicts. Confidence: 0.86.** Exclusivity should protect the callee’s mutable access while permitting earlier computation of its inputs. This makes ordinary calls composable and removes a repeatedly observed authoring failure. Remaining decidable conflicts should be compile errors; C leaves avoidable discovery costs in place.

2. **B must distinguish temporary reads from lends that survive into the call.** If `ys.len()` lends its non-copyable receiver, a blanket prohibition on non-copyable lends would still reject the flagship example. Allow temporary read-only access that ends before activation; reject overlapping read lends retained as arguments when exclusive access activates.

3. **Reservation must protect the selected place throughout argument evaluation.** Evaluate the place once, preserve left-to-right evaluation, and snapshot copied values when their expressions execute. Until activation, reject overlapping writes, moves, invalidation, and competing mutable reservations—including through dynamic aliases. Delaying exclusivity must not let later arguments change what the earlier argument designates.

4. **The strongest argument against B is that A addresses the demonstrated diagnostic failure with substantially less semantic machinery.** B adds an access state whose behavior must agree across the checker, Lean model, Pilot, and both emitters, particularly during nested calls. The evidence establishes repeated friction, but does not establish that eliminating hoisted locals outweighs that complexity. I favor B because this friction affects a basic call pattern that authors will encounter across the intended workloads.
