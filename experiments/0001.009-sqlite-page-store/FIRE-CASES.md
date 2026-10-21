<a id="cases-to-carry-into-an-executable-fire-subset"></a>

# Cases to carry into an executable Laser subset

These are proposed acceptance fixtures, not runnable Laser programs. Native
positive cases and dynamic guards cannot demonstrate compiler rejection,
effect propagation, or absence of hidden allocation in Laser.

| Case | Required Laser observation | Existing Draft home |
|---|---|---|
| Borrow parent, old leaf, and new leaf for one split | All three disjoint views are usable in one checked scope; the split adds no payload copies | LLP 0001.002 §8.3; LLP 0001.009 §2.1 |
| Request the same leaf twice for mutation | Refuse before either view reaches application code | LLP 0001.002 §8.3 |
| Fail the third reservation after acquiring two | Release both earlier reservations without allocation; subsequent valid access succeeds | LLP 0001.009 §§2.1–2.2 |
| Store a scoped page aggregate in an ordinary object, return its view, or suspend with it | Reject the unsupported escape; native C++ conventions are insufficient evidence | LLP 0001.002 §8.3 |
| Reenter through a second handle during a callback holding a mutable view | Reject conflicting access before mutation, including through foreign entry | LLP 0001.002 §8.3; LLP 0001.004 §5 |
| Reuse a cache slot while a retained cursor survives | A logical cursor re-seeks or reports invalidation; an old slot incarnation never grants access | LLP 0001.009 §2.1 |
| Close with an active reservation, then release it and retry | First refusal retains an accountable owner; subsequent close releases the resource once | LLP 0001.002 §8.8 |
| Allocation fails in a called library and continues failing during cleanup | Return the declared error without trapping or requiring another successful allocation | LLP 0001.002 §§8.4, 9–10 |
| Sync reports failure after performing its effects | Expose uncertainty; do not claim a durable acknowledgement or promise that retry sees the old state | LLP 0001.009 §2.3 |
| Crash during rollback recovery, then recover again | Recovery is idempotent under the stated storage model; no orderly destructor is needed | LLP 0001.009 §3 |
| Explicit rollback fails after restoring pages or clearing the journal | Discard dirty transaction cache state and refuse ordinary access until retry succeeds; a later commit cannot publish a partial transaction | LLP 0001.009 §§2.2, 3 |

Use the same logical fixture, storage policy, cache capacity, and access styles
when Laser can execute them. Include callbacks whose effects are hidden behind
generic and foreign declarations; a local direct-call demonstration does not
close those obligations. Measure compiler diagnostics, actual allocation,
copies, retained memory, native size, and edit/repair work then. Keep the native
result as an incumbent reference rather than treating it as Laser execution.
